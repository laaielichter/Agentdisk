//! MCP server over stdio (newline-delimited JSON-RPC 2.0).
//!
//! Tools are read-only, except `agentdisk_plan`, which writes a plan file.
//! There is deliberately **no** tool to apply, restore, purge or compact:
//! an AI agent can never approve its own deletion. A human runs
//! `agentdisk apply <id>` in a terminal and types a code.

use crate::advise;
use crate::check;
use crate::cleanup::{self, PlanOptions};
use crate::config;
use crate::explain;
use crate::fit::{self, FitOptions, GIB};
use crate::json::{self, Value};
use crate::scan::{self, ScanOptions, View};
use crate::size::{self, human};
use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const PROTOCOLS: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

fn projects_schema() -> Value {
    Value::obj(vec![
        ("type", "array".into()),
        ("items", Value::obj(vec![("type", "string".into())])),
        (
            "description",
            "Folders with repositories to scan. Defaults to `projects` in agentdisk's config.toml."
                .into(),
        ),
    ])
}

fn agent_schema() -> Value {
    Value::obj(vec![
        ("type", "array".into()),
        ("items", Value::obj(vec![("type", "string".into())])),
        (
            "description",
            "Only show these adapter ids, for example [\"codex\"]. Defaults to all agents.".into(),
        ),
    ])
}

fn fit_output_schema() -> Value {
    Value::obj(vec![
        ("type", "object".into()),
        (
            "properties",
            Value::obj(vec![
                (
                    "schema_version",
                    Value::obj(vec![("type", "integer".into())]),
                ),
                ("fits", Value::obj(vec![("type", "boolean".into())])),
                (
                    "repo",
                    Value::obj(vec![(
                        "type",
                        Value::Arr(vec!["string".into(), "null".into()]),
                    )]),
                ),
                ("at", Value::obj(vec![("type", "string".into())])),
                ("worktrees", Value::obj(vec![("type", "integer".into())])),
                (
                    "checkout_bytes",
                    Value::obj(vec![("type", "integer".into())]),
                ),
                (
                    "per_worktree_bytes",
                    Value::obj(vec![("type", "integer".into())]),
                ),
                ("extra_bytes", Value::obj(vec![("type", "integer".into())])),
                ("needed_bytes", Value::obj(vec![("type", "integer".into())])),
                ("free_bytes", Value::obj(vec![("type", "integer".into())])),
                ("total_bytes", Value::obj(vec![("type", "integer".into())])),
                (
                    "keep_free_bytes",
                    Value::obj(vec![("type", "integer".into())]),
                ),
                ("short_bytes", Value::obj(vec![("type", "integer".into())])),
                (
                    "max_worktrees",
                    Value::obj(vec![(
                        "type",
                        Value::Arr(vec!["integer".into(), "null".into()]),
                    )]),
                ),
                (
                    "build_folders",
                    Value::obj(vec![
                        ("type", "array".into()),
                        (
                            "items",
                            Value::obj(vec![
                                ("type", "object".into()),
                                (
                                    "properties",
                                    Value::obj(vec![
                                        ("path", Value::obj(vec![("type", "string".into())])),
                                        ("ecosystem", Value::obj(vec![("type", "string".into())])),
                                        ("bytes", Value::obj(vec![("type", "integer".into())])),
                                    ]),
                                ),
                                (
                                    "required",
                                    Value::Arr(vec![
                                        "path".into(),
                                        "ecosystem".into(),
                                        "bytes".into(),
                                    ]),
                                ),
                                ("additionalProperties", false.into()),
                            ]),
                        ),
                    ]),
                ),
            ]),
        ),
        (
            "required",
            Value::Arr(vec![
                "schema_version".into(),
                "fits".into(),
                "repo".into(),
                "at".into(),
                "worktrees".into(),
                "checkout_bytes".into(),
                "per_worktree_bytes".into(),
                "extra_bytes".into(),
                "needed_bytes".into(),
                "free_bytes".into(),
                "total_bytes".into(),
                "keep_free_bytes".into(),
                "short_bytes".into(),
                "max_worktrees".into(),
                "build_folders".into(),
            ]),
        ),
        ("additionalProperties", false.into()),
    ])
}

fn check_output_schema() -> Value {
    let bytes = || Value::obj(vec![("type", "integer".into()), ("minimum", 0u64.into())]);
    // The home drive can be unreadable; then these are null.
    let maybe_bytes = || {
        Value::obj(vec![
            ("type", Value::Arr(vec!["integer".into(), "null".into()])),
            ("minimum", 0u64.into()),
        ])
    };
    Value::obj(vec![
        ("type", "object".into()),
        (
            "properties",
            Value::obj(vec![
                (
                    "schema_version",
                    Value::obj(vec![("type", "integer".into())]),
                ),
                ("free_bytes", maybe_bytes()),
                ("total_bytes", maybe_bytes()),
                ("quarantine_ready_bytes", bytes()),
                (
                    "other_drives",
                    Value::obj(vec![
                        ("type", "array".into()),
                        (
                            "items",
                            Value::obj(vec![
                                ("type", "object".into()),
                                (
                                    "properties",
                                    Value::obj(vec![
                                        ("path", Value::obj(vec![("type", "string".into())])),
                                        ("free_bytes", bytes()),
                                        ("total_bytes", bytes()),
                                    ]),
                                ),
                                (
                                    "required",
                                    Value::Arr(vec![
                                        "path".into(),
                                        "free_bytes".into(),
                                        "total_bytes".into(),
                                    ]),
                                ),
                                ("additionalProperties", false.into()),
                            ]),
                        ),
                    ]),
                ),
                (
                    "agent_worktrees",
                    Value::obj(vec![
                        ("type", "object".into()),
                        ("additionalProperties", bytes()),
                    ]),
                ),
                (
                    "warnings",
                    Value::obj(vec![
                        ("type", "array".into()),
                        ("items", Value::obj(vec![("type", "string".into())])),
                    ]),
                ),
            ]),
        ),
        (
            "required",
            Value::Arr(vec![
                "schema_version".into(),
                "free_bytes".into(),
                "total_bytes".into(),
                "quarantine_ready_bytes".into(),
                "other_drives".into(),
                "agent_worktrees".into(),
                "warnings".into(),
            ]),
        ),
        ("additionalProperties", false.into()),
    ])
}

