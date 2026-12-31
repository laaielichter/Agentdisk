//! Shell completion scripts generated from one command table.

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ValueKind {
    None,
    Arg,
    Dir,
    File,
}

pub struct OptionSpec {
    pub long: &'static str,
    pub short: Option<&'static str>,
    pub value: ValueKind,
    pub help: &'static str,
}

const fn flag(long: &'static str, short: Option<&'static str>, help: &'static str) -> OptionSpec {
    OptionSpec {
        long,
        short,
        value: ValueKind::None,
        help,
    }
}

const fn takes(
    long: &'static str,
    short: Option<&'static str>,
    value: ValueKind,
    help: &'static str,
) -> OptionSpec {
    OptionSpec {
        long,
        short,
        value,
        help,
    }
}

pub struct CommandSpec {
    pub name: &'static str,
    pub summary: &'static str,
    pub options: &'static [OptionSpec],
}

impl CommandSpec {
    /// Words that can follow the command, besides options.
    fn words(&self) -> &'static [&'static str] {
        match self.name {
            "completions" => &["bash", "zsh", "fish", "powershell"],
            "config" => &["set"],
            _ => &[],
        }
    }

    /// The command takes a folder, as in `agentdisk size <dir>`.
    fn takes_folder(&self) -> bool {
        matches!(self.name, "size" | "explain" | "fit" | "compact")
    }
}

/// Every command, also for the hint after a typo.
pub fn command_names() -> impl Iterator<Item = &'static str> {
    COMMANDS.iter().map(|c| c.name)
}

const HELP: OptionSpec = flag("--help", Some("-h"), "Print help");

