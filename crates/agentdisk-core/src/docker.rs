//! Read-only Docker and Podman usage reported by `advise`.
//!
//! Only `system df`, `images` and `volume ls` are ever invoked. Every call is
//! bounded by a short timeout so a stopped daemon cannot stall a scan.

use crate::advise::Advice;
use crate::json::{self, Value};
use crate::size::human;
use std::io::Read;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const QUERY_TIMEOUT: Duration = Duration::from_secs(2);

/// One row of `system df` (images, containers, volumes or build cache).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Part {
    pub count: u64,
    pub active: u64,
    pub bytes: u64,
    pub reclaimable: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Usage {
    pub tool: &'static str,
    pub images: Part,
    pub containers: Part,
    pub volumes: Part,
    pub build_cache: Part,
    pub agent_images: Vec<AgentItem>,
    pub agent_volumes: Vec<AgentItem>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentItem {
    pub agent: &'static str,
    pub name: String,
    pub bytes: Option<u64>,
}

impl Usage {
    pub fn total_bytes(&self) -> u64 {
        self.images
            .bytes
            .saturating_add(self.volumes.bytes)
            .saturating_add(self.build_cache.bytes)
    }
}

/// Known agents and the words that identify them in image or volume names.
const KNOWN_AGENTS: &[(&str, &[&str])] = &[
    ("Claude Code", &["claude", "anthropic"]),
    ("OpenAI Codex", &["codex", "openai"]),
    ("Cursor", &["cursor"]),
    ("Gemini CLI", &["gemini"]),
    ("GitHub Copilot", &["copilot"]),
    ("Aider", &["aider"]),
    ("Cline", &["cline"]),
    ("OpenHands", &["openhands"]),
    ("Windsurf", &["windsurf"]),
    ("Goose", &["goose"]),
    ("OpenCode", &["opencode"]),
    ("Devin", &["devin"]),
];

/// Query Docker, then Podman. Returns `None` when neither answers in time.
pub fn usage() -> Option<Usage> {
    for bin in ["docker", "podman"] {
        let Some(out) = run_readonly(bin, &["system", "df", "--format", "{{json .}}"]) else {
            continue;
        };
        let Some(mut u) = parse_df(&out, if bin == "docker" { "Docker" } else { "Podman" }) else {
            continue;
        };
        if let Some(out) = run_readonly(bin, &["images", "--format", "{{json .}}"]) {
            u.agent_images = attribute_agents(&parse_images(&out));
        }
        if let Some(out) = run_readonly(bin, &["volume", "ls", "--format", "{{json .}}"]) {
            u.agent_volumes = attribute_agents(&parse_volumes(&out));
        }
        return Some(u);
    }
    None
}

/// Run one read-only command with a hard timeout. Never passes a mutating verb.
fn run_readonly(bin: &str, args: &[&str]) -> Option<String> {
    let mut cmd = Command::new(bin);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = cmd.spawn().ok()?;
    let mut stdout = child.stdout.take()?;
    let reader = thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stdout.read_to_end(&mut buf);
        buf
    });
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if start.elapsed() >= QUERY_TIMEOUT => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
            Ok(None) => thread::sleep(Duration::from_millis(20)),
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    };
    let bytes = reader.join().ok()?;
    if !status.success() {
        return None;
    }
    String::from_utf8(bytes).ok()
}