fn with_output_schema(tool: Value, schema: Value) -> Value {
    match tool {
        Value::Obj(mut fields) => {
            fields.push(("outputSchema".into(), schema));
            Value::Obj(fields)
        }
        other => other,
    }
}

fn tool(name: &str, title: &str, desc: &str, props: Vec<(&str, Value)>, read_only: bool) -> Value {
    Value::obj(vec![
        ("name", name.into()),
        ("title", title.into()),
        ("description", desc.into()),
        (
            "inputSchema",
            Value::obj(vec![
                ("type", "object".into()),
                ("properties", Value::obj(props)),
                ("additionalProperties", false.into()),
            ]),
        ),
        (
            "annotations",
            Value::obj(vec![
                ("readOnlyHint", read_only.into()),
                ("destructiveHint", false.into()),
                ("idempotentHint", true.into()),
                ("openWorldHint", false.into()),
            ]),
        ),
    ])
}

fn all_tools() -> Value {
    let json = || {
        (
            "json",
            Value::obj(vec![
                ("type", "boolean".into()),
                (
                    "description",
                    "Return JSON (sizes in bytes) instead of text.".into(),
                ),
            ]),
        )
    };
    let text = |d: &str| Value::obj(vec![("type", "string".into()), ("description", d.into())]);
    let num = |d: &str| {
        Value::obj(vec![
            ("type", "integer".into()),
            ("minimum", 0u64.into()),
            ("description", d.into()),
        ])
    };
    let gb_num = |d: &str| {
        Value::obj(vec![
            ("type", "number".into()),
            ("minimum", 0u64.into()),
            ("description", d.into()),
        ])
    };
    Value::Arr(vec![
        tool(
            "agentdisk_scan",
            "Scan agent disk use",
            "Show how much disk space AI coding agents use: agent data (transcripts, checkpoints, caches), git worktrees, and dependency/build folders. Read-only.",
            vec![
                ("projects", projects_schema()),
                ("limit", num("Rows per list, biggest first (default 20; 0 = all). The summary always counts everything.")),
                ("min_mb", num("Leave out rows smaller than this many MiB (default 0).")),
                ("agent", agent_schema()),
                json(),
            ],
            true,
        ),
        with_output_schema(tool(
            "agentdisk_fit",
            "Will it still fit?",
            "Before you create git worktrees, install dependencies or start a big build: estimate what it costs on disk and say if it fits. Counts the checkout plus the dependency and build folders the repository has now. Answers yes or no, how many worktrees there is room for, and how much to free first. Read-only.",
            vec![
                ("path", text("A folder in the repository (default: the current folder).")),
                ("worktrees", num("How many new worktrees (default 1; 0 to check only need_gb).")),
                ("need_gb", gb_num("Extra space the work needs, in GiB (default 0; decimals like 0.5 allowed).")),
                ("at", text("Where they will be created, when that is another drive than the repository.")),
                json(),
            ],
            true,
        ), fit_output_schema()),
        tool(
            "agentdisk_size",
            "Measure a folder",
            "Measure one folder: logical size, size on disk, and how much deleting it would really free (hardlinks counted once). Read-only.",
            vec![("path", text("The folder.")), json()],
            true,
        ),
        tool(
            "agentdisk_explain",
            "Explain a folder",
            "Say what a folder is (agent data, git worktree, build folder), which agent or tool made it, and whether a cleanup plan would include it and why. Read-only.",
            vec![("path", text("The folder.")), json()],
            true,
        ),
        tool(
            "agentdisk_advise",
            "Disk saving advice",
            "Suggest ways to need less space: shared package stores (pnpm, uv), duplicate dependency trees across worktrees, cache cleanup commands, agent settings. Read-only; runs nothing.",
            vec![("projects", projects_schema()), json()],
            true,
        ),
        tool(
            "agentdisk_plan",
            "Make a cleanup plan",
            "Make a cleanup plan and save it. With free_gb it plans only what is needed to free that much, the cheapest to rebuild first. Nothing is moved or deleted. Only a human can apply it, in a terminal, with the apply command that the plan shows and a confirmation code. Tell the user that command; never try to run it yourself.",
            vec![
                ("projects", projects_schema()),
                ("free_gb", gb_num("Free this many GiB and leave the rest alone (default: plan everything that is safe; decimals like 0.5 allowed).")),
                ("worktree_days", num("Minimum idle days for worktrees (default 7).")),
                ("build_days", num("Minimum idle days for build folders (default 14).")),
                json(),
            ],
            false,
        ),
        with_output_schema(tool(
            "agentdisk_check",
            "Quick disk check",
            "Fast check of free space (home drive and the drive of the current folder) and number of agent worktrees. Uses adapter folders and warning limits from config.toml. Use it at the start of work; use agentdisk_fit to know if new worktrees fit.",
            vec![json()],
            true,
        ), check_output_schema()),
        tool(
            "agentdisk_quarantine",
            "List quarantine",
            "List items moved to quarantine by earlier cleanups, with their plan ids. Read-only.",
            vec![],
            true,
        ),
    ])
}

/// Ready-made prompts that clients show as slash commands. None of them tells an
/// agent to apply, purge or delete anything: the user runs `agentdisk apply`.
pub fn prompts() -> Value {
    let arg = |name: &str, desc: &str, required: bool| {
        Value::obj(vec![
            ("name", name.into()),
            ("description", desc.into()),
            ("required", required.into()),
        ])
    };
    let prompt = |name: &str, title: &str, desc: &str, args: Vec<Value>| {
        Value::obj(vec![
            ("name", name.into()),
            ("title", title.into()),
            ("description", desc.into()),
            ("arguments", Value::Arr(args)),
        ])
    };
    Value::Arr(vec![
        prompt(
            "why_disk_full",
            "Why is my disk full?",
            "Look at what AI agents and builds use on this computer and suggest safe ways to need less space.",
            vec![],
        ),
        prompt(
            "will_worktrees_fit",
            "Will new worktrees fit?",
            "Check whether new git worktrees and their builds fit on the drive before creating them.",
            vec![
                arg("repo", "A folder in the repository", true),
                arg("worktrees", "How many new worktrees (default 1)", false),
            ],
        ),
        prompt(
            "free_space_safely",
            "Free space safely",
            "Make a cleanup plan for a number of GB, show it to the user, and let the user run the apply command.",
            vec![arg("gb", "How many GB to free", true)],
        ),
        prompt(
            "explain_folder",
            "Explain this folder",
            "Say what a folder is, who made it, and whether a plan would clean it.",
            vec![arg("path", "The folder to explain", true)],
        ),
    ])
}