static COMMANDS: &[CommandSpec] = &[
    CommandSpec {
        name: "scan",
        summary: "What every agent left on disk",
        options: &[
            takes(
                "--projects",
                Some("-p"),
                ValueKind::Dir,
                "Folder with repositories",
            ),
            takes("--adapters", None, ValueKind::Dir, "Extra adapter folder"),
            takes("--threads", None, ValueKind::Arg, "Worker threads"),
            takes("--depth", None, ValueKind::Arg, "Maximum scan depth"),
            takes(
                "--compare",
                None,
                ValueKind::File,
                "Compare with a saved scan",
            ),
            takes("--top", None, ValueKind::Arg, "Show only the biggest rows"),
            takes(
                "--min-mb",
                None,
                ValueKind::Arg,
                "Hide rows smaller than this",
            ),
            flag("--json", None, "Machine-readable output"),
            flag("--no-agents", None, "Skip agent folders"),
            flag("--full-paths", None, "Show full paths"),
            flag("--fresh", None, "Measure build folders again"),
            takes("--agent", None, ValueKind::Arg, "Only this agent"),
            flag("--markdown", None, "Markdown tables for sharing"),
            flag("--save", None, "Add the totals to the history"),
            HELP,
        ],
    },
    CommandSpec {
        name: "history",
        summary: "How disk use changed over saved scans",
        options: &[
            takes("--by", None, ValueKind::Arg, "Group by week or month"),
            flag("--json", None, "Machine-readable output"),
            HELP,
        ],
    },
    CommandSpec {
        name: "size",
        summary: "Measure one folder",
        options: &[
            takes("--threads", None, ValueKind::Arg, "Worker threads"),
            flag("--json", None, "Machine-readable output"),
            HELP,
        ],
    },
    CommandSpec {
        name: "explain",
        summary: "Explain what a folder is",
        options: &[flag("--json", None, "Machine-readable output"), HELP],
    },
    CommandSpec {
        name: "advise",
        summary: "Ways to need less space",
        options: &[
            takes(
                "--projects",
                Some("-p"),
                ValueKind::Dir,
                "Folder with repositories",
            ),
            takes("--adapters", None, ValueKind::Dir, "Extra adapter folder"),
            takes("--threads", None, ValueKind::Arg, "Worker threads"),
            takes("--depth", None, ValueKind::Arg, "Maximum scan depth"),
            flag("--json", None, "Machine-readable output"),
            flag("--no-agents", None, "Skip agent folders"),
            HELP,
        ],
    },
    CommandSpec {
        name: "fit",
        summary: "Will new worktrees or a build still fit?",
        options: &[
            takes("--worktrees", None, ValueKind::Arg, "Number of worktrees"),
            takes("--need", None, ValueKind::Arg, "Extra space needed in GB"),
            takes(
                "--at",
                None,
                ValueKind::Dir,
                "Where the files will be written",
            ),
            takes(
                "--min-free-gb",
                None,
                ValueKind::Arg,
                "Free space to keep in GB",
            ),
            takes("--depth", None, ValueKind::Arg, "Maximum scan depth"),
            takes("--threads", None, ValueKind::Arg, "Worker threads"),
            flag("--json", None, "Machine-readable output"),
            HELP,
        ],
    },
    CommandSpec {
        name: "check",
        summary: "Fast check of free space and worktrees",
        options: &[
            takes(
                "--min-free-gb",
                None,
                ValueKind::Arg,
                "Low space limit in GB",
            ),
            takes(
                "--max-worktrees",
                None,
                ValueKind::Arg,
                "Worktree count limit",
            ),
            takes(
                "--path",
                None,
                ValueKind::Dir,
                "Folder whose drive to check",
            ),
            flag("--json", None, "Machine-readable output"),
            flag("--quiet", None, "Print only warnings"),
            flag("--strict", None, "Exit 1 on a warning"),
            HELP,
        ],
    },
    CommandSpec {
        name: "adapters",
        summary: "List known agents and their data locations",
        options: &[
            takes("--adapters", None, ValueKind::Dir, "Extra adapter folder"),
            flag("--json", None, "Machine-readable output"),
            takes("--test", None, ValueKind::File, "Check one adapter file"),
            flag("--found", None, "Only agents found here"),
            HELP,
        ],
    },
    CommandSpec {
        name: "plan",
        summary: "Make a cleanup plan",
        options: &[
            takes(
                "--projects",
                Some("-p"),
                ValueKind::Dir,
                "Folder with repositories",
            ),
            takes("--adapters", None, ValueKind::Dir, "Extra adapter folder"),
            takes("--threads", None, ValueKind::Arg, "Worker threads"),
            takes("--depth", None, ValueKind::Arg, "Maximum scan depth"),
            takes(
                "--worktree-days",
                None,
                ValueKind::Arg,
                "Days before a worktree is stale",
            ),
            takes(
                "--build-days",
                None,
                ValueKind::Arg,
                "Days before a build folder is stale",
            ),
            takes(
                "--free",
                None,
                ValueKind::Arg,
                "Plan enough to free this many GB",
            ),
            takes("--at", None, ValueKind::Dir, "Drive to free space on"),
            flag("--json", None, "Machine-readable output"),
            flag("--no-agents", None, "Skip agent folders"),
            flag("--no-worktrees", None, "Skip worktrees"),
            flag("--no-build", None, "Skip build folders"),
            flag("--no-agent-caches", None, "Skip agent caches"),
            flag("--full-paths", None, "Show full paths"),
            HELP,
        ],
    },
    CommandSpec {
        name: "plans",
        summary: "List or prune saved cleanup plans",
        options: &[
            flag("--json", None, "Machine-readable output"),
            flag("--prune", None, "Remove saved plans nobody needs"),
            takes(
                "--older-than",
                None,
                ValueKind::Arg,
                "Days before a plan is old",
            ),
            flag("--dry-run", None, "List what would be removed"),
            HELP,
        ],
    },
    CommandSpec {
        name: "quarantine",
        summary: "Show quarantined cleanup items",
        options: &[HELP],
    },
    CommandSpec {
        name: "apply",
        summary: "Move items from a plan to quarantine",
        options: &[
            takes(
                "--only",
                None,
                ValueKind::Arg,
                "Apply only these item numbers",
            ),
            takes("--skip", None, ValueKind::Arg, "Skip these item numbers"),
            flag("--pick", None, "Choose items interactively in the terminal"),
            flag("--dry-run", None, "Check without moving files"),
            HELP,
        ],
    },
    CommandSpec {
        name: "restore",
        summary: "Put quarantined items back",
        options: &[
            flag("--dry-run", None, "Check without moving files"),
            flag("--json", None, "Machine-readable output"),
            HELP,
        ],
    },
    CommandSpec {
        name: "purge",
        summary: "Delete quarantined items for good",
        options: &[
            takes(
                "--older-than",
                None,
                ValueKind::Arg,
                "Days to keep quarantined items",
            ),
            takes("--plan", None, ValueKind::Arg, "Purge only this plan"),
            flag("--dry-run", None, "List what would be deleted"),
            HELP,
        ],
    },
    CommandSpec {
        name: "compact",
        summary: "Compress a mostly-read folder",
        options: &[
            takes("--algo", None, ValueKind::Arg, "Compression algorithm"),
            flag("--undo", None, "Decompress"),
            flag("--dry-run", None, "Print the command only"),
            HELP,
        ],
    },
    CommandSpec {
        name: "mcp",
        summary: "Run as an MCP server on stdio",
        options: &[HELP],
    },
    CommandSpec {
        name: "config",
        summary: "Show or create configuration",
        options: &[flag("--init", None, "Write an example config file"), HELP],
    },
    CommandSpec {
        name: "completions",
        summary: "Print a shell completion script",
        options: &[HELP],
    },
    CommandSpec {
        name: "help",
        summary: "Show help for a command",
        options: &[],
    },
    CommandSpec {
        name: "version",
        summary: "Print the version",
        options: &[],
    },
];

