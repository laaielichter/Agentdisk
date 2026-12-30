//! agentdisk command line.

use agentdisk_core::cleanup::{self, PlanOptions};
use agentdisk_core::json::Value;
use agentdisk_core::paths::display;
use agentdisk_core::scan::{self, ScanOptions};
use agentdisk_core::size::{self, human};
use agentdisk_core::{
    adapters, advise, check, compact, compare, config, explain, fit, mcp, VERSION,
};
use std::collections::{HashMap, HashSet};
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Debug)]
enum CliError {
    Message(String),
    Output(io::Error),
}

impl From<String> for CliError {
    fn from(message: String) -> Self {
        Self::Message(message)
    }
}

impl From<io::Error> for CliError {
    fn from(error: io::Error) -> Self {
        Self::Output(error)
    }
}

impl std::fmt::Display for CliError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Message(message) => message.fmt(f),
            Self::Output(error) => error.fmt(f),
        }
    }
}

fn write_stdout(args: std::fmt::Arguments<'_>) -> Result<(), CliError> {
    let mut stdout = io::stdout().lock();
    stdout.write_fmt(args)?;
    stdout.flush()?;
    Ok(())
}

macro_rules! out {
    ($($arg:tt)*) => {
        write_stdout(format_args!($($arg)*))
    };
}

macro_rules! outln {
    ($($arg:tt)*) => {
        write_stdout(format_args!("{}\n", format_args!($($arg)*)))
    };
}

const HELP: &str = "\
agentdisk — the honest disk report for AI coding agents

USAGE:
    agentdisk <command> [options]

LOOK (read-only):
    scan        What every agent left on disk (agent data, worktrees, build folders)
    size <dir>  Measure one folder (size, on disk, freed if deleted)
    explain <dir>  What is this folder, who made it, may it be cleaned?
    advise      Ways to need less space (shared stores, duplicates, caches)
    fit [repo]  Will new worktrees or a big build still fit? (--worktrees N, --need GB)
    check       Fast check of free space and agent worktrees (for hooks)
    adapters    List the agents agentdisk knows and where they keep data
    plans       List saved cleanup plans (--prune removes the ones nobody needs)
    quarantine  Show what earlier cleanups moved aside

CLEAN UP (always reversible first):
    plan             Make a cleanup plan (moves nothing; --free GB plans just enough)
    apply <id>       Move the plan's items to quarantine (human only, asks a code)
    restore <id>     Put a plan's items back
    purge            Delete quarantined items for good (default: older than 7 days)
    compact <dir>    Compress a mostly-read folder (Windows WOF; prints command elsewhere)

OTHER:
    mcp         Run as an MCP server on stdio (read-only tools + plan)
    config      Show config path (--init writes an example)
    completions Print a shell completion script (bash, zsh, fish, powershell)

COMMON OPTIONS:
    -p, --projects <dir>   Folder with repositories (repeatable; or set in config)
    --json                 Machine-readable output
    -V, --version          Print version
    -h, --help             Print this help

Run `agentdisk <command> --help` for details.";

struct Args {
    pos: Vec<String>,
    flags: HashMap<String, Vec<String>>,
}

impl Args {
    fn has(&self, f: &str) -> bool {
        self.flags.contains_key(f)
    }
    fn one(&self, f: &str) -> Option<&str> {
        self.flags.get(f).and_then(|v| v.last()).map(String::as_str)
    }
    fn many(&self, f: &str) -> Vec<String> {
        self.flags.get(f).cloned().unwrap_or_default()
    }
    fn num(&self, f: &str) -> Result<Option<u64>, String> {
        self.one(f)
            .map(|v| {
                v.parse::<u64>()
                    .map_err(|_| format!("--{f} needs a number, got '{v}'"))
            })
            .transpose()
    }
}

/// Parse `rest` given flags that take a value and flags that don't.
fn parse(rest: &[String], valued: &[&str], switches: &[&str]) -> Result<Args, String> {
    let mut a = Args {
        pos: Vec::new(),
        flags: HashMap::new(),
    };
    let alias = |s: &str| match s {
        "-p" => "projects".to_string(),
        "-h" => "help".to_string(),
        other => other.trim_start_matches("--").to_string(),
    };
    let mut i = 0;
    while i < rest.len() {
        let arg = &rest[i];
        if arg.starts_with('-') && arg.len() > 1 {
            let (name, inline) = match arg.split_once('=') {
                Some((n, v)) => (alias(n), Some(v.to_string())),
                None => (alias(arg), None),
            };
            if valued.contains(&name.as_str()) {
                let v = match inline {
                    Some(v) => v,
                    None => {
                        i += 1;
                        rest.get(i)
                            .cloned()
                            .ok_or(format!("--{name} needs a value"))?
                    }
                };
                a.flags.entry(name).or_default().push(v);
            } else if switches.contains(&name.as_str()) || name == "help" {
                a.flags.entry(name).or_default();
            } else {
                return Err(format!("unknown option '{arg}'"));
            }
        } else {
            a.pos.push(arg.clone());
        }
        i += 1;
    }
    Ok(a)
}

fn no_positionals(a: &Args, hint: Option<&str>) -> Result<(), String> {
    if let Some(arg) = a.pos.first() {
        let mut message = format!("unexpected argument '{arg}'");
        if let Some(flag) = hint {
            message.push_str(&format!(". Did you mean `{flag} {arg}`?"));
        }
        return Err(message);
    }
    Ok(())
}