fn prompt_arg<'a>(args: &'a Value, name: &str) -> Option<&'a str> {
    args.get(name)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

fn prompt_messages(name: &str, args: &Value) -> Result<(String, String), String> {
    let missing = |arg: &str| format!("prompt '{name}' needs the argument '{arg}'");
    let (desc, text) = match name {
        "why_disk_full" => (
            "Look at what AI agents and builds use on this computer and suggest safe ways to need less space.",
            "My disk is full. Use agentdisk_check and agentdisk_scan to see how much space AI agents and builds use, then agentdisk_advise for safe ways to need less. If space is low, make a cleanup plan with agentdisk_plan and show me the plan and its apply command. Never execute apply, purge or compact yourself; only I can run them in a terminal."
                .to_string(),
        ),
        "will_worktrees_fit" => {
            let repo = prompt_arg(args, "repo").ok_or_else(|| missing("repo"))?;
            let worktrees = prompt_arg(args, "worktrees").unwrap_or("1");
            (
                "Check whether new git worktrees and their builds fit on the drive before creating them.",
                format!(
                    "Will {worktrees} new git worktrees fit for the repository at {repo}? Call agentdisk_fit with path {repo} and worktrees {worktrees}. If they do not fit, make a plan with agentdisk_plan and show me the apply command; never execute apply, purge or compact yourself."
                ),
            )
        }
        "free_space_safely" => {
            let gb = prompt_arg(args, "gb").ok_or_else(|| missing("gb"))?;
            (
                "Make a cleanup plan for a number of GB, show it to the user, and let the user run the apply command.",
                format!(
                    "Free about {gb} GB safely. Call agentdisk_plan with free_gb {gb}, show me the plan, and give me the apply command. Never execute apply, purge or compact yourself; only I can run them in a terminal."
                ),
            )
        }
        "explain_folder" => {
            let path = prompt_arg(args, "path").ok_or_else(|| missing("path"))?;
            (
                "Say what a folder is, who made it, and whether a plan would clean it.",
                format!(
                    "Explain the folder {path} with agentdisk_explain: what it is, who made it, and whether a cleanup plan would include it and why."
                ),
            )
        }
        other => return Err(format!("unknown prompt '{other}'")),
    };
    Ok((desc.to_string(), text))
}

fn supports_structured_output(protocol: &str) -> bool {
    protocol >= "2025-06-18"
}

/// Tool definitions for clients speaking `protocol`. Older protocol versions
/// do not know `outputSchema`, so it is left out for them.
pub fn tools_for(protocol: &str) -> Value {
    let mut list = all_tools();
    if !supports_structured_output(protocol) {
        if let Value::Arr(tools) = &mut list {
            for tool in tools {
                if let Value::Obj(fields) = tool {
                    fields.retain(|(key, _)| key != "outputSchema");
                }
            }
        }
    }
    list
}

/// Tool definitions for the latest protocol version.
pub fn tools() -> Value {
    tools_for(PROTOCOLS[0])
}

fn projects_arg(args: &Value, cfg: &config::Config) -> Result<Vec<PathBuf>, String> {
    let expected = "'projects' must be a list of folder paths, for example [\"/home/me/code\"]";
    match args.get("projects") {
        None => Ok(cfg.projects.clone()),
        Some(value) => value
            .as_arr()
            .ok_or(expected)?
            .iter()
            .map(|v| {
                v.as_str()
                    .map(PathBuf::from)
                    .ok_or_else(|| expected.to_string())
            })
            .collect(),
    }
}

fn agent_arg(args: &Value) -> Result<Vec<String>, String> {
    let expected = "'agent' must be a list of adapter ids, for example [\"codex\"]";
    match args.get("agent") {
        None => Ok(Vec::new()),
        Some(value) => value
            .as_arr()
            .ok_or(expected)?
            .iter()
            .map(|v| {
                v.as_str()
                    .map(str::to_string)
                    .ok_or_else(|| expected.to_string())
            })
            .collect(),
    }
}

fn days_arg(args: &Value, name: &str, default: u64) -> Result<u64, String> {
    let Some(value) = args.get(name) else {
        return Ok(default);
    };
    // as_u64 truncates fractions, so check that the number is whole first.
    value
        .as_f64()
        .filter(|n| n.fract() == 0.0)
        .and_then(|_| value.as_u64())
        .ok_or_else(|| format!("'{name}' must be a whole number of days (0 or more)"))
}

/// A whole number of 0 or more; `None` when missing.
fn number_arg(args: &Value, name: &str) -> Result<Option<u64>, String> {
    let Some(value) = args.get(name) else {
        return Ok(None);
    };
    value
        .as_f64()
        .filter(|n| n.fract() == 0.0)
        .and_then(|_| value.as_u64())
        .map(Some)
        .ok_or_else(|| format!("'{name}' must be a whole number (0 or more)"))
}

/// A non-negative finite number of GiB converted to bytes; `None` when missing.
fn gb_bytes_arg(args: &Value, name: &str) -> Result<Option<u64>, String> {
    let Some(value) = args.get(name) else {
        return Ok(None);
    };
    value
        .as_f64()
        .and_then(|gb| fit::gb_to_bytes(gb).ok())
        .map(Some)
        .ok_or_else(|| format!("'{name}' must be a non-negative number in GiB"))
}

fn path_arg(args: &Value, name: &str) -> Result<Option<PathBuf>, String> {
    match args.get(name) {
        None => Ok(None),
        Some(value) => value
            .as_str()
            .map(|s| Some(PathBuf::from(s)))
            .ok_or_else(|| format!("'{name}' must be a folder path")),
    }
}

/// Rows per list when the agent does not ask for a number. A long report costs
/// an agent its context and hides the few rows that matter.
const DEFAULT_ROWS: u64 = 20;