/// Parse `docker system df --format '{{json .}}'` or Podman's JSON output.
pub fn parse_df(output: &str, tool: &'static str) -> Option<Usage> {
    let mut u = Usage {
        tool,
        images: Part::default(),
        containers: Part::default(),
        volumes: Part::default(),
        build_cache: Part::default(),
        agent_images: Vec::new(),
        agent_volumes: Vec::new(),
    };
    let mut seen = false;
    for row in json_rows(output) {
        let Some(kind) = row.get("Type").and_then(Value::as_str) else {
            continue;
        };
        let part = Part {
            count: field_u64(&row, "TotalCount"),
            active: field_u64(&row, "Active"),
            bytes: row
                .get("Size")
                .and_then(Value::as_str)
                .and_then(parse_size)
                .unwrap_or(0),
            reclaimable: row
                .get("Reclaimable")
                .and_then(Value::as_str)
                .and_then(parse_size)
                .unwrap_or(0),
        };
        match kind.to_ascii_lowercase().as_str() {
            "images" | "image" => u.images = part,
            "containers" | "container" => u.containers = part,
            "local volumes" | "volumes" | "volume" => u.volumes = part,
            "build cache" | "buildcache" => u.build_cache = part,
            _ => continue,
        }
        seen = true;
    }
    seen.then_some(u)
}

fn field_u64(row: &Value, key: &str) -> u64 {
    match row.get(key) {
        Some(Value::Str(s)) => s.trim().parse().unwrap_or(0),
        Some(v) => v.as_u64().unwrap_or(0),
        None => 0,
    }
}

/// JSON rows may be newline-delimited objects (Docker) or one array (Podman).
fn json_rows(output: &str) -> Vec<Value> {
    let trimmed = output.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    if trimmed.starts_with('[') {
        return json::parse(trimmed)
            .ok()
            .and_then(|v| v.as_arr().map(|a| a.to_vec()))
            .unwrap_or_default();
    }
    trimmed
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| json::parse(l.trim()).ok())
        .collect()
}

/// Parse a Docker/Podman human size such as `4.35GB`, `850MB (50%)`, `0B`,
/// `1.5GiB`. Decimal units use powers of 1000, binary units powers of 1024.
pub fn parse_size(text: &str) -> Option<u64> {
    let s = text.trim();
    let end = s
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(s.len());
    if end == 0 {
        return None;
    }
    let value: f64 = s[..end].parse().ok()?;
    let unit: String = s[end..]
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_alphabetic())
        .collect();
    let mult = match unit.to_ascii_lowercase().as_str() {
        "" | "b" | "bytes" => 1.0,
        "kb" | "k" | "mb" | "m" | "gb" | "g" | "tb" | "t" | "pb" | "p" => {
            match unit.to_ascii_lowercase().as_str() {
                "kb" | "k" => 1e3,
                "mb" | "m" => 1e6,
                "gb" | "g" => 1e9,
                "tb" | "t" => 1e12,
                _ => 1e15,
            }
        }
        "kib" | "ki" | "mib" | "mi" | "gib" | "gi" | "tib" | "ti" | "pib" | "pi" => {
            match unit.to_ascii_lowercase().as_str() {
                "kib" | "ki" => 1024.0,
                "mib" | "mi" => 1024.0 * 1024.0,
                "gib" | "gi" => 1024.0 * 1024.0 * 1024.0,
                "tib" | "ti" => 1024.0 * 1024.0 * 1024.0 * 1024.0,
                _ => 1024.0 * 1024.0 * 1024.0 * 1024.0 * 1024.0,
            }
        }
        _ => return None,
    };
    (value >= 0.0).then(|| (value * mult).round() as u64)
}

/// Image references and sizes from `docker images --format '{{json .}}'`.
fn parse_images(output: &str) -> Vec<(String, Option<u64>)> {
    let mut out = Vec::new();
    for row in json_rows(output) {
        let Some(repo) = row.get("Repository").and_then(Value::as_str) else {
            continue;
        };
        if repo.is_empty() || repo == "<none>" {
            continue;
        }
        let tag = row.get("Tag").and_then(Value::as_str).unwrap_or("");
        let name = if tag.is_empty() || tag == "<none>" {
            repo.to_string()
        } else {
            format!("{repo}:{tag}")
        };
        let bytes = row.get("Size").and_then(Value::as_str).and_then(parse_size);
        out.push((name, bytes));
    }
    out
}