fn scan_options(a: &Args, cfg: &config::Config) -> Result<ScanOptions, String> {
    let mut projects: Vec<PathBuf> = a.many("projects").into_iter().map(PathBuf::from).collect();
    if projects.is_empty() {
        projects = cfg.projects.clone();
    }
    let mut adapter_dirs = cfg.adapters.clone();
    adapter_dirs.extend(a.many("adapters").into_iter().map(PathBuf::from));
    Ok(ScanOptions {
        projects,
        adapter_dirs,
        threads: a
            .num("threads")?
            .map(|n| n.max(1) as usize)
            .unwrap_or_else(size::default_threads),
        max_depth: a.num("depth")?.map(|n| n as usize).unwrap_or(cfg.max_depth),
        agents: !a.has("no-agents"),
    })
}

const SCAN_FLAGS: &[&str] = &["projects", "adapters", "threads", "depth"];

fn print_warnings(cfg: &config::Config) {
    for w in &cfg.warnings {
        eprintln!("warning: {w}");
    }
}

/// Ask a human to type `code`. Refuses when stdin is not a terminal, so
/// scripts and AI agents cannot confirm on their own.
fn human_confirms(what: &str, code: &str) -> Result<bool, String> {
    if !std::io::stdin().is_terminal() {
        return Err(format!(
            "{what} must be confirmed by a person in an interactive terminal.\nOpen a terminal yourself and run the same command there."
        ));
    }
    eprint!("Type {code} to confirm {what} (anything else cancels): ");
    let _ = std::io::stderr().flush();
    let mut line = String::new();
    std::io::stdin()
        .lock()
        .read_line(&mut line)
        .map_err(|e| e.to_string())?;
    Ok(line.trim() == code)
}

fn full_paths(args: &Args) -> bool {
    args.has("full-paths") || !io::stdout().is_terminal()
}