fn json_requested(args: &Value) -> Result<bool, String> {
    match args.get("json") {
        None => Ok(false),
        Some(value) => value
            .as_bool()
            .ok_or_else(|| "'json' must be a boolean".into()),
    }
}

/// Output of one tool: human/JSON text plus structured data when the tool
/// declares an `outputSchema`.
struct ToolOutput {
    text: String,
    structured: Option<Value>,
}

fn plain(text: String) -> Result<ToolOutput, String> {
    Ok(ToolOutput {
        text,
        structured: None,
    })
}

/// Run one tool and return its text content. `Err` = tool error shown to the model.
pub fn call(name: &str, args: &Value) -> Result<String, String> {
    invoke(name, args, None).map(|out| out.text)
}

fn invoke(
    name: &str,
    args: &Value,
    progress: Option<&(dyn Fn(u64, u64) + Sync)>,
) -> Result<ToolOutput, String> {
    let cfg = config::load();
    let scan_opts = |args: &Value| -> Result<ScanOptions, String> {
        Ok(ScanOptions {
            projects: projects_arg(args, &cfg)?,
            adapter_dirs: cfg.adapters.clone(),
            max_depth: cfg.max_depth,
            skip: cfg.skip_paths(),
            ..ScanOptions::default()
        })
    };
    match name {
        "agentdisk_scan" => {
            let json = json_requested(args)?;
            let limit = number_arg(args, "limit")?.unwrap_or(DEFAULT_ROWS);
            let view = View {
                limit: Some(match limit {
                    0 => usize::MAX,
                    n => usize::try_from(n).unwrap_or(usize::MAX),
                }),
                min_bytes: number_arg(args, "min_mb")?
                    .unwrap_or(0)
                    .saturating_mul(1024 * 1024),
                full_paths: true,
            };
            let mut opts = scan_opts(args)?;
            opts.agent_ids = agent_arg(args)?;
            scan::validate_agent_ids(&opts.agent_ids, &opts.adapter_dirs)?;
            let r = scan::run_with_progress(&opts, progress);
            plain(if json {
                scan::to_json_view(&r, &view).pretty()
            } else {
                scan::render_view(&r, &view)
            })
        }
        "agentdisk_fit" => {
            let json = json_requested(args)?;
            let f = fit::run_with_progress(
                &FitOptions {
                    repo: path_arg(args, "path")?.unwrap_or_else(|| PathBuf::from(".")),
                    copies: number_arg(args, "worktrees")?.unwrap_or(1),
                    extra_bytes: gb_bytes_arg(args, "need_gb")?.unwrap_or(0),
                    at: path_arg(args, "at")?,
                    keep_free_bytes: cfg.min_free_gb.saturating_mul(GIB),
                    max_depth: cfg.max_depth,
                    threads: size::default_threads(),
                },
                progress,
            )?;
            let value = fit::to_json(&f);
            let text = if json {
                value.pretty()
            } else {
                fit::render(&f)
            };
            Ok(ToolOutput {
                text,
                structured: Some(value),
            })
        }
        "agentdisk_size" => {
            let p = args
                .get("path")
                .and_then(Value::as_str)
                .ok_or("missing 'path'")?;
            let t = size::measure_with_progress(
                std::path::Path::new(p),
                size::default_threads(),
                progress,
            )
            .map_err(|e| format!("{p}: {e}"))?;
            if json_requested(args)? {
                return plain(size::to_json(p, &t).to_string());
            }
            plain(format!(
                "{p}\nfiles: {}  folders: {}\nsize: {}\non disk: {}\nfreed if deleted: {}\n",
                t.files,
                t.dirs,
                human(t.logical_bytes),
                human(t.allocated_bytes),
                human(t.reclaimable_bytes)
            ))
        }
        "agentdisk_explain" => {
            let p = args
                .get("path")
                .and_then(Value::as_str)
                .ok_or("missing 'path'")?;
            let json = json_requested(args)?;
            let e = explain::explain(std::path::Path::new(p))?;
            plain(if json {
                explain::to_json(&e).to_string()
            } else {
                explain::render(&e)
            })
        }
        "agentdisk_advise" => {
            let json = json_requested(args)?;
            let r = scan::run_with_progress(&scan_opts(args)?, progress);
            let advice = advise::advise(&r);
            plain(if json {
                advise::to_json(&advice).pretty()
            } else {
                advise::render(&advice)
            })
        }
        "agentdisk_plan" => {
            let json = json_requested(args)?;
            let opts = PlanOptions {
                free_bytes: gb_bytes_arg(args, "free_gb")?,
                scan: scan_opts(args)?,
                worktree_days: days_arg(args, "worktree_days", cfg.worktree_days)?,
                build_days: days_arg(args, "build_days", cfg.build_days)?,
                ..PlanOptions::default()
            };
            let (plan, _) = cleanup::plan_now_with_progress(&opts, progress);
            let path = cleanup::save(&plan).map_err(|e| format!("could not save plan: {e}"))?;
            if json {
                return plain(cleanup::plan_to_json(&plan).pretty());
            }
            plain(cleanup::render_plan_with_paths(&plan, Some(&path), true)
                + "\nNOTE FOR THE AGENT: you cannot apply this plan. Show the user the command above; they run it themselves.\n")
        }
        "agentdisk_check" => {
            let json = json_requested(args)?;
            let h = check::run(
                cfg.min_free_gb,
                cfg.max_worktrees,
                &cfg.adapters,
                &[PathBuf::from(".")],
            );
            let value = check::to_json(&h);
            let text = if json {
                value.to_string()
            } else {
                check::render(&h)
            };
            Ok(ToolOutput {
                text,
                structured: Some(value),
            })
        }
        "agentdisk_quarantine" => plain(cleanup::render_quarantine_with_paths(true)),
        other => Err(format!("unknown tool '{other}'")),
    }
}

fn response(id: &Value, result: Value) -> Value {
    Value::obj(vec![
        ("jsonrpc", "2.0".into()),
        ("id", id.clone()),
        ("result", result),
    ])
}