fn option_words(command: &CommandSpec) -> impl Iterator<Item = &'static str> {
    command.options.iter().flat_map(spellings)
}

/// The spellings of an option, `-p` and `--projects`.
fn spellings(opt: &OptionSpec) -> impl Iterator<Item = &'static str> {
    opt.short.into_iter().chain([opt.long])
}

/// Where nothing matches, `-o default` lets bash complete file names.
fn bash_script() -> String {
    let names: Vec<&str> = command_names().collect();
    let mut s = format!(
        r#"_agentdisk() {{
    local cur prev cmd i
    COMPREPLY=()
    cur="${{COMP_WORDS[COMP_CWORD]}}"
    prev="${{COMP_WORDS[COMP_CWORD-1]}}"
    cmd=""
    for ((i = 1; i < COMP_CWORD; i++)); do
        case "${{COMP_WORDS[i]}}" in
            -*) ;;
            *) cmd="${{COMP_WORDS[i]}}"; break ;;
        esac
    done
    if [[ -z "$cmd" ]]; then
        COMPREPLY=($(compgen -W "{} -h --help -V --version" -- "$cur"))
        return
    fi
    case "$cmd" in
"#,
        names.join(" ")
    );
    for command in COMMANDS {
        s.push_str(&format!("        {})\n", command.name));
        // After an option that takes a value, options make no sense.
        let valued: Vec<&str> = command
            .options
            .iter()
            .filter(|opt| opt.value != ValueKind::None)
            .flat_map(spellings)
            .collect();
        if !valued.is_empty() {
            s.push_str(&format!(
                "            case \"$prev\" in {}) return ;; esac\n",
                valued.join("|")
            ));
        }
        let words: Vec<&str> = command
            .words()
            .iter()
            .copied()
            .chain(option_words(command))
            .collect();
        s.push_str(&format!(
            "            COMPREPLY=($(compgen -W \"{}\" -- \"$cur\"))\n            ;;\n",
            words.join(" ")
        ));
    }
    s.push_str("    esac\n}\ncomplete -o default -F _agentdisk agentdisk\n");
    s
}

fn zsh_script() -> String {
    let mut s = String::from(
        "#compdef agentdisk\n\n_agentdisk() {\n    local -a commands\n    commands=(\n",
    );
    for command in COMMANDS {
        s.push_str(&format!("        '{}:{}'\n", command.name, command.summary));
    }
    s.push_str(
        r#"    )
    local context state state_descr line
    typeset -A opt_args
    _arguments -C '1:command:->cmds' '*::arg:->args'
    case $state in
        cmds)
            _describe 'command' commands
            ;;
        args)
            case $words[1] in
"#,
    );
    for command in COMMANDS {
        let mut specs: Vec<String> = Vec::new();
        for opt in command.options {
            let value = match opt.value {
                ValueKind::None => "",
                ValueKind::Arg => ":value: ",
                ValueKind::Dir => ":folder:_files -/",
                ValueKind::File => ":file:_files",
            };
            for name in spellings(opt) {
                specs.push(format!("'*{name}[{}]{value}'", opt.help));
            }
        }
        if !command.words().is_empty() {
            specs.push(format!("'1:what:({})'", command.words().join(" ")));
        }
        if command.takes_folder() {
            specs.push("'*:folder:_files -/'".into());
        }
        if !specs.is_empty() {
            s.push_str(&format!(
                "                {})\n                    _arguments \\\n                        {}\n                    ;;\n",
                command.name,
                specs.join(" \\\n                        ")
            ));
        }
    }
    s.push_str("            esac\n            ;;\n    esac\n}\n\ncompdef _agentdisk agentdisk\n");
    s
}