fn cmd_scan(rest: &[String]) -> Result<ExitCode, CliError> {
    let mut valued = SCAN_FLAGS.to_vec();
    valued.extend(["compare", "top", "min-mb"]);
    let a = parse(rest, &valued, &["json", "no-agents", "full-paths"])?;
    if a.has("help") {
        outln!("agentdisk scan [-p <dir>]... [--json] [--compare <previous-scan.json>] [--top N] [--min-mb N] [--depth N] [--threads N] [--adapters <dir>] [--no-agents] [--full-paths]\n\nRead-only report of agent data, worktrees and dependency/build folders.\nWithout -p it scans agent folders only (plus `projects` from config).\n--top and --min-mb show only the biggest rows; the summary still counts everything.")?;
        return Ok(ExitCode::SUCCESS);
    }
    no_positionals(&a, Some("-p"))?;
    let previous = a
        .one("compare")
        .map(|path| {
            let contents = std::fs::read_to_string(path)
                .map_err(|e| format!("cannot read comparison file '{path}': {e}"))?;
            agentdisk_core::json::parse(contents.strip_prefix('\u{feff}').unwrap_or(&contents))
                .map_err(|e| format!("invalid JSON in comparison file '{path}': {e}"))
        })
        .transpose()?;
    let cfg = config::load();
    print_warnings(&cfg);
    let view = scan::View {
        limit: a.num("top")?.map(|n| n as usize),
        min_bytes: a.num("min-mb")?.unwrap_or(0).saturating_mul(1024 * 1024),
        full_paths: full_paths(&a),
    };
    let r = scan::run(&scan_options(&a, &cfg)?);
    if let Some(previous) = previous {
        // Compare everything, also what --top does not show.
        let changes = compare::compare(&previous, &scan::to_json(&r))?;
        let mut snapshot = scan::to_json_view(&r, &view);
        if a.has("json") {
            if let Value::Obj(fields) = &mut snapshot {
                fields.push(("changes".into(), changes.to_json()));
            }
            outln!("{}", snapshot.pretty())?;
        } else {
            out!(
                "{}{}",
                scan::render_view(&r, &view),
                changes.render(view.full_paths)
            )?;
        }
    } else if a.has("json") {
        outln!("{}", scan::to_json_view(&r, &view).pretty())?;
    } else {
        out!("{}", scan::render_view(&r, &view))?;
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_explain(rest: &[String]) -> Result<ExitCode, CliError> {
    let a = parse(rest, &[], &["json"])?;
    if a.has("help") || a.pos.is_empty() {
        outln!("agentdisk explain <dir>... [--json]\n\nRead-only. Says what a folder is (agent data, worktree, build folder),\nwho made it, and whether `agentdisk plan` would clean it, and why.\n\nSeveral folders: --json prints one array in the order given. A folder that\ncannot be read is reported ({{\"path\", \"error\"}} in JSON, stderr in text), the\nrest still run, and the exit code is 1.")?;
        return Ok(if a.pos.is_empty() && !a.has("help") {
            ExitCode::from(2)
        } else {
            ExitCode::SUCCESS
        });
    }
    each_folder(&a, |p| {
        let e = explain::explain(Path::new(p))?;
        Ok((explain::to_json(&e), explain::render(&e)))
    })
}

/// Run `one` (JSON and text output for a folder) over every folder given.
/// One folder: its output as before, and an error ends the run (exit 2).
/// Several: `--json` prints one array in the order given; a folder that
/// fails becomes `{"path", "error"}` (text: an error on stderr) and the
/// rest still run, then the exit code is 1.
fn each_folder(
    a: &Args,
    one: impl Fn(&str) -> Result<(Value, String), String>,
) -> Result<ExitCode, CliError> {
    let json = a.has("json");
    if let [p] = a.pos.as_slice() {
        let (v, text) = one(p)?;
        if json {
            outln!("{v}")?;
        } else {
            out!("{text}")?;
        }
        return Ok(ExitCode::SUCCESS);
    }
    let (mut all, mut failed) = (Vec::new(), false);
    for p in &a.pos {
        match one(p) {
            Ok((v, _)) if json => all.push(v),
            Ok((_, text)) => out!("{text}")?,
            Err(e) => {
                failed = true;
                if json {
                    all.push(Value::obj(vec![
                        ("schema_version", 1u64.into()),
                        ("path", p.as_str().into()),
                        ("error", e.into()),
                    ]));
                } else {
                    eprintln!("error: {e}");
                }
            }
        }
    }
    if json {
        outln!("{}", Value::Arr(all))?;
    }
    Ok(ExitCode::from(failed as u8))
}

fn cmd_size(rest: &[String]) -> Result<ExitCode, CliError> {
    let a = parse(rest, &["threads"], &["json"])?;
    if a.has("help") || a.pos.is_empty() {
        outln!("agentdisk size <dir>... [--json] [--threads N]\n\nMeasure folders. Read-only. Symlinks and junctions are not followed;\nhardlinked files are counted once.\n\nSeveral folders: --json prints one array in the order given. A folder that\ncannot be read is reported ({{\"path\", \"error\"}} in JSON, stderr in text), the\nrest still run, and the exit code is 1.")?;
        return Ok(if a.pos.is_empty() && !a.has("help") {
            ExitCode::from(2)
        } else {
            ExitCode::SUCCESS
        });
    }
    let threads = a
        .num("threads")?
        .map(|n| n.max(1) as usize)
        .unwrap_or_else(size::default_threads);
    each_folder(&a, |p| {
        let t = size::measure(Path::new(p), threads).map_err(|e| format!("{p}: {e}"))?;
        let v = size::to_json(p, &t);
        let mut s = format!(
            "{p}\n  files {}   folders {}   links skipped {}   errors {}\n",
            t.files, t.dirs, t.links_skipped, t.errors
        );
        for (label, bytes) in [
            ("size:             ", t.logical_bytes),
            ("on disk:          ", t.allocated_bytes),
            ("freed if deleted: ", t.reclaimable_bytes),
        ] {
            s.push_str(&format!(
                "  {label} {:>12}  ({bytes} bytes)\n",
                human(bytes)
            ));
        }
        if t.hardlinked_files > 0 {
            s.push_str(&format!(
                "  {} hardlinked file(s), counted once\n",
                t.hardlinked_files
            ));
        }
        Ok((v, s))
    })
}

fn cmd_advise(rest: &[String]) -> Result<ExitCode, CliError> {
    let a = parse(rest, SCAN_FLAGS, &["json", "no-agents"])?;
    if a.has("help") {
        outln!("agentdisk advise [-p <dir>]... [--json] [--depth N] [--threads N]\n                 [--adapters <dir>] [--no-agents]\n\nSuggestions only; agentdisk never runs them.")?;
        return Ok(ExitCode::SUCCESS);
    }
    no_positionals(&a, Some("-p"))?;
    let cfg = config::load();
    print_warnings(&cfg);
    let r = scan::run(&scan_options(&a, &cfg)?);
    let list = advise::advise(&r);
    if a.has("json") {
        outln!("{}", advise::to_json(&list).pretty())?;
    } else {
        out!("{}", advise::render(&list))?;
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_plan(rest: &[String]) -> Result<ExitCode, CliError> {
    let mut valued = SCAN_FLAGS.to_vec();
    valued.extend(["worktree-days", "build-days", "free", "at"]);
    let a = parse(
        rest,
        &valued,
        &[
            "json",
            "no-agents",
            "no-worktrees",
            "no-build",
            "no-agent-caches",
            "full-paths",
        ],
    )?;
    if a.has("help") {
        outln!("agentdisk plan [-p <dir>]... [--worktree-days N] [--build-days N]\n                [--free <GB> [--at <dir>]] [--no-worktrees] [--no-build] [--no-agent-caches] [--json]\n                [--depth N] [--threads N] [--adapters <dir>] [--no-agents] [--full-paths]\n\nMakes and saves a cleanup plan. Moves nothing. A person applies it with\n`agentdisk apply <id>` in a terminal.\n\n--free <GB> plans only what is needed to free that much, the cheapest to rebuild\nfirst, on the drive of --at (default: the first projects folder, or home).")?;
        return Ok(ExitCode::SUCCESS);
    }
    no_positionals(&a, Some("-p"))?;
    if a.has("at") && !a.has("free") {
        return Err("--at only works with --free".to_string().into());
    }
    let cfg = config::load();
    print_warnings(&cfg);
    let opts = PlanOptions {
        free_bytes: a.num("free")?.map(|gb| gb.saturating_mul(fit::GIB)),
        free_at: a.one("at").map(PathBuf::from),
        scan: scan_options(&a, &cfg)?,
        worktree_days: a.num("worktree-days")?.unwrap_or(cfg.worktree_days),
        build_days: a.num("build-days")?.unwrap_or(cfg.build_days),
        worktrees: !a.has("no-worktrees"),
        build: !a.has("no-build"),
        agent_caches: !a.has("no-agent-caches"),
    };
    let (plan, _) = cleanup::plan_now(&opts);
    let path = cleanup::save(&plan).map_err(|e| format!("could not save plan: {e}"))?;
    if a.has("json") {
        outln!("{}", cleanup::plan_to_json(&plan).pretty())?;
    } else {
        out!(
            "{}",
            cleanup::render_plan_with_paths(&plan, Some(&path), full_paths(&a))
        )?;
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_plans(rest: &[String]) -> Result<ExitCode, CliError> {
    let a = parse(rest, &["older-than"], &["json", "prune", "dry-run"])?;
    if a.has("help") {
        outln!("agentdisk plans [--json]\nagentdisk plans --prune [--older-than DAYS (default 30)] [--dry-run]\n\nWithout --prune it is read-only: it lists the saved cleanup plans, newest first,\nwith what each would free and whether it was applied.\n\n--prune removes the saved plan files that are no longer useful: empty, restored\nand purged plans, and plans never applied that are older than --older-than days.\nIt never removes an applied plan (restore and purge --plan need its id), an\nunreadable file, the quarantine or anything outside the plans folder.\n--dry-run lists what would be removed and removes nothing.")?;
        return Ok(ExitCode::SUCCESS);
    }
    no_positionals(&a, None)?;
    if !a.has("prune") {
        for flag in ["older-than", "dry-run"] {
            if a.has(flag) {
                return Err(format!("--{flag} only works with --prune").into());
            }
        }
        let list = cleanup::list_plans();
        if a.has("json") {
            outln!("{}", cleanup::plans_to_json(&list).pretty())?;
        } else {
            out!("{}", cleanup::render_plans(&list))?;
        }
        return Ok(ExitCode::SUCCESS);
    }
    if a.has("json") {
        return Err("--json does not work with --prune".to_string().into());
    }
    let days = a.num("older-than")?.unwrap_or(30);
    let dry = a.has("dry-run");
    let report = cleanup::prune_plans(days, dry);
    let verb = if dry { "Would remove" } else { "Removed" };
    for p in &report.removed {
        outln!("{verb} plan {} ({})", p.id, p.state)?;
    }
    for (id, why) in &report.kept {
        outln!("Kept plan file {id}: {why}")?;
    }
    for (id, why) in &report.failed {
        outln!("Could not remove plan {id}: {why}")?;
    }
    let kept = report.kept.len() + report.kept_count;
    if report.removed.is_empty() && report.failed.is_empty() {
        outln!("No saved plans to prune ({kept} kept).")?;
    } else {
        outln!(
            "{verb} {} plan file(s), kept {kept}. Quarantine and journals were not touched.",
            report.removed.len()
        )?;
    }
    Ok(if report.failed.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn apply_item_numbers(args: &Args, count: usize) -> Result<Option<HashSet<usize>>, String> {
    let (flag, skip) = match (args.has("only"), args.has("skip")) {
        (false, false) => return Ok(None),
        (true, true) => return Err("--only and --skip cannot be used together".into()),
        (true, false) => ("only", false),
        (false, true) => ("skip", true),
    };
    let mut numbers = HashSet::new();
    for list in args.many(flag) {
        for part in list.split(',') {
            let number = part.trim().parse::<usize>().map_err(|_| {
                format!("--{flag} expects comma-separated item numbers, got '{part}'")
            })?;
            if !(1..=count).contains(&number) {
                return Err(format!(
                    "unknown item number {number}: the plan contains {count} item(s)"
                ));
            }
            numbers.insert(number);
        }
    }
    if skip {
        numbers = (1..=count).filter(|n| !numbers.contains(n)).collect();
    }
    Ok(Some(numbers))
}

fn cmd_apply(rest: &[String]) -> Result<ExitCode, CliError> {
    let a = parse(rest, &["only", "skip"], &["dry-run"])?;
    if a.has("help") || a.pos.is_empty() {
        outln!("agentdisk apply <plan-id|latest> [--dry-run] [--only N,N | --skip N,N]\n\nRe-checks each selected item, then moves it to quarantine. Nothing is deleted.\nMust be run by a person in an interactive terminal.")?;
        return Ok(if a.pos.is_empty() && !a.has("help") {
            ExitCode::from(2)
        } else {
            ExitCode::SUCCESS
        });
    }
    if a.pos.len() != 1 {
        return Err(format!(
            "unexpected argument '{}'; use comma-separated item numbers with --only or --skip",
            a.pos[1]
        )
        .into());
    }
    let plan = cleanup::load(&a.pos[0])?;
    let numbers = apply_item_numbers(&a, plan.items.len())?;
    plan.validate_selection(numbers.as_ref())?;
    let chosen: Vec<_> = plan
        .selected_items(numbers.as_ref())
        .map(|(_, i)| i)
        .collect();
    if chosen.is_empty() {
        outln!("Plan {} has nothing to apply.", plan.id)?;
        return Ok(ExitCode::SUCCESS);
    }
    let dry = a.has("dry-run");
    if !dry {
        outln!(
            "Plan {}: {} item(s), up to {}.",
            plan.id,
            chosen.len(),
            human(chosen.iter().map(|i| i.bytes).sum())
        )?;
        for i in chosen {
            outln!(
                "  {:>10}  {}  {}",
                human(i.bytes),
                i.label,
                display(&i.path)
            )?;
        }
        outln!(
            "Items are moved to quarantine, not deleted. `{} restore {}` undoes it.",
            agentdisk_core::util::cmd(),
            plan.id
        )?;
        if !human_confirms("moving these items to quarantine", &plan.code())? {
            outln!("Cancelled. Nothing changed.")?;
            return Ok(ExitCode::SUCCESS);
        }
    }
    let out = cleanup::apply_selected(&plan, numbers.as_ref(), dry)?;
    let verb = if dry { "Would move" } else { "Moved" };
    let total: u64 = out.moved.iter().map(|m| m.bytes).sum();
    outln!("{verb} {} item(s), {}:", out.moved.len(), human(total))?;
    for m in &out.moved {
        outln!("  {}  →  {}", display(&m.original), display(&m.quarantine))?;
    }
    if !out.skipped.is_empty() {
        outln!("Skipped {} item(s):", out.skipped.len())?;
        for (p, why) in &out.skipped {
            outln!("  {}: {why}", display(p))?;
        }
    }
    if !dry && !out.moved.is_empty() {
        let cmd = agentdisk_core::util::cmd();
        outln!(
            "\nSpace is freed for good after `{cmd} purge` (items older than 7 days).\nUndo now: {cmd} restore {}",
            plan.id
        )?;
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_restore(rest: &[String]) -> Result<ExitCode, CliError> {
    let a = parse(rest, &[], &["dry-run", "json"])?;
    if a.has("help") || a.pos.is_empty() {
        outln!("agentdisk restore <plan-id> [--dry-run] [--json]\n\nMoves a plan's quarantined items back to where they were.\nUse an explicit plan ID from `agentdisk quarantine`; restore does not accept 'latest'.\n--dry-run checks the current paths and reports what would be restored without trying to move files or update the journal.\n--json prints per-item outcomes and counts.")?;
        return Ok(if a.pos.is_empty() && !a.has("help") {
            ExitCode::from(2)
        } else {
            ExitCode::SUCCESS
        });
    }
    let id = &a.pos[0];
    if id == "latest" {
        return Err(CliError::Message(format!(
            "restore does not accept 'latest'; choose a plan ID from `{} quarantine`",
            agentdisk_core::util::cmd()
        )));
    }
    cleanup::check_plan_id(id)?;
    let dry_run = a.has("dry-run");
    let report = cleanup::restore_report(id, dry_run);
    if a.has("json") {
        outln!("{}", report.to_json().pretty())?;
    } else if dry_run {
        outln!("Would restore {} item(s).", report.ready_count())?;
        for item in &report.items {
            let original = display(&item.entry.original);
            if let Some(why) = &item.reason {
                outln!("  skip {original}: {why}")?;
            } else {
                outln!("  restore {original}")?;
            }
        }
        if let Some(err) = &report.error {
            eprintln!("  problem: {err}");
        }
    } else {
        outln!("Restored {} item(s).", report.ready_count())?;
        for item in report.items.iter().filter(|i| i.reason.is_none()) {
            outln!("  {}", display(&item.entry.original))?;
        }
        for why in report.problems() {
            eprintln!("  problem: {why}");
        }
    }
    let failed = report.problems().next().is_some();
    Ok(ExitCode::from(failed as u8))
}

fn cmd_purge(rest: &[String]) -> Result<ExitCode, CliError> {
    let a = parse(rest, &["older-than", "plan"], &["dry-run"])?;
    if a.has("help") {
        outln!("agentdisk purge [--older-than DAYS (default 7)] [--plan <id>] [--dry-run]\n\nDeletes quarantined items for good. Must be run by a person in a terminal.")?;
        return Ok(ExitCode::SUCCESS);
    }
    no_positionals(&a, Some("--plan"))?;
    let days = a.num("older-than")?.unwrap_or(7);
    let (list, refused, quarantined) = cleanup::purge_candidates(a.one("plan"), days)?;
    let status = |problems: bool| {
        if problems {
            ExitCode::from(1)
        } else {
            ExitCode::SUCCESS
        }
    };
    for p in &refused {
        eprintln!("  problem: {p}");
    }
    if list.is_empty() {
        if refused.is_empty() {
            match a.one("plan") {
                Some(plan) if quarantined == 0 => {
                    outln!("Nothing in quarantine for plan '{plan}'. See the plans with: {} quarantine", agentdisk_core::util::cmd())?;
                    return Ok(ExitCode::from(1));
                }
                Some(plan) => outln!("Plan {plan} has {quarantined} item(s) in quarantine, none older than {days} day(s). Use --older-than 0 to delete them now.")?,
                None => outln!("Nothing in quarantine is older than {days} day(s).")?,
            }
        } else {
            outln!("Nothing was deleted.")?;
        }
        return Ok(status(!refused.is_empty()));
    }
    let total: u64 = list.iter().map(|(_, e)| e.bytes).sum();
    outln!(
        "{} item(s), {}, will be deleted for good:",
        list.len(),
        human(total)
    )?;
    for (_, e) in &list {
        outln!(
            "  {}  (was {})",
            display(&e.quarantine),
            display(&e.original)
        )?;
    }
    if a.has("dry-run") {
        return Ok(status(!refused.is_empty()));
    }
    if !human_confirms("permanent deletion", "delete")? {
        outln!("Cancelled. Nothing changed.")?;
        return Ok(ExitCode::SUCCESS);
    }
    let (freed, problems) = cleanup::purge(&list);
    outln!("Freed {}.", human(freed))?;
    for p in &problems {
        eprintln!("  problem: {p}");
    }
    Ok(status(!problems.is_empty() || !refused.is_empty()))
}

fn cmd_compact(rest: &[String]) -> Result<ExitCode, CliError> {
    let a = parse(rest, &["algo"], &["undo", "dry-run"])?;
    if a.has("help") || a.pos.is_empty() {
        outln!(
            "agentdisk compact <dir> [--algo xpress4k|xpress8k|xpress16k|lzx] [--undo] [--dry-run]\n\nTransparent compression for folders that are mostly read (SDKs, engine installs,\nold projects). Expect 1.3-2x. Refuses .git, node_modules, .venv, .godot,\nshared package stores and folders changed in the last {} days.",
            compact::MIN_IDLE_DAYS
        )?;
        return Ok(if a.pos.is_empty() && !a.has("help") {
            ExitCode::from(2)
        } else {
            ExitCode::SUCCESS
        });
    }
    let algo = a.one("algo").unwrap_or("xpress8k");
    if !compact::ALGORITHMS.contains(&algo) {
        return Err(format!(
            "unknown --algo '{algo}' (use {})",
            compact::ALGORITHMS.join(", ")
        )
        .into());
    }
    let undo = a.has("undo");
    let c = compact::check(Path::new(&a.pos[0]))?;
    outln!(
        "{}: {} on disk",
        display(&c.path),
        human(c.before.allocated_bytes)
    )?;
    outln!("Command: {}", compact::command(&c.path, algo, undo))?;
    if a.has("dry-run") || !cfg!(windows) {
        if !cfg!(windows) {
            outln!("agentdisk runs compression only on Windows; run the command above yourself.")?;
        }
        return Ok(ExitCode::SUCCESS);
    }
    if !human_confirms(if undo { "decompression" } else { "compression" }, "yes")? {
        outln!("Cancelled. Nothing changed.")?;
        return Ok(ExitCode::SUCCESS);
    }
    let after = compact::run(&c, algo, undo)?;
    out!("{}", compact::report(&c.before, &after))?;
    Ok(ExitCode::SUCCESS)
}

fn cmd_fit(rest: &[String]) -> Result<ExitCode, CliError> {
    let a = parse(
        rest,
        &["worktrees", "need", "at", "min-free-gb", "depth", "threads"],
        &["json"],
    )?;
    if a.has("help") {
        outln!("agentdisk fit [<repo folder>] [--worktrees N (default 1)] [--need GB] [--at <dir>]\n              [--min-free-gb N] [--depth N] [--threads N] [--json]\n\nRead-only. Says if new worktrees, a big install or a build still fit on the disk.\nOne worktree is estimated as the checkout plus the dependency and build folders the\nrepository has now. --need adds other space; with --worktrees 0 only that is checked.\n--at is where they will be created, when that is another drive.\nmin_free_gb from config.toml (default 20) must stay free.\n\nExit code: 0 it fits, 1 it does not, 2 wrong use.")?;
        return Ok(ExitCode::SUCCESS);
    }
    if let Some(extra) = a.pos.get(1) {
        return Err(format!("unexpected argument '{extra}'").into());
    }
    let cfg = config::load();
    print_warnings(&cfg);
    let f = fit::run(&fit::FitOptions {
        repo: PathBuf::from(a.pos.first().map(String::as_str).unwrap_or(".")),
        copies: a.num("worktrees")?.unwrap_or(1),
        extra_bytes: a.num("need")?.unwrap_or(0).saturating_mul(fit::GIB),
        at: a.one("at").map(PathBuf::from),
        keep_free_bytes: a
            .num("min-free-gb")?
            .unwrap_or(cfg.min_free_gb)
            .saturating_mul(fit::GIB),
        max_depth: a.num("depth")?.map(|n| n as usize).unwrap_or(cfg.max_depth),
        threads: a
            .num("threads")?
            .map(|n| n.max(1) as usize)
            .unwrap_or_else(size::default_threads),
    })?;
    if a.has("json") {
        outln!("{}", fit::to_json(&f).pretty())?;
    } else {
        out!("{}", fit::render(&f))?;
    }
    Ok(ExitCode::from(!f.fits() as u8))
}

fn cmd_check(rest: &[String]) -> Result<ExitCode, CliError> {
    let a = parse(
        rest,
        &["min-free-gb", "max-worktrees", "path"],
        &["json", "quiet"],
    )?;
    if a.has("help") {
        outln!("agentdisk check [--min-free-gb 20] [--max-worktrees 20] [--path <dir>] [--json] [--quiet]\n\nFast. Prints a warning when space is low or agent worktrees pile up.\nLooks at the home drive and at the drive of --path (default: the current folder).\nLimits default to min_free_gb and max_worktrees in config.toml (both 20 when unset).\nAlways exits 0, so it is safe in hooks. --quiet prints only warnings.")?;
        return Ok(ExitCode::SUCCESS);
    }
    no_positionals(&a, None)?;
    let cfg = config::load();
    print_warnings(&cfg);
    let h = check::run(
        a.num("min-free-gb")?.unwrap_or(cfg.min_free_gb),
        usize::try_from(a.num("max-worktrees")?.unwrap_or(cfg.max_worktrees as u64))
            .unwrap_or(usize::MAX),
        &cfg.adapters,
        &[PathBuf::from(a.one("path").unwrap_or("."))],
    );
    if a.has("json") {
        outln!("{}", check::to_json(&h))?;
    } else if !(a.has("quiet") && h.warnings.is_empty()) {
        out!("{}", check::render(&h))?;
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_adapters(rest: &[String]) -> Result<ExitCode, CliError> {
    let a = parse(rest, &["adapters"], &["json"])?;
    if a.has("help") {
        outln!("agentdisk adapters [--adapters <dir>]... [--json]\n\nList known agents and their data locations.")?;
        return Ok(ExitCode::SUCCESS);
    }
    no_positionals(&a, None)?;
    let cfg = config::load();
    let mut dirs = cfg.adapters.clone();
    dirs.extend(a.many("adapters").into_iter().map(PathBuf::from));
    let (list, warnings) = scan::load_adapters(&dirs);
    for w in warnings {
        eprintln!("warning: {w}");
    }
    if a.has("json") {
        use agentdisk_core::json::Value;
        let v: Vec<Value> = list
            .iter()
            .map(|ad| {
                Value::obj(vec![
                    ("schema_version", 1u64.into()),
                    ("id", ad.id.as_str().into()),
                    ("name", ad.name.as_str().into()),
                    ("vendor", ad.vendor.as_str().into()),
                    ("verified", ad.verified.clone().into()),
                    (
                        "paths",
                        ad.paths
                            .iter()
                            .map(|p| {
                                Value::obj(vec![
                                    ("id", p.id.as_str().into()),
                                    ("template", p.template.as_str().into()),
                                    ("class", p.class.as_str().into()),
                                    ("documented", p.documented.into()),
                                    (
                                        "found",
                                        (!agentdisk_core::paths::expand(&p.template).is_empty())
                                            .into(),
                                    ),
                                ])
                            })
                            .collect::<Vec<_>>()
                            .into(),
                    ),
                ])
            })
            .collect();
        outln!("{}", Value::Arr(v).pretty())?;
        return Ok(ExitCode::SUCCESS);
    }
    outln!(
        "Agents agentdisk knows ({}). ✓ = found on this computer.\n",
        list.len()
    )?;
    for ad in &list {
        let found: Vec<&adapters::PathEntry> = ad
            .paths
            .iter()
            .filter(|p| p.applies_here() && !agentdisk_core::paths::expand(&p.template).is_empty())
            .collect();
        outln!(
            "{} {} — {} [{}]",
            if found.is_empty() { " " } else { "✓" },
            ad.name,
            ad.vendor,
            ad.verified.as_deref().unwrap_or("unverified")
        )?;
        for p in ad.paths.iter().filter(|p| p.applies_here()) {
            let here = found.iter().any(|f| f.id == p.id);
            outln!(
                "    {} {:<20} {:<12} {}{}",
                if here { "✓" } else { "·" },
                p.id,
                p.class.as_str(),
                p.template,
                if p.documented { "" } else { "  (undocumented)" }
            )?;
        }
    }
    outln!(
        "\nAdd an agent: put a .toml file in {}",
        display(&agentdisk_core::paths::config_dir().join("adapters"))
    )?;
    Ok(ExitCode::SUCCESS)
}

fn cmd_config(rest: &[String]) -> Result<ExitCode, CliError> {
    let a = parse(rest, &[], &["init"])?;
    if a.has("help") {
        outln!("agentdisk config [--init]\n\nShow configuration paths and settings. --init writes an example file.")?;
        return Ok(ExitCode::SUCCESS);
    }
    no_positionals(&a, None)?;
    let path = config::path();
    if a.has("init") {
        if path.exists() {
            return Err(format!("{} already exists", display(&path)).into());
        }
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        std::fs::write(&path, config::EXAMPLE).map_err(|e| e.to_string())?;
        outln!("Wrote {}", display(&path))?;
        return Ok(ExitCode::SUCCESS);
    }
    outln!(
        "Config file: {}{}",
        display(&path),
        if path.exists() {
            ""
        } else {
            " (not created yet; use --init)"
        }
    )?;
    outln!(
        "Data folder: {}",
        display(&agentdisk_core::paths::data_dir())
    )?;
    let cfg = config::load();
    print_warnings(&cfg);
    outln!(
        "projects: {:?}",
        cfg.projects.iter().map(|p| display(p)).collect::<Vec<_>>()
    )?;
    outln!("keep: {:?}", cfg.keep)?;
    outln!(
        "worktree_days = {}, build_days = {}, max_depth = {}",
        cfg.worktree_days,
        cfg.build_days,
        cfg.max_depth
    )?;
    outln!(
        "min_free_gb = {}, max_worktrees = {}",
        cfg.min_free_gb,
        cfg.max_worktrees
    )?;
    Ok(ExitCode::SUCCESS)
}

const SHELLS: &[&str] = &["bash", "zsh", "fish", "powershell"];

/// Commands and their options, shared by completion scripts and tests.
const COMPLETION_COMMANDS: &[(&str, &[&str])] = &[
    (
        "scan",
        &[
            "-p",
            "--projects",
            "--adapters",
            "--threads",
            "--depth",
            "--json",
            "--compare",
            "--top",
            "--min-mb",
            "--no-agents",
            "--full-paths",
        ],
    ),
    ("size", &["--threads", "--json"]),
    ("explain", &["--json"]),
    (
        "advise",
        &[
            "-p",
            "--projects",
            "--adapters",
            "--threads",
            "--depth",
            "--json",
            "--no-agents",
        ],
    ),
    (
        "plan",
        &[
            "-p",
            "--projects",
            "--adapters",
            "--threads",
            "--depth",
            "--json",
            "--worktree-days",
            "--build-days",
            "--free",
            "--at",
            "--no-agents",
            "--no-worktrees",
            "--no-build",
            "--no-agent-caches",
            "--full-paths",
        ],
    ),
    ("plans", &["--older-than", "--json", "--prune", "--dry-run"]),
    ("apply", &["--only", "--skip", "--dry-run"]),
    ("restore", &["--dry-run", "--json"]),
    ("purge", &["--older-than", "--plan", "--dry-run"]),
    ("quarantine", &[]),
    ("compact", &["--algo", "--undo", "--dry-run"]),
    (
        "fit",
        &[
            "--worktrees",
            "--need",
            "--at",
            "--min-free-gb",
            "--depth",
            "--threads",
            "--json",
        ],
    ),
    (
        "check",
        &[
            "--min-free-gb",
            "--max-worktrees",
            "--path",
            "--json",
            "--quiet",
        ],
    ),
    ("adapters", &["--adapters", "--json"]),
    ("config", &["--init"]),
    ("mcp", &[]),
    ("completions", &[]),
];

fn commands_space() -> String {
    COMPLETION_COMMANDS
        .iter()
        .map(|(c, _)| *c)
        .collect::<Vec<_>>()
        .join(" ")
}

fn completions_bash() -> String {
    let mut s = String::from(
        "# bash completion for agentdisk\n_agentdisk() {\n    local cur=\"${COMP_WORDS[COMP_CWORD]}\"\n    if [ \"$COMP_CWORD\" -eq 1 ]; then\n        COMPREPLY=( $(compgen -W \"",
    );
    s.push_str(&commands_space());
    s.push_str(" -h --help -V --version\" -- \"$cur\") )\n        return\n    fi\n    case \"${COMP_WORDS[1]}\" in\n");
    for (cmd, opts) in COMPLETION_COMMANDS {
        s.push_str(&format!(
            "        {cmd})\n            COMPREPLY=( $(compgen -W \"{} --help\" -- \"$cur\") )\n            ;;\n",
            opts.join(" ")
        ));
    }
    s.push_str("    esac\n}\ncomplete -F _agentdisk agentdisk\n");
    s
}

fn completions_zsh() -> String {
    let mut s =
        String::from("#compdef agentdisk\n_agentdisk() {\n    local -a commands\n    commands=(");
    s.push_str(&commands_space());
    s.push_str(")\n    if (( CURRENT == 2 )); then\n        _describe 'command' commands\n        return\n    fi\n    case $words[2] in\n");
    for (cmd, opts) in COMPLETION_COMMANDS {
        let mut all = opts.to_vec();
        all.push("--help");
        s.push_str(&format!(
            "        {cmd})\n            compadd -- {}\n            ;;\n",
            all.join(" ")
        ));
    }
    s.push_str("    esac\n}\ncompdef _agentdisk agentdisk\n");
    s
}

fn completions_fish() -> String {
    let mut s = String::from("# fish completion for agentdisk\ncomplete -c agentdisk -f\n");
    for (cmd, opts) in COMPLETION_COMMANDS {
        s.push_str(&format!(
            "complete -c agentdisk -n __fish_use_subcommand -a {cmd}\n"
        ));
        let mut all = opts.to_vec();
        all.push("--help");
        s.push_str(&format!(
            "complete -c agentdisk -n \"__fish_seen_subcommand_from {cmd}\" -a \"{}\"\n",
            all.join(" ")
        ));
    }
    s
}

fn completions_powershell() -> String {
    let list = |items: &[&str]| {
        items
            .iter()
            .map(|i| format!("'{}'", i.replace('\'', "''")))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut s = String::from(
        "# PowerShell completion for agentdisk\nRegister-ArgumentCompleter -Native -CommandName agentdisk -ScriptBlock {\n    param($wordToComplete, $commandAst, $cursorPosition)\n    $commands = @(",
    );
    let names: Vec<&str> = COMPLETION_COMMANDS.iter().map(|(c, _)| *c).collect();
    s.push_str(&list(&names));
    s.push_str(")\n    $options = @{\n");
    for (cmd, opts) in COMPLETION_COMMANDS {
        s.push_str(&format!("        '{cmd}' = @({})\n", list(opts)));
    }
    s.push_str(
        "    }\n    $tokens = @($commandAst.CommandElements | ForEach-Object { $_.ToString() })\n    $sub = if ($tokens.Count -ge 2) { $tokens[1] } else { '' }\n    if ($options.ContainsKey($sub)) {\n        $candidates = $options[$sub] + @('--help')\n    } else {\n        $candidates = $commands + @('-h', '--help', '-V', '--version')\n    }\n    $candidates | Where-Object { $_ -like \"$wordToComplete*\" } | ForEach-Object {\n        [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)\n    }\n}\n",
    );
    s
}

fn cmd_completions(rest: &[String]) -> Result<ExitCode, CliError> {
    let a = parse(rest, &[], &["help"])?;
    if a.has("help") {
        outln!("agentdisk completions <bash|zsh|fish|powershell>\n\nPrint a shell completion script for one of these shells.")?;
        return Ok(ExitCode::SUCCESS);
    }
    if let Some(extra) = a.pos.get(1) {
        return Err(format!("unexpected argument '{extra}'").into());
    }
    let Some(shell) = a.pos.first() else {
        return Err("completions needs a shell: bash, zsh, fish or powershell"
            .to_string()
            .into());
    };
    let script = match shell.as_str() {
        "bash" => completions_bash(),
        "zsh" => completions_zsh(),
        "fish" => completions_fish(),
        "powershell" => completions_powershell(),
        other => {
            return Err(format!(
                "unknown shell '{other}'. Choose one of: {}",
                SHELLS.join(", ")
            )
            .into())
        }
    };
    out!("{script}")?;
    Ok(ExitCode::SUCCESS)
}

fn run(args: &[String]) -> Result<ExitCode, CliError> {
    let Some(cmd) = args.first() else {
        outln!("{HELP}")?;
        return Ok(ExitCode::SUCCESS);
    };
    let rest = &args[1..];
    match cmd.as_str() {
        "-h" | "--help" | "help" => match rest {
            [] => {
                outln!("{HELP}")?;
                Ok(ExitCode::SUCCESS)
            }
            [topic] => run_command(topic, &["--help".into()]),
            [_, extra, ..] => Err(format!("unexpected argument '{extra}'").into()),
        },
        "-V" | "--version" | "version" => {
            if let Some(extra) = rest.first() {
                return Err(format!("unexpected argument '{extra}'").into());
            }
            outln!("agentdisk {VERSION}")?;
            Ok(ExitCode::SUCCESS)
        }
        _ => run_command(cmd, rest),
    }
}

fn run_command(cmd: &str, rest: &[String]) -> Result<ExitCode, CliError> {
    match cmd {
        "scan" => cmd_scan(rest),
        "size" => cmd_size(rest),
        "explain" => cmd_explain(rest),
        "advise" => cmd_advise(rest),
        "plan" => cmd_plan(rest),
        "plans" => cmd_plans(rest),
        "apply" => cmd_apply(rest),
        "restore" => cmd_restore(rest),
        "purge" => cmd_purge(rest),
        "quarantine" => {
            out!("{}", cleanup::render_quarantine())?;
            Ok(ExitCode::SUCCESS)
        }
        "compact" => cmd_compact(rest),
        "fit" => cmd_fit(rest),
        "check" => cmd_check(rest),
        "adapters" => cmd_adapters(rest),
        "config" => cmd_config(rest),
        "completions" => cmd_completions(rest),
        "mcp" => {
            let a = parse(rest, &[], &[])?;
            if a.has("help") {
                outln!("agentdisk mcp\n\nRun the MCP server on standard input and output.")?;
                return Ok(ExitCode::SUCCESS);
            }
            no_positionals(&a, None)?;
            mcp::serve()?;
            Ok(ExitCode::SUCCESS)
        }
        other => Err(format!("unknown command '{other}'. Run `agentdisk --help`.").into()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => code,
        Err(CliError::Output(e)) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}