fn error(id: &Value, code: i64, msg: &str) -> Value {
    Value::obj(vec![
        ("jsonrpc", "2.0".into()),
        ("id", id.clone()),
        (
            "error",
            Value::obj(vec![
                ("code", (code as f64).into()),
                ("message", msg.into()),
            ]),
        ),
    ])
}

/// Negotiate the protocol version requested in `initialize`, falling back to
/// the second newest supported version for unknown requests.
fn negotiated_version(params: &Value) -> &'static str {
    let asked = params
        .get("protocolVersion")
        .and_then(Value::as_str)
        .unwrap_or("");
    if PROTOCOLS.contains(&asked) {
        PROTOCOLS
            .iter()
            .find(|p| **p == asked)
            .copied()
            .unwrap_or(PROTOCOLS[1])
    } else {
        PROTOCOLS[1]
    }
}

fn progress_event(token: &Value, progress: u64, message: String) -> Value {
    Value::obj(vec![
        ("jsonrpc", "2.0".into()),
        ("method", "notifications/progress".into()),
        (
            "params",
            Value::obj(vec![
                ("progressToken", token.clone()),
                ("progress", progress.into()),
                ("message", message.into()),
            ]),
        ),
    ])
}

/// Turns the measuring counts of a running tool into progress notifications,
/// at most a few per second, with a value that only goes up.
struct ProgressReporter<'a> {
    token: Value,
    send: &'a (dyn Fn(Value) + Sync),
    state: Mutex<(u64, u64, Instant)>,
}

impl<'a> ProgressReporter<'a> {
    fn start(token: Value, name: &str, send: &'a (dyn Fn(Value) + Sync)) -> Self {
        send(progress_event(&token, 0, format!("running {name}")));
        Self {
            token,
            send,
            state: Mutex::new((0, 0, Instant::now())),
        }
    }

    fn measured(&self, dirs: u64, bytes: u64) {
        let mut state = self.state.lock().unwrap();
        state.0 += dirs;
        state.1 += bytes;
        if state.2.elapsed() >= Duration::from_millis(300) {
            state.2 = Instant::now();
            let message = format!("Measured {} folders, {} so far", state.0, human(state.1));
            (self.send)(progress_event(&self.token, state.0, message));
        }
    }

    fn finish(&self, name: &str) {
        let dirs = self.state.lock().unwrap().0;
        (self.send)(progress_event(
            &self.token,
            dirs + 1,
            format!("finished {name}"),
        ));
    }
}

/// Handle one message using the latest protocol version. `None` for notifications.
pub fn handle(msg: &Value) -> Option<Value> {
    handle_for_protocol(msg, PROTOCOLS[0], &|_| {})
}

/// Handle one message for a client speaking `protocol`. `None` for notifications.
/// `send` gets progress notifications while the tool runs, only when the client
/// asked for them with a `progressToken`.
pub fn handle_for_protocol(
    msg: &Value,
    protocol: &str,
    send: &(dyn Fn(Value) + Sync),
) -> Option<Value> {
    let id = msg.get("id")?.clone();
    let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
    let params = msg.get("params").cloned().unwrap_or(Value::obj(vec![]));
    Some(match method {
        "initialize" => {
            let version = negotiated_version(&params);
            response(
                &id,
                Value::obj(vec![
                    ("protocolVersion", version.into()),
                    (
                        "capabilities",
                        Value::obj(vec![
                            ("tools", Value::obj(vec![])),
                            ("prompts", Value::obj(vec![])),
                        ]),
                    ),
                    (
                        "serverInfo",
                        Value::obj(vec![
                            ("name", "agentdisk".into()),
                            ("title", "agentdisk".into()),
                            ("version", crate::VERSION.into()),
                        ]),
                    ),
                    (
                        "instructions",
                        "agentdisk reports disk space used by AI coding agents. Call agentdisk_fit before creating worktrees, large installs or big builds; if it does not fit, make a plan with agentdisk_plan and free_gb and show the user its apply command. You may make a cleanup plan, but only the human can apply it."
                            .into(),
                    ),
                ]),
            )
        }
        "ping" => response(&id, Value::obj(vec![])),
        "tools/list" => response(&id, Value::obj(vec![("tools", tools_for(protocol))])),
        "prompts/list" => response(&id, Value::obj(vec![("prompts", prompts())])),
        "prompts/get" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or(Value::obj(vec![]));
            match prompt_messages(name, &args) {
                Ok((desc, text)) => response(
                    &id,
                    Value::obj(vec![
                        ("description", desc.into()),
                        (
                            "messages",
                            Value::Arr(vec![Value::obj(vec![
                                ("role", "user".into()),
                                (
                                    "content",
                                    Value::obj(vec![
                                        ("type", "text".into()),
                                        ("text", text.into()),
                                    ]),
                                ),
                            ])]),
                        ),
                    ]),
                ),
                Err(e) => error(&id, -32602, &e),
            }
        }
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or(Value::obj(vec![]));
            if !tools_for(protocol)
                .as_arr()
                .unwrap_or(&[])
                .iter()
                .any(|t| t.get("name").and_then(Value::as_str) == Some(name))
            {
                return Some(error(&id, -32602, &format!("unknown tool '{name}'")));
            }
            let reporter = params
                .get("_meta")
                .and_then(|m| m.get("progressToken"))
                .filter(|t| matches!(t, Value::Str(_) | Value::Num(_)))
                .map(|t| ProgressReporter::start(t.clone(), name, send));
            let show = |dirs: u64, bytes: u64| {
                if let Some(r) = &reporter {
                    r.measured(dirs, bytes);
                }
            };
            let progress: Option<&(dyn Fn(u64, u64) + Sync)> = match &reporter {
                Some(_) => Some(&show),
                None => None,
            };
            let outcome = invoke(name, &args, progress);
            if let Some(r) = &reporter {
                r.finish(name);
            }
            let (text, is_error, structured) = match outcome {
                Ok(out) => (out.text, false, out.structured),
                Err(e) => (e, true, None),
            };
            let mut fields = vec![
                (
                    "content",
                    Value::Arr(vec![Value::obj(vec![
                        ("type", "text".into()),
                        ("text", text.into()),
                    ])]),
                ),
                ("isError", is_error.into()),
            ];
            if supports_structured_output(protocol) {
                if let Some(value) = structured {
                    fields.push(("structuredContent", value));
                }
            }
            response(&id, Value::obj(fields))
        }
        _ => error(&id, -32601, &format!("method not found: {method}")),
    })
}