fn fish_script() -> String {
    let mut s = String::from("complete -c agentdisk -f\n");
    for command in COMMANDS {
        let name = command.name;
        s.push_str(&format!(
            "complete -c agentdisk -n __fish_use_subcommand -a '{name}' -d '{}'\n",
            command.summary
        ));
        let within = format!("complete -c agentdisk -n '__fish_seen_subcommand_from {name}'");
        if !command.words().is_empty() {
            s.push_str(&format!("{within} -a '{}'\n", command.words().join(" ")));
        }
        if command.takes_folder() {
            s.push_str(&format!("{within} -a '(__fish_complete_directories)'\n"));
        }
        for opt in command.options {
            let short = opt
                .short
                .map(|s| format!(" -s {}", s.trim_start_matches('-')))
                .unwrap_or_default();
            let value = match opt.value {
                ValueKind::None => "",
                ValueKind::Arg => " -r",
                ValueKind::Dir => " -r -a '(__fish_complete_directories)'",
                ValueKind::File => " -r -F",
            };
            s.push_str(&format!(
                "{within}{short} -l {} -d '{}'{value}\n",
                opt.long.trim_start_matches("--"),
                opt.help
            ));
        }
    }
    s
}

/// Without a match, PowerShell completes file names by itself.
fn powershell_script() -> String {
    let list = |words: Vec<&str>| {
        words
            .iter()
            .map(|w| format!("'{w}'"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let top = command_names()
        .chain(["-h", "--help", "-V", "--version"])
        .collect();
    let mut s = format!(
        r#"Register-ArgumentCompleter -Native -CommandName agentdisk -ScriptBlock {{
    param($wordToComplete, $commandAst, $cursorPosition)
    $command = $null
    foreach ($element in ($commandAst.CommandElements | Select-Object -Skip 1)) {{
        # The word under the cursor is not the command yet.
        if ($element.Extent.EndOffset -ge $cursorPosition) {{ break }}
        $text = $element.Extent.Text
        if (-not $text.StartsWith('-')) {{ $command = $text; break }}
    }}
    if (-not $command) {{
        $candidates = @({})
    }} else {{
        switch ($command) {{
"#,
        list(top)
    );
    for command in COMMANDS {
        let words = command
            .words()
            .iter()
            .copied()
            .chain(option_words(command))
            .collect();
        s.push_str(&format!(
            "            '{}' {{ $candidates = @({}) }}\n",
            command.name,
            list(words)
        ));
    }
    s.push_str(
        r#"            default { $candidates = @() }
        }
    }
    $candidates | Where-Object { $_ -like "$wordToComplete*" } | ForEach-Object {
        [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)
    }
}
"#,
    );
    s
}

/// Return the completion script for `shell`, or `None` for an unknown shell.
pub fn script(shell: &str) -> Option<String> {
    match shell {
        "bash" => Some(bash_script()),
        "zsh" => Some(zsh_script()),
        "fish" => Some(fish_script()),
        "powershell" => Some(powershell_script()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every arm of `run_command` in main.rs must have a completion entry.
    #[test]
    fn every_dispatched_command_has_completions() {
        // A checkout on Windows can have CRLF line ends.
        let source = include_str!("main.rs").replace("\r\n", "\n");
        let start = source.find("fn run_command(").expect("run_command exists");
        let body = &source[start..];
        let match_at = body.find("match cmd {").expect("match cmd exists");
        let end = body[match_at..]
            .find("\n    }\n}")
            .expect("end of run_command");
        let mut seen = 0;
        for line in body[match_at..match_at + end].lines() {
            let line = line.trim();
            let Some(rest) = line.strip_prefix('"') else {
                continue;
            };
            let Some((name, _)) = rest.split_once('"') else {
                continue;
            };
            if !line[name.len() + 2..].trim_start().starts_with("=>") {
                continue;
            }
            seen += 1;
            assert!(
                COMMANDS.iter().any(|c| c.name == name),
                "command '{name}' is dispatched but missing from the completions table"
            );
        }
        assert!(
            seen >= 15,
            "expected to find run_command arms, found {seen}"
        );
    }

    #[test]
    fn scripts_contain_every_command_and_option() {
        for shell in ["bash", "zsh", "fish", "powershell"] {
            let script = script(shell).unwrap();
            for command in COMMANDS {
                assert!(
                    script.contains(command.name),
                    "{shell}: missing command {}",
                    command.name
                );
                for opt in command.options {
                    let long = opt.long.trim_start_matches('-');
                    let long_ok = if shell == "fish" {
                        script.contains(&format!("-l {long}"))
                    } else {
                        script.contains(opt.long)
                    };
                    assert!(
                        long_ok,
                        "{shell}: missing option {} for {}",
                        opt.long, command.name
                    );
                    if let Some(short) = opt.short {
                        let short_ok = if shell == "fish" {
                            script.contains(&format!("-s {}", short.trim_start_matches('-')))
                        } else {
                            script.contains(short)
                        };
                        assert!(
                            short_ok,
                            "{shell}: missing option {short} for {}",
                            command.name
                        );
                    }
                }
            }
        }
    }
}
