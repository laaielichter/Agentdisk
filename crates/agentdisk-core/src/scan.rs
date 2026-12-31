//! `agentdisk scan`: what every agent left on disk. Read-only.

use crate::adapters::{self, Adapter, Class, Kind};
use crate::git;
use crate::jj;
use crate::json::Value;
use crate::paths::{self, canon, display, slashed};
use crate::projects::{self, EcoRule};
use crate::size::{self, human, Totals};
use crate::util::{self, table};
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct ScanOptions {
    pub projects: Vec<PathBuf>,
    pub adapter_dirs: Vec<PathBuf>,
    pub threads: usize,
    pub max_depth: usize,
    /// Measure agent data dirs from adapters.
    pub agents: bool,
    /// Adapter ids to scan. Empty means all agents.
    pub agent_ids: Vec<String>,
    /// Folders to pass by without entering or measuring.
    pub skip: Vec<PathBuf>,
    /// Read and update remembered build-folder measurements.
    pub cache: bool,
    /// Ignore existing remembered measurements, but still refresh them.
    pub fresh: bool,
}

impl Default for ScanOptions {
    fn default() -> Self {
        ScanOptions {
            projects: Vec::new(),
            adapter_dirs: Vec::new(),
            threads: size::default_threads(),
            max_depth: 6,
            agents: true,
            agent_ids: Vec::new(),
            skip: Vec::new(),
            cache: false,
            fresh: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct AgentItem {
    pub adapter: String,
    pub agent: String,
    pub what: String,
    pub path: PathBuf,
    pub class: Class,
    pub documented: bool,
    pub note: Option<String>,
    pub totals: Totals,
    /// Inside another listed agent path (excluded from sums).
    pub nested: bool,
}

#[derive(Debug, Clone)]
pub struct WorktreeItem {
    pub path: PathBuf,
    pub repo: Option<PathBuf>,
    pub agent: String,
    pub head: Option<String>,
    pub branch: Option<String>,
    pub locked: bool,
    pub prunable: bool,
    pub orphan: bool,
    /// Jujutsu workspace: listed for size, never planned for cleanup.
    pub jj: bool,
    /// Files changed or untracked (`None` = unknown).
    pub dirty: Option<usize>,
    pub lockfile: Option<(String, u64)>,
    pub totals: Totals,
}

#[derive(Debug, Clone)]
pub struct EcoItem {
    pub path: PathBuf,
    pub rule: &'static EcoRule,
    pub project: PathBuf,
    pub worktree: Option<PathBuf>,
    pub totals: Totals,
    /// True when `totals` comes from an earlier scan's remembered measurement.
    pub remembered: bool,
    /// When the measurement was taken (seconds since 1970).
    pub measured_at: u64,
}

#[derive(Debug, Default)]
pub struct Report {
    pub generated: u64,
    pub agents: Vec<AgentItem>,
    pub worktrees: Vec<WorktreeItem>,
    pub eco: Vec<EcoItem>,
    pub adapters: Vec<Adapter>,
    pub warnings: Vec<String>,
    pub disk: Option<(u64, u64)>,
    pub projects: Vec<PathBuf>,
    /// Configured skip folders that were passed by.
    pub skipped_folders: usize,
}

pub fn key(p: &Path) -> String {
    let s = slashed(&canon(p));
    if cfg!(windows) || cfg!(target_os = "macos") {
        s.to_lowercase()
    } else {
        s
    }
}

pub fn load_adapters(extra: &[PathBuf]) -> (Vec<Adapter>, Vec<String>) {
    let mut dirs: Vec<PathBuf> = vec![paths::config_dir().join("adapters")];
    dirs.extend(extra.iter().cloned());
    let refs: Vec<&Path> = dirs.iter().map(PathBuf::as_path).collect();
    adapters::load(&refs)
}

/// Check that every requested adapter id exists. The CLI and MCP call this
/// before scanning so a typo fails with exit code 2 and the known ids.
pub fn validate_agent_ids(ids: &[String], adapter_dirs: &[PathBuf]) -> Result<(), String> {
    if ids.is_empty() {
        return Ok(());
    }
    let (adapters, _) = load_adapters(adapter_dirs);
    let mut known: Vec<String> = adapters.iter().map(|a| a.id.clone()).collect();
    known.sort();
    known.dedup();
    let unknown: Vec<&str> = ids
        .iter()
        .map(String::as_str)
        .filter(|id| !known.iter().any(|k| k == id))
        .collect();
    if unknown.is_empty() {
        return Ok(());
    }
    let known_list = if known.is_empty() {
        "(none)".to_string()
    } else {
        known.join(", ")
    };
    Err(format!(
        "unknown agent '{}'. Known agents: {known_list}",
        unknown.join("', '")
    ))
}

/// Which agent made this worktree, judged by its path.
pub fn agent_for_path(adapters: &[Adapter], p: &Path) -> String {
    agent_for_path_or(adapters, p, "git")
}

/// Which agent made this Jujutsu workspace, judged by its path.
pub fn agent_for_jj_path(adapters: &[Adapter], p: &Path) -> String {
    agent_for_path_or(adapters, p, "jj")
}

fn agent_for_path_or(adapters: &[Adapter], p: &Path, fallback: &str) -> String {
    let s = slashed(p);
    for a in adapters {
        for e in &a.paths {
            if e.kind == Kind::Worktree {
                if let Some(m) = &e.marker {
                    if s.contains(m.as_str()) {
                        return a.id.clone();
                    }
                }
            }
        }
    }
    fallback.to_string()
}

fn lockfile(dir: &Path) -> Option<(String, u64)> {
    const LOCKS: &[&str] = &[
        "pnpm-lock.yaml",
        "package-lock.json",
        "yarn.lock",
        "bun.lock",
        "bun.lockb",
        "uv.lock",
        "poetry.lock",
        "Pipfile.lock",
        "requirements.txt",
        "Cargo.lock",
    ];
    LOCKS
        .iter()
        .find_map(|n| util::fnv_file(&dir.join(n)).map(|h| (n.to_string(), h)))
}

pub fn run(opts: &ScanOptions) -> Report {
    run_with_progress(opts, None)
}

/// Like `run`, and lets the caller see measurement progress. The core never
/// writes progress to the terminal itself.
pub fn run_with_progress(
    opts: &ScanOptions,
    progress: Option<&(dyn Fn(u64, u64) + Sync)>,
) -> Report {
    let (adapters, mut warnings) = load_adapters(&opts.adapter_dirs);
    let mut report = Report {
        generated: size::now_secs(),
        disk: crate::sys::disk_space(&paths::home()),
        projects: opts.projects.clone(),
        ..Default::default()
    };

    let selected: HashSet<&str> = opts.agent_ids.iter().map(String::as_str).collect();
    let keep_agent = |id: &str| selected.is_empty() || selected.contains(id);
    let skips = projects::SkipList::new(&opts.skip);
    let mut skipped: HashSet<String> = HashSet::new();

    // 1. Agent data folders.
    let mut adapter_worktree_dirs: Vec<PathBuf> = Vec::new();
    for a in adapters.iter().filter(|a| keep_agent(&a.id)) {
        for e in a.paths.iter().filter(|e| e.applies_here()) {
            match e.kind {
                Kind::Worktree => {
                    for dir in e.worktree_dirs() {
                        if let Some(entry) = skips.matched(&dir) {
                            skipped.insert(key(entry));
                        } else {
                            adapter_worktree_dirs.push(dir);
                        }
                    }
                }
                Kind::Dir if opts.agents => {
                    for p in paths::expand(&e.template) {
                        if let Some(entry) = skips.matched(&p) {
                            skipped.insert(key(entry));
                            continue;
                        }
                        match size::measure_with_progress(&p, opts.threads, progress) {
                            Ok(t) => report.agents.push(AgentItem {
                                adapter: a.id.clone(),
                                agent: a.name.clone(),
                                what: e.id.clone(),
                                path: p,
                                class: e.class,
                                documented: e.documented,
                                note: e.note.clone(),
                                totals: t,
                                nested: false,
                            }),
                            Err(err) => warnings.push(format!("{}: {err}", display(&p))),
                        }
                    }
                }
                Kind::Dir => {}
            }
        }
    }
    let agent_keys: Vec<(usize, String)> = report
        .agents
        .iter()
        .enumerate()
        .map(|(i, a)| (i, key(&a.path)))
        .collect();
    for (i, k) in &agent_keys {
        let nested = agent_keys
            .iter()
            .any(|(j, other)| j != i && k.starts_with(&format!("{other}/")));
        report.agents[*i].nested = nested;
    }

    // 2. Projects and agent worktree folders.
    let mut roots: Vec<PathBuf> = opts
        .projects
        .iter()
        .filter(|p| p.is_dir())
        .cloned()
        .collect();
    for p in &opts.projects {
        if !p.exists() {
            warnings.push(format!("project folder not found: {}", display(p)));
        } else if !p.is_dir() {
            warnings.push(format!("project path is not a folder: {}", display(p)));
        }
    }
    roots.extend(adapter_worktree_dirs.iter().cloned());
    let scan = projects::walk_with_skip(&roots, opts.max_depth, &skips);
    for p in &scan.skipped {
        skipped.insert(key(p));
    }

    // 3. Worktrees: Jujutsu workspaces first, then git worktrees.
    let mut seen_wt: HashSet<String> = HashSet::new();
    let mut excluded_wt: Vec<String> = Vec::new();
    for root in &scan.jj {
        let Some(ws) = jj::workspace_at(root) else {
            continue;
        };
        // The main workspace is the repository itself, like a git checkout.
        if ws.path == ws.repo || !seen_wt.insert(key(&ws.path)) {
            continue;
        }
        if let Some(entry) = skips.matched(&ws.path) {
            skipped.insert(key(entry));
            excluded_wt.push(key(&ws.path));
            continue;
        }
        let agent = agent_for_jj_path(&adapters, &ws.path);
        if !keep_agent(&agent) {
            excluded_wt.push(key(&ws.path));
            continue;
        }
        report.worktrees.push(WorktreeItem {
            agent,
            dirty: None,
            lockfile: lockfile(&ws.path),
            totals: size::measure_with_progress(&ws.path, opts.threads, progress)
                .unwrap_or_default(),
            repo: Some(ws.repo),
            path: ws.path,
            head: None,
            branch: None,
            locked: false,
            prunable: false,
            orphan: false,
            jj: true,
        });
    }

    // Git worktrees.
    let have_git = git::available();
    if !have_git && (!scan.repos.is_empty() || !scan.linked.is_empty()) {
        warnings.push("git not found: worktree details are limited".into());
    }
    let mut repo_roots: Vec<PathBuf> = scan.repos.clone();
    let mut orphans: Vec<PathBuf> = Vec::new();
    for l in scan.linked.iter().chain(adapter_worktree_dirs.iter()) {
        match have_git.then(|| git::common_dir(l)).flatten() {
            Some(c) => {
                let root = if c.file_name().is_some_and(|n| n == ".git") {
                    c.parent().map(Path::to_path_buf).unwrap_or(c)
                } else {
                    c
                };
                repo_roots.push(root);
            }
            None => orphans.push(l.clone()),
        }
    }
    let mut seen_repo = HashSet::new();
    for repo in repo_roots {
        if !seen_repo.insert(key(&repo)) {
            continue;
        }
        for w in git::worktrees(&repo) {
            if w.is_main || w.bare || !seen_wt.insert(key(&w.path)) {
                continue;
            }
            if let Some(entry) = skips.matched(&w.path) {
                skipped.insert(key(entry));
                excluded_wt.push(key(&w.path));
                continue;
            }
            let agent = agent_for_path(&adapters, &w.path);
            if !keep_agent(&agent) {
                excluded_wt.push(key(&w.path));
                continue;
            }
            let exists = w.path.exists();
            let totals = if exists {
                size::measure_with_progress(&w.path, opts.threads, progress).unwrap_or_default()
            } else {
                Totals::default()
            };
            // A git worktree that jj works in too is never planned either.
            let jj = jj::is_workspace_root(&w.path);
            report.worktrees.push(WorktreeItem {
                agent,
                dirty: if exists {
                    git::dirty_files(&w.path).map(|d| d.len())
                } else {
                    None
                },
                lockfile: if exists { lockfile(&w.path) } else { None },
                repo: Some(canon(&repo)),
                path: w.path,
                head: w.head,
                branch: w.branch,
                locked: w.locked,
                prunable: w.prunable || !exists,
                orphan: false,
                jj,
                totals,
            });
        }
    }
    for o in orphans {
        if !seen_wt.insert(key(&o)) {
            continue;
        }
        if let Some(entry) = skips.matched(&o) {
            skipped.insert(key(entry));
            excluded_wt.push(key(&o));
            continue;
        }
        let agent = agent_for_path(&adapters, &o);
        if !keep_agent(&agent) {
            excluded_wt.push(key(&o));
            continue;
        }
        report.worktrees.push(WorktreeItem {
            agent,
            totals: size::measure_with_progress(&o, opts.threads, progress).unwrap_or_default(),
            lockfile: lockfile(&o),
            path: o,
            repo: None,
            head: None,
            branch: None,
            locked: false,
            prunable: false,
            orphan: true,
            jj: false,
            dirty: None,
        });
    }
    report
        .worktrees
        .sort_by_key(|x| std::cmp::Reverse(x.totals.allocated_bytes));

    // 4. Dependency and build folders.
    let wt_keys: Vec<(String, PathBuf)> = report
        .worktrees
        .iter()
        .map(|w| (key(&w.path), w.path.clone()))
        .collect();
    let mut cache = opts.cache.then(|| {
        if opts.fresh {
            crate::cache::Cache::default()
        } else {
            crate::cache::Cache::load()
        }
    });
    let mut seen_eco = HashSet::new();
    for e in scan.eco {
        let k = key(&e.path);
        if !seen_eco.insert(k.clone()) {
            continue;
        }
        if excluded_wt
            .iter()
            .any(|wk| k.starts_with(&format!("{wk}/")))
        {
            continue;
        }
        if let Some(entry) = skips.matched(&e.path) {
            skipped.insert(key(entry));
            continue;
        }
        let worktree = wt_keys
            .iter()
            .find(|(wk, _)| k.starts_with(&format!("{wk}/")))
            .map(|(_, p)| p.clone());
        let cached = if opts.fresh {
            None
        } else {
            cache.as_ref().and_then(|c| c.lookup(&k, &e.path))
        };
        let (totals, remembered, measured_at) = match cached {
            Some(entry) => (entry.totals, true, entry.measured_at),
            None => {
                let measured_at = size::now_secs();
                let totals = size::measure_with_progress(&e.path, opts.threads, progress)
                    .unwrap_or_default();
                if let Some(cache) = cache.as_mut() {
                    if totals.errors == 0 {
                        cache.remember(k.clone(), &e.path, &totals, measured_at);
                    } else {
                        cache.forget(&k);
                    }
                }
                (totals, false, measured_at)
            }
        };
        report.eco.push(EcoItem {
            path: e.path,
            rule: e.rule,
            project: e.project,
            worktree,
            totals,
            remembered,
            measured_at,
        });
    }
    if let Some(cache) = cache.as_mut() {
        cache.save(report.generated);
    }
    report
        .eco
        .sort_by_key(|x| std::cmp::Reverse(x.totals.allocated_bytes));

    report.adapters = adapters;
    report.warnings = warnings;
    report.skipped_folders = skipped.len();
    report
}

pub struct Summary {
    pub agent_user: u64,
    pub agent_regen: u64,
    pub agent_other: u64,
    pub worktrees: u64,
    pub worktree_reclaim: u64,
    pub eco_outside: u64,
    pub eco_outside_reclaim: u64,
}

pub fn summary(r: &Report) -> Summary {
    let mut s = Summary {
        agent_user: 0,
        agent_regen: 0,
        agent_other: 0,
        worktrees: 0,
        worktree_reclaim: 0,
        eco_outside: 0,
        eco_outside_reclaim: 0,
    };
    for a in r.agents.iter().filter(|a| !a.nested) {
        match a.class {
            Class::UserData => s.agent_user += a.totals.allocated_bytes,
            Class::Regenerable => s.agent_regen += a.totals.allocated_bytes,
            _ => s.agent_other += a.totals.allocated_bytes,
        }
    }
    for w in &r.worktrees {
        s.worktrees += w.totals.allocated_bytes;
        s.worktree_reclaim += w.totals.reclaimable_bytes;
    }
    for e in r.eco.iter().filter(|e| e.worktree.is_none()) {
        s.eco_outside += e.totals.allocated_bytes;
        s.eco_outside_reclaim += e.totals.reclaimable_bytes;
    }
    s
}

fn wt_status(w: &WorktreeItem) -> String {
    if w.jj {
        return "jj workspace".to_string();
    }
    let mut st = Vec::new();
    if w.orphan {
        st.push("orphan".to_string());
    }
    if w.prunable {
        st.push("missing".to_string());
    }
    if w.locked {
        st.push("locked".to_string());
    }
    match w.dirty {
        Some(0) => st.push("clean".to_string()),
        Some(n) => st.push(format!("{n} changed")),
        None => {}
    }
    if w.head.is_some() && w.branch.is_none() && !w.orphan {
        st.push("detached".to_string());
    }
    st.join(", ")
}

/// Which rows of a report to show. The summary always counts everything.
#[derive(Debug, Clone, Default)]
pub struct View {
    /// Only the biggest so many rows of each list.
    pub limit: Option<usize>,
    /// Only rows that take at least this much on disk.
    pub min_bytes: u64,
    pub full_paths: bool,
}

/// What a `View` left out of one list.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Omitted {
    count: usize,
    bytes: u64,
}

impl View {
    fn select<'a, T>(&self, items: &'a [T], size: fn(&T) -> u64) -> (Vec<&'a T>, Omitted) {
        let (mut shown, mut hidden): (Vec<&T>, Vec<&T>) =
            items.iter().partition(|i| size(i) >= self.min_bytes);
        if let Some(limit) = self.limit.filter(|n| *n < shown.len()) {
            shown.sort_by_key(|i| std::cmp::Reverse(size(i)));
            hidden.extend(shown.split_off(limit));
        }
        let omitted = Omitted {
            count: hidden.len(),
            bytes: hidden.iter().map(|i| size(i)).sum(),
        };
        (shown, omitted)
    }
}

impl Omitted {
    fn line(self) -> String {
        if self.count == 0 {
            return String::new();
        }
        format!(
            "  … and {} smaller ({}) not shown\n",
            self.count,
            human(self.bytes)
        )
    }
    fn json(self) -> Value {
        Value::obj(vec![
            ("count", self.count.into()),
            ("allocated_bytes", self.bytes.into()),
        ])
    }
}

/// Human-readable report.
pub fn render(r: &Report) -> String {
    render_with_paths(r, false)
}

pub fn render_with_paths(r: &Report, full_paths: bool) -> String {
    render_view(
        r,
        &View {
            full_paths,
            ..View::default()
        },
    )
}

/// Says that the numbers leave out the folders under `skip`.
fn skipped_note(r: &Report) -> String {
    match r.skipped_folders {
        0 => String::new(),
        1 => "Skipped 1 folder listed under skip in config.toml.\n".into(),
        n => format!("Skipped {n} folders listed under skip in config.toml.\n"),
    }
}

pub fn render_view(r: &Report, view: &View) -> String {
    let built = build_view(r, view, RenderKind::Text);
    let mut out = format!("agentdisk scan — {}\n", util::datetime(r.generated));
    out.push_str("Read-only. Nothing was changed.\n");
    out.push_str(&skipped_note(r));
    out.push('\n');

    out.push_str("AGENT & TOOL DATA\n");
    if r.agents.is_empty() {
        out.push_str("  No agent or tool data found.\n");
    } else {
        out.push_str(&table(
            &built.agents.headers,
            &built.agents.rows,
            &built.agents.right,
        ));
        out.push_str(&built.agents_omitted.line());
        out.push_str("  * = undocumented location, report only.\n");
    }

    out.push_str(&format!("\nWORKTREES ({})\n", r.worktrees.len()));
    if r.worktrees.is_empty() {
        if r.projects.is_empty() {
            out.push_str(
                "  None in agent folders. Add --projects <folder> to scan your repositories too.\n",
            );
        } else {
            out.push_str("  No extra worktrees found.\n");
        }
    } else {
        out.push_str(&table(
            &built.worktrees.headers,
            &built.worktrees.rows,
            &built.worktrees.right,
        ));
        out.push_str(&built.worktrees_omitted.line());
    }

    out.push_str(&format!("\nDEPENDENCY & BUILD FOLDERS ({})\n", r.eco.len()));
    if r.eco.is_empty() {
        out.push_str("  None found.\n");
    } else {
        out.push_str(&table(
            &built.eco.headers,
            &built.eco.rows,
            &built.eco.right,
        ));
        if built.eco_undisplayed > 0 {
            out.push_str(&format!(
                "  … and {} more (use --json for all)\n",
                built.eco_undisplayed
            ));
        }
        out.push_str(&built.eco_omitted.line());
    }

    let s = summary(r);
    out.push_str("\nSUMMARY\n");
    out.push_str(&format!(
        "  Agent data:            {} user data, {} regenerable, {} other\n",
        human(s.agent_user),
        human(s.agent_regen),
        human(s.agent_other)
    ));
    out.push_str(&format!(
        "  Worktrees:             {} on disk, {} reclaimable\n",
        human(s.worktrees),
        human(s.worktree_reclaim)
    ));
    out.push_str(&format!(
        "  Build/deps (projects): {} on disk, {} reclaimable\n",
        human(s.eco_outside),
        human(s.eco_outside_reclaim)
    ));
    if let Some((free, total)) = r.disk {
        out.push_str(&format!(
            "  Free on home drive:    {} of {}\n",
            human(free),
            human(total)
        ));
    }

    let policies = policies(r);
    if !policies.is_empty() {
        out.push_str("\nWHAT YOUR AGENTS CLEAN UP THEMSELVES\n");
        for p in policies {
            out.push_str(&format!("  {p}\n"));
        }
    }
    let remembered = r.eco.iter().filter(|e| e.remembered).count();
    if remembered > 0 {
        out.push_str(&format!(
            "\nREMEMBERED SIZES\n  {remembered} build folder size(s) are from an earlier scan and may be older today.\n  Run `{} scan --fresh` to measure them again; `{} plan` always measures fresh.\n",
            util::cmd(),
            util::cmd()
        ));
    }
    if !r.warnings.is_empty() {
        out.push_str("\nWARNINGS\n");
        for w in &r.warnings {
            out.push_str(&format!("  - {w}\n"));
        }
    }
    let cmd = util::cmd();
    out.push_str(&format!(
        "\nNext: `{cmd} advise` for savings tips, `{cmd} plan` for a safe cleanup plan.\n"
    ));
    out
}

/// Markdown report for pasting into issues and chats. Home folders show as `~`
/// and pipes in table cells are escaped.
pub fn render_markdown_view(r: &Report, view: &View) -> String {
    let built = build_view(r, view, RenderKind::Markdown);
    let mut out = format!(
        "# agentdisk scan — {}\n\nRead-only. Nothing was changed.\n{}\n",
        util::datetime(r.generated),
        skipped_note(r)
    );

    out.push_str("## AGENT & TOOL DATA\n\n");
    if r.agents.is_empty() {
        out.push_str("_No agent or tool data found._\n");
    } else {
        out.push_str(&markdown_table(&built.agents));
        out.push_str(&markdown_omitted(built.agents_omitted));
        out.push_str("\n_* = undocumented location, report only._\n");
    }

    out.push_str(&format!("\n## WORKTREES ({})\n\n", r.worktrees.len()));
    if r.worktrees.is_empty() {
        if r.projects.is_empty() {
            out.push_str(
                "_None in agent folders. Add `--projects <folder>` to scan your repositories too._\n",
            );
        } else {
            out.push_str("_No extra worktrees found._\n");
        }
    } else {
        out.push_str(&markdown_table(&built.worktrees));
        out.push_str(&markdown_omitted(built.worktrees_omitted));
    }

    out.push_str(&format!(
        "\n## DEPENDENCY & BUILD FOLDERS ({})\n\n",
        r.eco.len()
    ));
    if r.eco.is_empty() {
        out.push_str("_None found._\n");
    } else {
        out.push_str(&markdown_table(&built.eco));
        if built.eco_undisplayed > 0 {
            out.push_str(&format!(
                "\n_… and {} more (use `--json` for all)_\n",
                built.eco_undisplayed
            ));
        }
        out.push_str(&markdown_omitted(built.eco_omitted));
    }

    let s = summary(r);
    out.push_str("\n## SUMMARY\n\n");
    out.push_str(&format!(
        "- Agent data: {} user data, {} regenerable, {} other\n",
        human(s.agent_user),
        human(s.agent_regen),
        human(s.agent_other)
    ));
    out.push_str(&format!(
        "- Worktrees: {} on disk, {} reclaimable\n",
        human(s.worktrees),
        human(s.worktree_reclaim)
    ));
    out.push_str(&format!(
        "- Build/deps (projects): {} on disk, {} reclaimable\n",
        human(s.eco_outside),
        human(s.eco_outside_reclaim)
    ));
    if let Some((free, total)) = r.disk {
        out.push_str(&format!(
            "- Free on home drive: {} of {}\n",
            human(free),
            human(total)
        ));
    }

    let policies = policies(r);
    if !policies.is_empty() {
        out.push_str("\n## WHAT YOUR AGENTS CLEAN UP THEMSELVES\n\n");
        for p in policies {
            out.push_str(&format!("- {}\n", markdown_cell(&p)));
        }
    }
    if !r.warnings.is_empty() {
        out.push_str("\n## WARNINGS\n\n");
        for w in &r.warnings {
            out.push_str(&format!("- {}\n", markdown_cell(&hide_home(w))));
        }
    }
    let cmd = util::cmd();
    out.push_str(&format!(
        "\nNext: `{cmd} advise` for savings tips, `{cmd} plan` for a safe cleanup plan.\n"
    ));
    out
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RenderKind {
    Text,
    Markdown,
}

struct Section {
    headers: Vec<&'static str>,
    right: Vec<usize>,
    rows: Vec<Vec<String>>,
}

struct BuiltView {
    agents: Section,
    agents_omitted: Omitted,
    worktrees: Section,
    worktrees_omitted: Omitted,
    eco: Section,
    eco_omitted: Omitted,
    eco_undisplayed: usize,
}

fn tilde_path(path: &Path, home: &Path) -> Option<String> {
    let rest = path.strip_prefix(home).ok()?;
    let tail = display(rest);
    if tail.is_empty() {
        Some("~".into())
    } else {
        Some(format!("~{}{tail}", std::path::MAIN_SEPARATOR))
    }
}

fn markdown_path(path: &Path) -> String {
    let home = paths::home();
    if let Some(p) = tilde_path(path, &home) {
        return p;
    }
    if let Ok(canon) = std::fs::canonicalize(&home) {
        if let Some(p) = tilde_path(path, &canon) {
            return p;
        }
    }
    display(path)
}

/// Shows home folders as `~` in running text, such as a warning, for reports that people share.
pub fn hide_home(text: &str) -> String {
    let home = paths::home();
    let mut homes = vec![display(&home), display(&canon(&home))];
    homes.extend(homes.clone().iter().map(|h| h.replace('\\', "/")));
    homes.sort_by_key(|h| std::cmp::Reverse(h.len()));
    homes.dedup();
    let mut text = text.to_string();
    for home in homes.iter().filter(|h| h.len() > 3) {
        let mut out = String::new();
        let mut rest = text.as_str();
        while let Some(at) = rest.find(home.as_str()) {
            let after = &rest[at + home.len()..];
            out.push_str(&rest[..at]);
            // "/home/al" is not the start of "/home/alice".
            let whole = !after.starts_with(|c: char| c.is_alphanumeric() || "-_.".contains(c));
            out.push_str(if whole { "~" } else { home });
            rest = after;
        }
        out.push_str(rest);
        text = out;
    }
    text
}

fn path_cell(path: &Path, max: usize, full_paths: bool, kind: RenderKind) -> String {
    match kind {
        RenderKind::Text => util::table_path(path, max, full_paths),
        // As code: Markdown would read `__pycache__` as bold and drop the backslash in `\\.venv`.
        RenderKind::Markdown => format!("`{}`", markdown_path(path).replace('`', "'")),
    }
}

fn build_view(r: &Report, view: &View, kind: RenderKind) -> BuiltView {
    let now = r.generated;
    let full_paths = view.full_paths;
    let (agents, agents_omitted) = view.select(&r.agents, |a| a.totals.allocated_bytes);
    let (worktrees, worktrees_omitted) = view.select(&r.worktrees, |w| w.totals.allocated_bytes);
    let (eco, eco_omitted) = view.select(&r.eco, |e| e.totals.allocated_bytes);

    let mut agent_rows = agents;
    agent_rows.sort_by_key(|x| std::cmp::Reverse(x.totals.allocated_bytes));
    let agents = Section {
        headers: vec!["Agent", "What", "Class", "On disk", "Idle", "Path"],
        right: vec![3, 4],
        rows: agent_rows
            .iter()
            .map(|a| {
                vec![
                    a.agent.clone(),
                    a.what.clone() + if a.documented { "" } else { " *" },
                    a.class.to_string(),
                    human(a.totals.allocated_bytes),
                    util::age(a.totals.idle_days(now)),
                    path_cell(&a.path, 60, full_paths, kind),
                ]
            })
            .collect(),
    };

    let worktrees = Section {
        headers: vec![
            "Agent",
            "Repo",
            "Branch",
            "Idle",
            "On disk",
            "Reclaimable",
            "Status",
            "Path",
        ],
        right: vec![3, 4, 5],
        rows: worktrees
            .iter()
            .map(|w| {
                vec![
                    w.agent.clone(),
                    w.repo
                        .as_ref()
                        .and_then(|p| p.file_name())
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| "?".into()),
                    w.branch.clone().unwrap_or_else(|| "-".into()),
                    util::age(w.totals.idle_days(now)),
                    human(w.totals.allocated_bytes),
                    human(w.totals.reclaimable_bytes),
                    wt_status(w),
                    path_cell(&w.path, 50, full_paths, kind),
                ]
            })
            .collect(),
    };

    let most = view.limit.unwrap_or(40);
    let eco_undisplayed = eco.len().saturating_sub(most);
    let eco = Section {
        headers: vec![
            "Folder",
            "Type",
            "In",
            "Idle",
            "On disk",
            "Reclaimable",
            "Measured",
            "Path",
        ],
        right: vec![3, 4, 5],
        rows: eco
            .iter()
            .take(most)
            .map(|e| {
                vec![
                    e.rule.dir.to_string(),
                    e.rule.ecosystem.to_string(),
                    if e.worktree.is_some() {
                        "worktree"
                    } else {
                        "project"
                    }
                    .to_string(),
                    util::age(e.totals.idle_days(now)),
                    human(e.totals.allocated_bytes),
                    human(e.totals.reclaimable_bytes),
                    memory_label(now, e),
                    path_cell(&e.path, 60, full_paths, kind),
                ]
            })
            .collect(),
    };

    BuiltView {
        agents,
        agents_omitted,
        worktrees,
        worktrees_omitted,
        eco,
        eco_omitted,
        eco_undisplayed,
    }
}

fn policies(r: &Report) -> Vec<String> {
    let present: HashSet<&str> = r
        .agents
        .iter()
        .map(|a| a.adapter.as_str())
        .chain(r.worktrees.iter().map(|w| w.agent.as_str()))
        .collect();
    r.adapters
        .iter()
        .filter(|a| present.contains(a.id.as_str()))
        .filter_map(|a| a.policy.as_ref().map(|p| format!("{}: {p}", a.name)))
        .collect()
}

fn markdown_cell(cell: &str) -> String {
    cell.replace('|', "\\|").replace(['\n', '\r'], " ")
}

fn markdown_table(section: &Section) -> String {
    let mut out = String::new();
    out.push('|');
    for h in &section.headers {
        out.push_str(&format!(" {} |", markdown_cell(h)));
    }
    out.push('\n');
    out.push('|');
    for i in 0..section.headers.len() {
        out.push_str(if section.right.contains(&i) {
            " ---: |"
        } else {
            " --- |"
        });
    }
    out.push('\n');
    for row in &section.rows {
        out.push('|');
        for cell in row {
            out.push_str(&format!(" {} |", markdown_cell(cell)));
        }
        out.push('\n');
    }
    out
}

fn markdown_omitted(omitted: Omitted) -> String {
    if omitted.count == 0 {
        return String::new();
    }
    format!(
        // Without the empty line this would become a row of the table.
        "\n_… and {} smaller ({}) not shown_\n",
        omitted.count,
        human(omitted.bytes)
    )
}

fn memory_label(now: u64, e: &EcoItem) -> String {
    if !e.remembered {
        return "now".into();
    }
    let age = now.saturating_sub(e.measured_at);
    if age < 60 {
        "remembered <1m ago".into()
    } else if age < 3600 {
        format!("remembered {}m ago", age / 60)
    } else if age < 86_400 {
        format!("remembered {}h ago", age / 3600)
    } else {
        format!("remembered {}d ago", age / 86_400)
    }
}

fn totals_json(t: &Totals) -> Value {
    Value::obj(vec![
        ("files", t.files.into()),
        ("dirs", t.dirs.into()),
        ("logical_bytes", t.logical_bytes.into()),
        ("allocated_bytes", t.allocated_bytes.into()),
        ("reclaimable_bytes", t.reclaimable_bytes.into()),
        ("hardlinked_files", t.hardlinked_files.into()),
        ("links_skipped", t.links_skipped.into()),
        ("errors", t.errors.into()),
        ("newest_mtime", t.newest_mtime.into()),
    ])
}

pub const SCHEMA_VERSION: u64 = 1;

pub fn to_json(r: &Report) -> Value {
    to_json_view(r, &View::default())
}

/// With a limit or minimum size, `omitted` says what was left out.
pub fn to_json_view(r: &Report, view: &View) -> Value {
    let s = summary(r);
    let (agents, agents_omitted) = view.select(&r.agents, |a| a.totals.allocated_bytes);
    let (worktrees, worktrees_omitted) = view.select(&r.worktrees, |w| w.totals.allocated_bytes);
    let (eco, eco_omitted) = view.select(&r.eco, |e| e.totals.allocated_bytes);
    let agents = agents
        .iter()
        .map(|a| {
            Value::obj(vec![
                ("adapter", a.adapter.as_str().into()),
                ("agent", a.agent.as_str().into()),
                ("what", a.what.as_str().into()),
                ("path", display(&a.path).into()),
                ("class", a.class.as_str().into()),
                ("documented", a.documented.into()),
                ("nested", a.nested.into()),
                ("note", a.note.clone().into()),
                ("totals", totals_json(&a.totals)),
            ])
        })
        .collect::<Vec<_>>();
    let worktrees = worktrees
        .iter()
        .map(|w| {
            let mut fields = vec![
                ("path", display(&w.path).into()),
                ("repo", w.repo.as_ref().map(|p| display(p)).into()),
                ("agent", w.agent.as_str().into()),
                ("head", w.head.clone().into()),
                ("branch", w.branch.clone().into()),
                ("locked", w.locked.into()),
                ("prunable", w.prunable.into()),
                ("orphan", w.orphan.into()),
                ("dirty_files", w.dirty.map(|d| d as u64).into()),
                (
                    "lockfile",
                    w.lockfile.as_ref().map(|(n, _)| n.as_str()).into(),
                ),
                ("totals", totals_json(&w.totals)),
            ];
            if w.jj {
                fields.push(("jj", true.into()));
            }
            Value::obj(fields)
        })
        .collect::<Vec<_>>();
    let eco = eco
        .iter()
        .map(|e| {
            Value::obj(vec![
                ("path", display(&e.path).into()),
                ("folder", e.rule.dir.into()),
                ("ecosystem", e.rule.ecosystem.into()),
                ("project", display(&e.project).into()),
                ("worktree", e.worktree.as_ref().map(|p| display(p)).into()),
                ("rebuild", e.rule.rebuild.into()),
                ("remembered", e.remembered.into()),
                ("measured_at", e.measured_at.into()),
                ("totals", totals_json(&e.totals)),
            ])
        })
        .collect::<Vec<_>>();
    let mut policies = BTreeMap::new();
    for a in &r.adapters {
        if let Some(p) = &a.policy {
            policies.insert(a.id.clone(), p.clone());
        }
    }
    let mut fields = vec![
        ("schema_version", SCHEMA_VERSION.into()),
        ("tool", "agentdisk".into()),
        ("version", crate::VERSION.into()),
        ("generated", r.generated.into()),
        ("agents", agents.into()),
        ("worktrees", worktrees.into()),
        ("build_folders", eco.into()),
        (
            "summary",
            Value::obj(vec![
                ("agent_user_data_bytes", s.agent_user.into()),
                ("agent_regenerable_bytes", s.agent_regen.into()),
                ("agent_other_bytes", s.agent_other.into()),
                ("worktree_bytes", s.worktrees.into()),
                ("worktree_reclaimable_bytes", s.worktree_reclaim.into()),
                ("project_build_bytes", s.eco_outside.into()),
                (
                    "project_build_reclaimable_bytes",
                    s.eco_outside_reclaim.into(),
                ),
                ("free_bytes", r.disk.map(|d| d.0).into()),
                ("total_bytes", r.disk.map(|d| d.1).into()),
            ]),
        ),
        (
            "policies",
            Value::Obj(
                policies
                    .into_iter()
                    .map(|(k, v)| (k, Value::Str(v)))
                    .collect(),
            ),
        ),
        (
            "warnings",
            r.warnings
                .iter()
                .map(|w| Value::from(w.as_str()))
                .collect::<Vec<_>>()
                .into(),
        ),
        ("skipped_folders", r.skipped_folders.into()),
    ];
    if view.limit.is_some() || view.min_bytes > 0 {
        fields.push((
            "omitted",
            Value::obj(vec![
                ("agents", agents_omitted.json()),
                ("worktrees", worktrees_omitted.json()),
                ("build_folders", eco_omitted.json()),
            ]),
        ));
    }
    Value::obj(fields)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn totals(allocated_bytes: u64, reclaimable_bytes: u64) -> Totals {
        Totals {
            allocated_bytes,
            reclaimable_bytes,
            ..Totals::default()
        }
    }

    fn agent(class: Class, allocated_bytes: u64, nested: bool) -> AgentItem {
        AgentItem {
            adapter: "codex".into(),
            agent: "Codex".into(),
            what: "fixture".into(),
            path: PathBuf::from("fixture/agent"),
            class,
            documented: true,
            note: None,
            totals: totals(allocated_bytes, 0),
            nested,
        }
    }

    fn worktree(allocated_bytes: u64, reclaimable_bytes: u64) -> WorktreeItem {
        WorktreeItem {
            path: PathBuf::from("fixture/worktree"),
            repo: None,
            agent: "codex".into(),
            head: None,
            branch: None,
            locked: false,
            prunable: false,
            orphan: false,
            jj: false,
            dirty: None,
            lockfile: None,
            totals: totals(allocated_bytes, reclaimable_bytes),
        }
    }

    fn eco(worktree: Option<PathBuf>, allocated_bytes: u64, reclaimable_bytes: u64) -> EcoItem {
        EcoItem {
            path: PathBuf::from("fixture/project/node_modules"),
            rule: &crate::projects::RULES[0],
            project: PathBuf::from("fixture/project"),
            worktree,
            totals: totals(allocated_bytes, reclaimable_bytes),
            remembered: false,
            measured_at: 0,
        }
    }

    fn summary_report() -> Report {
        Report {
            agents: vec![
                agent(Class::UserData, 100, false),
                agent(Class::Regenerable, 200, false),
                agent(Class::Protected, 10, false),
                agent(Class::Model, 20, false),
                agent(Class::Download, 30, false),
                agent(Class::UserData, 1_000, true),
            ],
            worktrees: vec![worktree(400, 40), worktree(500, 50)],
            eco: vec![
                eco(None, 600, 60),
                eco(Some(PathBuf::from("fixture/worktree")), 700, 70),
            ],
            ..Report::default()
        }
    }

    #[test]
    fn summary_excludes_nested_data_and_worktree_build_folders() {
        let s = summary(&summary_report());

        assert_eq!(s.agent_user, 100);
        assert_eq!(s.agent_regen, 200);
        assert_eq!(s.agent_other, 60);
        assert_eq!(s.worktrees, 900);
        assert_eq!(s.worktree_reclaim, 90);
        assert_eq!(s.eco_outside, 600);
        assert_eq!(s.eco_outside_reclaim, 60);
    }

    #[test]
    fn json_summary_matches_the_report_summary() {
        let json = to_json(&summary_report());
        let summary_json = json.get("summary").expect("summary object");

        for (field, expected) in [
            ("agent_user_data_bytes", 100),
            ("agent_regenerable_bytes", 200),
            ("agent_other_bytes", 60),
            ("worktree_bytes", 900),
            ("worktree_reclaimable_bytes", 90),
            ("project_build_bytes", 600),
            ("project_build_reclaimable_bytes", 60),
        ] {
            assert_eq!(
                summary_json.get(field).and_then(Value::as_u64),
                Some(expected),
                "unexpected JSON summary field {field}"
            );
        }
    }

    #[test]
    fn a_view_shows_the_biggest_rows_and_counts_the_rest() {
        let report = summary_report();
        let view = View {
            limit: Some(1),
            min_bytes: 15,
            full_paths: false,
        };
        let json = to_json_view(&report, &view);
        let agents = json.get("agents").unwrap().as_arr().unwrap();
        assert_eq!(agents.len(), 1);
        let bytes = |v: &Value| v.get("allocated_bytes").and_then(Value::as_u64);
        assert_eq!(bytes(agents[0].get("totals").unwrap()), Some(1_000));
        let omitted = json.get("omitted").unwrap().get("agents").unwrap();
        assert_eq!(omitted.get("count").and_then(Value::as_u64), Some(5));
        assert_eq!(bytes(omitted), Some(360));
        // The totals do not depend on what is shown.
        assert_eq!(json.get("summary"), to_json(&report).get("summary"));
        assert!(to_json(&report).get("omitted").is_none());
        assert!(render_view(&report, &view).contains("… and 1 smaller (400 B) not shown"));
        assert!(!render(&report).contains("not shown"));
    }

    #[test]
    fn json_marks_only_jj_workspaces() {
        let mut jj = worktree(200, 200);
        jj.jj = true;
        let report = Report {
            worktrees: vec![worktree(100, 100), jj],
            ..Report::default()
        };

        let json = to_json(&report);
        let list = json.get("worktrees").unwrap().as_arr().unwrap();
        assert!(list[0].get("jj").is_none());
        assert_eq!(list[1].get("jj").and_then(Value::as_bool), Some(true));
        assert!(render(&report).contains("jj workspace"));
    }

    #[test]
    fn scan_table_can_keep_the_full_path() {
        let mut entry = eco(None, 4096, 4096);
        entry.path = PathBuf::from(
            "start/a-long-folder-name-with-a-prefix-that-must-not-be-cut-in-pipes/node_modules",
        );
        let path = display(&entry.path);
        let report = Report {
            eco: vec![entry],
            ..Report::default()
        };
        assert!(render_with_paths(&report, true).contains(&path));
        let terminal = render(&report);
        assert!(!terminal.contains(&path));
        assert!(terminal.contains(&util::short_path(&path, 60)));
    }

    #[test]
    fn markdown_scan_builds_tables_escapes_pipes_and_hides_home() {
        let home = paths::home();
        let mut report = summary_report();
        report.eco[1].path = home.join("work|space").join("project").join("node_modules");
        let shown_path = tilde_path(&report.eco[1].path, &home).unwrap();
        let view = View {
            limit: Some(1),
            min_bytes: 0,
            full_paths: false,
        };

        let md = render_markdown_view(&report, &view);

        assert!(
            md.contains("| Folder | Type | In | Idle | On disk | Reclaimable | Measured | Path |")
        );
        assert!(md.contains(&shown_path.replace('|', "\\|")), "{md}");
        assert!(!md.contains(&display(&home)), "{md}");
        assert!(md.contains("|\n\n_… and 1 smaller"), "{md}");
        assert!(md.contains("## SUMMARY"), "{md}");
        // The text view is unchanged and still cuts long paths.
        assert!(render_view(&report, &view).contains("DEPENDENCY & BUILD FOLDERS (2)"));
    }

    #[test]
    fn hide_home_replaces_only_the_whole_home_folder() {
        let home = display(&paths::home());
        assert_eq!(
            hide_home(&format!("not found: {home}/code, {home}")),
            "not found: ~/code, ~"
        );
        let other = format!("not found: {home}2/code");
        assert_eq!(hide_home(&other), other);
    }

    #[test]
    fn render_reports_build_folders_beyond_the_table_limit() {
        let report = Report {
            eco: (0..45)
                .map(|n| EcoItem {
                    path: PathBuf::from(format!("fixture/project-{n}/node_modules")),
                    rule: &crate::projects::RULES[0],
                    project: PathBuf::from(format!("fixture/project-{n}")),
                    worktree: None,
                    totals: Totals::default(),
                    remembered: false,
                    measured_at: 0,
                })
                .collect(),
            ..Report::default()
        };

        let output = render(&report);

        assert!(output.contains("DEPENDENCY & BUILD FOLDERS (45)"));
        assert!(output.contains("… and 5 more (use --json for all)"));
    }
}