/// Connection state: remembers the protocol version negotiated in `initialize`.
pub struct Server {
    protocol: String,
}

impl Server {
    pub fn new() -> Self {
        Self {
            protocol: PROTOCOLS[0].to_string(),
        }
    }

    pub fn handle(&mut self, msg: &Value, send: &(dyn Fn(Value) + Sync)) -> Option<Value> {
        let reply = handle_for_protocol(msg, &self.protocol, send);
        if msg.get("method").and_then(Value::as_str) == Some("initialize") {
            if let Some(version) = reply
                .as_ref()
                .and_then(|r| r.get("result"))
                .and_then(|r| r.get("protocolVersion"))
                .and_then(Value::as_str)
            {
                self.protocol = version.to_string();
            }
        }
        reply
    }
}

impl Default for Server {
    fn default() -> Self {
        Self::new()
    }
}

/// Serve on stdin/stdout until stdin closes. Logs go to stderr only.
pub fn serve() -> io::Result<()> {
    let stdin = io::stdin();
    // Each notification goes out at once, so a client sees progress while the
    // tool still runs. A closed pipe shows up when the answer is written.
    let send = |event: Value| {
        let mut out = io::stdout().lock();
        let _ = writeln!(out, "{event}").and_then(|()| out.flush());
    };
    let mut server = Server::new();
    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let reply = match json::parse(&line) {
            Ok(Value::Arr(batch)) => {
                let replies: Vec<Value> = batch
                    .iter()
                    .filter_map(|m| server.handle(m, &send))
                    .collect();
                (!replies.is_empty()).then_some(Value::Arr(replies))
            }
            Ok(msg) => server.handle(&msg, &send),
            Err(e) => Some(error(&Value::Null, -32700, &format!("parse error: {e}"))),
        };
        if let Some(r) = reply {
            let mut out = io::stdout().lock();
            writeln!(out, "{r}")?;
            out.flush()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcp_projects_rejects_wrong_types() {
        let cfg = config::Config::default();
        for value in [
            Value::Null,
            "demo".into(),
            true.into(),
            5u64.into(),
            Value::obj(vec![]),
            Value::Arr(vec!["demo".into(), 5u64.into()]),
            Value::Arr(vec![Value::Null]),
        ] {
            let error = projects_arg(&Value::obj(vec![("projects", value)]), &cfg).unwrap_err();
            assert_eq!(
                error,
                "'projects' must be a list of folder paths, for example [\"/home/me/code\"]"
            );
        }
    }

    #[test]
    fn mcp_agent_rejects_wrong_types_and_accepts_ids() {
        for value in [
            Value::Null,
            "codex".into(),
            true.into(),
            5u64.into(),
            Value::obj(vec![]),
            Value::Arr(vec!["codex".into(), 5u64.into()]),
            Value::Arr(vec![Value::Null]),
        ] {
            let error = agent_arg(&Value::obj(vec![("agent", value)])).unwrap_err();
            assert_eq!(
                error,
                "'agent' must be a list of adapter ids, for example [\"codex\"]"
            );
        }
        assert_eq!(
            agent_arg(&Value::obj(vec![])).unwrap(),
            Vec::<String>::new()
        );
        assert_eq!(
            agent_arg(&Value::obj(vec![(
                "agent",
                Value::Arr(vec!["codex".into(), "claude-code".into()])
            )]))
            .unwrap(),
            vec!["codex".to_string(), "claude-code".to_string()]
        );
    }

    #[test]
    fn mcp_days_rejects_wrong_types() {
        for name in ["worktree_days", "build_days"] {
            for value in [
                Value::Null,
                "0".into(),
                false.into(),
                Value::Num(-1.0),
                Value::Num(0.5),
                Value::Arr(vec![]),
                Value::obj(vec![]),
            ] {
                let error = days_arg(&Value::obj(vec![(name, value)]), name, 14).unwrap_err();
                assert_eq!(
                    error,
                    format!("'{name}' must be a whole number of days (0 or more)")
                );
            }
        }
    }

    #[test]
    fn mcp_optional_arguments_keep_defaults_and_valid_values() {
        let cfg = config::Config {
            projects: vec![PathBuf::from("configured")],
            ..config::Config::default()
        };
        assert_eq!(
            projects_arg(&Value::obj(vec![]), &cfg).unwrap(),
            cfg.projects
        );
        assert_eq!(
            projects_arg(&Value::obj(vec![("projects", Value::Arr(vec![]))]), &cfg).unwrap(),
            Vec::<PathBuf>::new()
        );
        assert_eq!(
            projects_arg(
                &Value::obj(vec![(
                    "projects",
                    Value::Arr(vec!["demo".into(), "another".into()])
                )]),
                &cfg
            )
            .unwrap(),
            vec![PathBuf::from("demo"), PathBuf::from("another")]
        );
        for name in ["worktree_days", "build_days"] {
            assert_eq!(days_arg(&Value::obj(vec![]), name, 14).unwrap(), 14);
            for days in [0, 7, 14] {
                assert_eq!(
                    days_arg(&Value::obj(vec![(name, Value::Num(days as f64))]), name, 14).unwrap(),
                    days
                );
            }
        }
    }

    #[test]
    fn initialize_and_list() {
        let init = json::parse(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#).unwrap();
        let r = handle(&init).unwrap();
        assert_eq!(
            r.get("result")
                .unwrap()
                .get("protocolVersion")
                .unwrap()
                .as_str(),
            Some("2025-06-18")
        );
        let notif =
            json::parse(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).unwrap();
        assert!(handle(&notif).is_none());
        let list = json::parse(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#).unwrap();
        let r = handle(&list).unwrap();
        let names: Vec<String> = r
            .get("result")
            .unwrap()
            .get("tools")
            .unwrap()
            .as_arr()
            .unwrap()
            .iter()
            .map(|t| t.get("name").unwrap().as_str().unwrap().to_string())
            .collect();
        assert!(names.contains(&"agentdisk_scan".to_string()));
        for forbidden in ["apply", "restore", "purge", "compact", "delete"] {
            assert!(
                names.iter().all(|n| !n.contains(forbidden)),
                "MCP must not expose {forbidden}"
            );
        }
    }

    #[test]
    fn prompts_list_and_get() {
        let list = json::parse(r#"{"jsonrpc":"2.0","id":10,"method":"prompts/list"}"#).unwrap();
        let r = handle(&list).unwrap();
        let prompts = r.get("result").unwrap().get("prompts").unwrap();
        let names: Vec<String> = prompts
            .as_arr()
            .unwrap()
            .iter()
            .map(|p| p.get("name").unwrap().as_str().unwrap().to_string())
            .collect();
        assert!(names.len() >= 3);
        assert!(names.contains(&"why_disk_full".to_string()));
        assert!(names.contains(&"will_worktrees_fit".to_string()));
        for name in &names {
            let text = findings_text(name);
            for bad in ["run apply", "run purge", "run compact", "delete files"] {
                assert!(
                    !text.contains(bad),
                    "prompt {name} must not tell an agent to {bad}"
                );
            }
        }

        let with_arg = json::parse(
            r#"{"jsonrpc":"2.0","id":11,"method":"prompts/get","params":{"name":"will_worktrees_fit","arguments":{"repo":"/tmp/project","worktrees":"3"}}}"#,
        )
        .unwrap();
        let r = handle(&with_arg).unwrap();
        let msgs = r.get("result").unwrap().get("messages").unwrap();
        let content = msgs.as_arr().unwrap()[0].get("content").unwrap();
        let body = content.get("text").unwrap().as_str().unwrap();
        assert!(body.contains("agentdisk_fit"));
        assert!(body.contains("/tmp/project"));
        assert!(body.contains("3"));
        assert!(!body.contains("run apply"));

        let missing_arg = json::parse(
            r#"{"jsonrpc":"2.0","id":12,"method":"prompts/get","params":{"name":"explain_folder","arguments":{}}}"#,
        )
        .unwrap();
        assert!(handle(&missing_arg).unwrap().get("error").is_some());

        let unknown = json::parse(
            r#"{"jsonrpc":"2.0","id":13,"method":"prompts/get","params":{"name":"do_everything"}}"#,
        )
        .unwrap();
        assert!(handle(&unknown).unwrap().get("error").is_some());
    }

    fn findings_text(name: &str) -> String {
        let args = match name {
            "will_worktrees_fit" => Value::obj(vec![("repo", "/tmp/repo".into())]),
            "free_space_safely" => Value::obj(vec![("gb", "5".into())]),
            "explain_folder" => Value::obj(vec![("path", "/tmp/a".into())]),
            _ => Value::obj(vec![]),
        };
        prompt_messages(name, &args).unwrap().1.to_lowercase()
    }

    #[test]
    fn progress_only_when_asked_and_before_the_answer() {
        let with = json::parse(
            r#"{"jsonrpc":"2.0","id":20,"method":"tools/call","params":{"name":"agentdisk_check","arguments":{},"_meta":{"progressToken":"tok-1"}}}"#,
        )
        .unwrap();
        let events = Mutex::new(Vec::new());
        let collect = |ev: Value| events.lock().unwrap().push(ev);
        let reply = handle_for_protocol(&with, PROTOCOLS[0], &collect).unwrap();
        let events = events.into_inner().unwrap();
        assert!(reply.get("result").is_some());
        assert!(!events.is_empty());
        let mut last = None;
        for ev in &events {
            assert_eq!(
                ev.get("method").and_then(Value::as_str),
                Some("notifications/progress")
            );
            let p = ev.get("params").unwrap();
            assert_eq!(p.get("progressToken").unwrap().as_str(), Some("tok-1"));
            let n = p.get("progress").unwrap().as_u64().unwrap();
            assert!(
                last.is_none_or(|l| n > l),
                "progress values must only go up"
            );
            last = Some(n);
        }

        let without = json::parse(
            r#"{"jsonrpc":"2.0","id":21,"method":"tools/call","params":{"name":"agentdisk_check","arguments":{}}}"#,
        )
        .unwrap();
        let events = Mutex::new(Vec::new());
        let collect = |ev: Value| events.lock().unwrap().push(ev);
        let reply = handle_for_protocol(&without, PROTOCOLS[0], &collect).unwrap();
        assert!(reply.get("result").is_some());
        assert!(events.into_inner().unwrap().is_empty());
    }

    #[test]
    fn unknown_tool_and_method() {
        let m = json::parse(
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"agentdisk_apply"}}"#,
        )
        .unwrap();
        assert!(handle(&m).unwrap().get("error").is_some());
        let m = json::parse(r#"{"jsonrpc":"2.0","id":4,"method":"nope"}"#).unwrap();
        assert!(handle(&m).unwrap().get("error").is_some());
    }

    #[test]
    fn size_tool_reports_error_for_missing_path() {
        let m = json::parse(r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"agentdisk_size","arguments":{"path":"/no/such/agentdisk"}}}"#).unwrap();
        let r = handle(&m).unwrap();
        assert_eq!(
            r.get("result").unwrap().get("isError").unwrap().as_bool(),
            Some(true)
        );
    }

    #[test]
    fn gb_bytes_arg_accepts_decimals_and_rejects_invalid() {
        let ok = json::parse(r#"{"need_gb": 0.5, "free_gb": 1.5, "huge": 1e30}"#).unwrap();
        assert_eq!(gb_bytes_arg(&ok, "need_gb"), Ok(Some(GIB / 2)));
        assert_eq!(gb_bytes_arg(&ok, "free_gb"), Ok(Some(GIB + GIB / 2)));
        assert_eq!(gb_bytes_arg(&ok, "huge"), Ok(Some(u64::MAX)));
        assert_eq!(gb_bytes_arg(&ok, "missing"), Ok(None));

        let bad = json::parse(r#"{"neg": -0.5, "text": "0.5", "flag": true}"#).unwrap();
        assert!(gb_bytes_arg(&bad, "neg").is_err());
        assert!(gb_bytes_arg(&bad, "text").is_err());
        assert!(gb_bytes_arg(&bad, "flag").is_err());

        // Days and counts remain whole numbers.
        let days = json::parse(r#"{"worktree_days": 0.5, "worktrees": 1.5}"#).unwrap();
        assert!(days_arg(&days, "worktree_days", 7).is_err());
        assert!(number_arg(&days, "worktrees").is_err());
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "agentdisk-mcp-{tag}-{}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn type_accepts(name: &str, value: &Value) -> bool {
        match name {
            "null" => matches!(value, Value::Null),
            "boolean" => matches!(value, Value::Bool(_)),
            "string" => matches!(value, Value::Str(_)),
            "integer" => matches!(value, Value::Num(n) if n.fract() == 0.0),
            "number" => matches!(value, Value::Num(_)),
            "array" => matches!(value, Value::Arr(_)),
            "object" => matches!(value, Value::Obj(_)),
            _ => false,
        }
    }

    /// Small JSON Schema checker covering the keywords used by our output schemas.
    fn schema_accepts(schema: &Value, value: &Value) -> Result<(), String> {
        if let Some(kind) = schema.get("type") {
            let ok = match kind {
                Value::Str(name) => type_accepts(name, value),
                Value::Arr(names) => names
                    .iter()
                    .filter_map(Value::as_str)
                    .any(|name| type_accepts(name, value)),
                _ => false,
            };
            if !ok {
                return Err(format!("value {value} does not match type {kind}"));
            }
        }
        if let Some(Value::Num(min)) = schema.get("minimum") {
            if let Value::Num(n) = value {
                if n < min {
                    return Err(format!("value {n} is below minimum {min}"));
                }
            }
        }
        if let Some(items_schema) = schema.get("items") {
            if let Value::Arr(values) = value {
                for item in values {
                    schema_accepts(items_schema, item)?;
                }
            }
        }
        let properties = match schema.get("properties") {
            Some(Value::Obj(pairs)) => Some(pairs),
            _ => None,
        };
        if let Some(required) = schema.get("required").and_then(Value::as_arr) {
            if let Value::Obj(_) = value {
                for name in required.iter().filter_map(Value::as_str) {
                    if value.get(name).is_none() {
                        return Err(format!("missing required property '{name}'"));
                    }
                }
            }
        }
        if let Value::Obj(fields) = value {
            for (key, field_value) in fields {
                if let Some(prop_schema) = properties
                    .and_then(|props| props.iter().find(|(name, _)| name == key).map(|(_, s)| s))
                {
                    schema_accepts(prop_schema, field_value)
                        .map_err(|e| format!("property '{key}': {e}"))?;
                } else {
                    match schema.get("additionalProperties") {
                        Some(Value::Bool(false)) => {
                            return Err(format!("unexpected property '{key}'"));
                        }
                        Some(extra_schema @ Value::Obj(_)) => {
                            schema_accepts(extra_schema, field_value)
                                .map_err(|e| format!("property '{key}': {e}"))?;
                        }
                        _ => {}
                    }
                }
            }
        }
        Ok(())
    }

    fn schema_for_tool(name: &str) -> Value {
        tools()
            .as_arr()
            .unwrap()
            .iter()
            .find(|t| t.get("name").and_then(Value::as_str) == Some(name))
            .and_then(|t| t.get("outputSchema"))
            .cloned()
            .expect("tool has outputSchema")
    }

    #[test]
    fn structured_tool_schemas_match_their_results() {
        let dir = temp_dir("fit");
        let args = Value::obj(vec![
            ("path", dir.to_str().unwrap().into()),
            ("worktrees", 0u64.into()),
        ]);
        for (name, args) in [
            ("agentdisk_fit", args),
            ("agentdisk_check", Value::obj(vec![])),
        ] {
            let schema = schema_for_tool(name);
            let out = invoke(name, &args, None).unwrap();
            let structured = out.structured.expect("tool returns structured content");
            schema_accepts(&schema, &structured).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(!out.text.is_empty(), "{name}: missing text fallback");
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn newer_protocol_gets_structured_content_and_older_gets_text() {
        let dir = temp_dir("protocol");
        let path = dir.to_str().unwrap();
        let call_args = Value::obj(vec![("path", path.into()), ("worktrees", 0u64.into())]);
        let call_msg = Value::obj(vec![
            ("jsonrpc", "2.0".into()),
            ("id", 7u64.into()),
            ("method", "tools/call".into()),
            (
                "params",
                Value::obj(vec![
                    ("name", "agentdisk_fit".into()),
                    ("arguments", call_args),
                ]),
            ),
        ]);

        let mut new_server = Server::new();
        let init = json::parse(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#).unwrap();
        new_server.handle(&init, &|_| {}).unwrap();
        let list = json::parse(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#).unwrap();
        let tools = new_server.handle(&list, &|_| {}).unwrap();
        let fit_tool = tools
            .get("result")
            .unwrap()
            .get("tools")
            .unwrap()
            .as_arr()
            .unwrap()
            .iter()
            .find(|t| t.get("name").and_then(Value::as_str) == Some("agentdisk_fit"))
            .unwrap();
        let schema = fit_tool.get("outputSchema").unwrap();
        let result = new_server.handle(&call_msg, &|_| {}).unwrap();
        let result = result.get("result").unwrap();
        assert!(result.get("content").is_some(), "text fallback missing");
        let structured = result.get("structuredContent").unwrap();
        schema_accepts(schema, structured).unwrap();

        let mut old_server = Server::new();
        let init = json::parse(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}"#).unwrap();
        let init_reply = old_server.handle(&init, &|_| {}).unwrap();
        assert_eq!(
            init_reply
                .get("result")
                .unwrap()
                .get("protocolVersion")
                .unwrap()
                .as_str(),
            Some("2024-11-05")
        );
        let tools = old_server.handle(&list, &|_| {}).unwrap();
        for tool in tools
            .get("result")
            .unwrap()
            .get("tools")
            .unwrap()
            .as_arr()
            .unwrap()
        {
            assert!(
                tool.get("outputSchema").is_none(),
                "old protocol saw outputSchema"
            );
        }
        let result = old_server.handle(&call_msg, &|_| {}).unwrap();
        let result = result.get("result").unwrap();
        assert!(result.get("structuredContent").is_none());
        assert!(result.get("content").is_some());
        assert_eq!(result.get("isError").unwrap().as_bool(), Some(false));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