/// Volume names from `docker volume ls --format '{{json .}}'`.
fn parse_volumes(output: &str) -> Vec<(String, Option<u64>)> {
    let mut out = Vec::new();
    for row in json_rows(output) {
        if let Some(name) = row.get("Name").and_then(Value::as_str) {
            if !name.is_empty() {
                out.push((name.to_string(), None));
            }
        }
    }
    out
}

fn attribute_agents(items: &[(String, Option<u64>)]) -> Vec<AgentItem> {
    let mut out = Vec::new();
    for (name, bytes) in items {
        let lower = name.to_ascii_lowercase();
        if let Some((agent, _)) = KNOWN_AGENTS
            .iter()
            .find(|(_, words)| words.iter().any(|w| contains_word(&lower, w)))
        {
            out.push(AgentItem {
                agent,
                name: name.clone(),
                bytes: *bytes,
            });
        }
    }
    out
}

fn contains_word(haystack: &str, word: &str) -> bool {
    let bytes = haystack.as_bytes();
    haystack.match_indices(word).any(|(i, _)| {
        let before = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
        let end = i + word.len();
        let after = end == bytes.len() || !bytes[end].is_ascii_alphanumeric();
        before && after
    })
}

/// Build the advice entry from parsed usage. Volumes are always user data.
pub fn advice(u: &Usage) -> Option<Advice> {
    if u.total_bytes() == 0 && u.images.count == 0 && u.volumes.count == 0 {
        return None;
    }
    let tool = u.tool;
    let cmd = if tool == "Docker" { "docker" } else { "podman" };
    let title = format!(
        "{tool} uses {}: images {}, build cache {}, volumes {} (user data)",
        human(u.total_bytes()),
        human(u.images.bytes),
        human(u.build_cache.bytes),
        human(u.volumes.bytes),
    );
    let mut detail = format!(
        "Images: {} ({} active, {} reclaimable). Build cache: {} ({} reclaimable). \
         Volumes: {} ({} active, {} reclaimable) — always user data, so keep a backup before removing one.",
        human(u.images.bytes),
        u.images.active,
        human(u.images.reclaimable),
        human(u.build_cache.bytes),
        human(u.build_cache.reclaimable),
        human(u.volumes.bytes),
        u.volumes.active,
        human(u.volumes.reclaimable),
    );
    if !u.agent_images.is_empty() {
        let names: Vec<String> = u
            .agent_images
            .iter()
            .map(|a| match a.bytes {
                Some(b) => format!("{} ({}: {})", a.name, a.agent, human(b)),
                None => format!("{} ({})", a.name, a.agent),
            })
            .collect();
        detail.push_str(&format!(
            " Image names that mention known agents: {}.",
            names.join(", ")
        ));
    }
    if !u.agent_volumes.is_empty() {
        let names: Vec<String> = u
            .agent_volumes
            .iter()
            .map(|a| format!("{} ({})", a.name, a.agent))
            .collect();
        detail.push_str(&format!(
            " Agent-named volumes (still user data): {}.",
            names.join(", ")
        ));
    }
    let saving = u
        .images
        .reclaimable
        .saturating_add(u.build_cache.reclaimable);
    Some(Advice {
        title,
        detail,
        saving: (saving > 0).then_some(saving),
        commands: vec![
            format!("{cmd} image prune          # dangling images only"),
            format!("{cmd} image prune -a       # all images not used by a container; check agent images first"),
            format!("{cmd} builder prune        # build cache; rebuilds on demand"),
            format!("{cmd} volume ls            # volumes are user data; inspect before removing"),
            format!("{cmd} volume rm <name>     # only after backing up the volume"),
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Saved from `docker system df --format '{{json .}}'` (Docker 27).
    const DOCKER_SYSTEM_DF: &str = r#"{"Type":"Images","TotalCount":"12","Active":"3","Size":"4.35GB","Reclaimable":"2.1GB (48%)"}
{"Type":"Containers","TotalCount":"4","Active":"2","Size":"120MB","Reclaimable":"60MB (50%)"}
{"Type":"Local Volumes","TotalCount":"5","Active":"1","Size":"1.5GB","Reclaimable":"1.2GB (80%)"}
{"Type":"Build Cache","TotalCount":"30","Active":"0","Size":"850MB","Reclaimable":"850MB"}
"#;

    // Saved from `podman system df --format json` (Podman 5).
    const PODMAN_SYSTEM_DF_JSON: &str = r#"[
      {"Type":"Images","TotalCount":9,"Active":2,"Size":"2.5GiB","Reclaimable":"1GiB (40%)"},
      {"Type":"Containers","TotalCount":2,"Active":1,"Size":"10MB","Reclaimable":"5MB (50%)"},
      {"Type":"Volumes","TotalCount":3,"Active":1,"Size":"500MB","Reclaimable":"400MB (80%)"},
      {"Type":"Build Cache","TotalCount":4,"Active":0,"Size":"256MiB","Reclaimable":"256MiB"}
    ]"#;

    const DOCKER_IMAGES: &str = r#"{"Repository":"ghcr.io/anthropics/claude-code","Tag":"latest","ID":"a1","Size":"1.25GB"}
{"Repository":"openai/codex-sandbox","Tag":"v1","ID":"b2","Size":"900MB"}
{"Repository":"my-app","Tag":"dev","ID":"c3","Size":"300MB"}
{"Repository":"registry.example/cursor-db","Tag":"16","ID":"d4","Size":"400MB"}
{"Repository":"scratch","Tag":"<none>","ID":"e5","Size":"10MB"}
"#;

    const DOCKER_VOLUMES: &str = r#"{"Name":"claude-code-cache","Driver":"local","Scope":"local"}
{"Name":"codex_work","Driver":"local","Scope":"local"}
{"Name":"pgdata","Driver":"local","Scope":"local"}
"#;

    #[test]
    fn parses_saved_docker_system_df() {
        let u = parse_df(DOCKER_SYSTEM_DF, "Docker").unwrap();
        assert_eq!(u.images.bytes, 4_350_000_000);
        assert_eq!(u.images.reclaimable, 2_100_000_000);
        assert_eq!(u.images.count, 12);
        assert_eq!(u.images.active, 3);
        assert_eq!(u.containers.bytes, 120_000_000);
        assert_eq!(u.volumes.bytes, 1_500_000_000);
        assert_eq!(u.volumes.reclaimable, 1_200_000_000);
        assert_eq!(u.build_cache.bytes, 850_000_000);
        assert_eq!(u.build_cache.count, 30);
        assert_eq!(u.total_bytes(), 6_700_000_000);
    }

    #[test]
    fn parses_saved_podman_json_array() {
        let u = parse_df(PODMAN_SYSTEM_DF_JSON, "Podman").unwrap();
        assert_eq!(u.tool, "Podman");
        assert_eq!(u.images.bytes, (2.5 * 1024.0 * 1024.0 * 1024.0_f64) as u64);
        assert_eq!(u.volumes.bytes, 500_000_000);
        assert_eq!(u.build_cache.bytes, 256 * 1024 * 1024);
        assert_eq!(u.build_cache.reclaimable, 256 * 1024 * 1024);
    }

    #[test]
    fn parses_sizes_and_rejects_junk() {
        assert_eq!(parse_size("0B"), Some(0));
        assert_eq!(parse_size("985kB"), Some(985_000));
        assert_eq!(parse_size("1.2GB (50%)"), Some(1_200_000_000));
        assert_eq!(parse_size("1.5GiB"), Some(1_610_612_736));
        assert_eq!(parse_size("N/A"), None);
        assert_eq!(parse_size(""), None);
        assert_eq!(parse_size("12XB"), None);
    }

    #[test]
    fn ignores_malformed_lines_and_empty_output() {
        let out = "not json\n{\"Type\":\"Images\",\"TotalCount\":\"1\",\"Active\":\"0\",\"Size\":\"10MB\",\"Reclaimable\":\"0B\"}\n";
        let u = parse_df(out, "Docker").unwrap();
        assert_eq!(u.images.bytes, 10_000_000);
        assert!(parse_df("", "Docker").is_none());
        assert!(parse_df("garbage", "Docker").is_none());
    }

    #[test]
    fn attributes_known_agents_in_image_and_volume_names() {
        let imgs = attribute_agents(&parse_images(DOCKER_IMAGES));
        assert_eq!(imgs.len(), 3);
        assert_eq!(imgs[0].agent, "Claude Code");
        assert_eq!(imgs[0].bytes, Some(1_250_000_000));
        assert_eq!(imgs[1].agent, "OpenAI Codex");
        assert_eq!(imgs[2].agent, "Cursor");
        let vols = attribute_agents(&parse_volumes(DOCKER_VOLUMES));
        assert_eq!(vols.len(), 2);
        assert_eq!(vols[0].agent, "Claude Code");
        assert_eq!(vols[1].agent, "OpenAI Codex");
        assert!(vols.iter().all(|v| v.bytes.is_none()));
    }

    #[test]
    fn advice_reports_numbers_and_never_suggests_volume_prune() {
        let mut u = parse_df(DOCKER_SYSTEM_DF, "Docker").unwrap();
        u.agent_images = attribute_agents(&parse_images(DOCKER_IMAGES));
        u.agent_volumes = attribute_agents(&parse_volumes(DOCKER_VOLUMES));
        let a = advice(&u).unwrap();
        let total = human(u.total_bytes());
        let images = human(u.images.bytes);
        let cache = human(u.build_cache.bytes);
        let volumes = human(u.volumes.bytes);
        assert!(
            a.title.contains(&format!("Docker uses {total}")),
            "{}",
            a.title
        );
        assert!(a.title.contains(&format!("images {images}")), "{}", a.title);
        assert!(
            a.title.contains(&format!("build cache {cache}")),
            "{}",
            a.title
        );
        assert!(
            a.title.contains(&format!("volumes {volumes} (user data)")),
            "{}",
            a.title
        );
        assert!(a.detail.contains("always user data"), "{}", a.detail);
        assert!(a.detail.contains("claude-code:latest"), "{}", a.detail);
        assert!(
            a.detail.contains("Agent-named volumes (still user data)"),
            "{}",
            a.detail
        );
        // Images reclaimable + build cache reclaimable only; volumes excluded.
        assert_eq!(a.saving, Some(2_950_000_000));
        assert!(a
            .commands
            .iter()
            .any(|c| c.contains("docker builder prune")));
        assert!(a.commands.iter().any(|c| c.contains("docker image prune")));
        assert!(a.commands.iter().any(|c| c.contains("docker volume ls")));
        for c in &a.commands {
            assert!(!c.contains("volume prune"), "{c}");
            assert!(!c.contains("system prune"), "{c}");
            assert!(!c.contains("--volumes"), "{c}");
        }
        assert!(advice(&Usage {
            tool: "Docker",
            images: Part::default(),
            containers: Part::default(),
            volumes: Part::default(),
            build_cache: Part::default(),
            agent_images: Vec::new(),
            agent_volumes: Vec::new(),
        })
        .is_none());
    }

    #[test]
    fn missing_binary_returns_none_without_error() {
        assert!(run_readonly("agentdisk-definitely-not-installed", &["system", "df"]).is_none());
    }

    #[test]
    fn known_agent_matching_uses_word_boundaries() {
        assert!(contains_word("my-claude-code:latest", "claude"));
        assert!(contains_word(
            "registry.example/anthropic/agent",
            "anthropic"
        ));
        assert!(!contains_word("claudette", "claude"));
        assert!(!contains_word("my_cursorless_image", "cursor"));
        assert!(contains_word("cursor-db:16", "cursor"));
    }
}
