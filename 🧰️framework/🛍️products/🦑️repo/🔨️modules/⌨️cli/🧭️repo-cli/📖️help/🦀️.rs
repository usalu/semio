//! 📖️ Native help for the build catalogue and repository command tree.

use serde_json::Value;
use std::io::{self, Write};
use std::sync::LazyLock;

const DOOR: &str = include_str!("../../../📚️library/🏗️build/🚪️door/🔣️.json");
const LAUNCHER: &str = include_str!("../../../🚀️launcher/🗂️registry/🔣️.json");

#[path = "📊️table/🦀️.rs"]
mod layout;
use layout::*;

include!(concat!(env!("OUT_DIR"), "/build-help.rs"));
static HELP_INDEX: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/build-help-index.json"))).expect("compiled help index"));
static LANGUAGES: LazyLock<Vec<Value>> = LazyLock::new(|| serde_json::from_str(HELP_LANGUAGES).expect("compiled help languages"));
static DOOR_POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(DOOR).expect("build door policy"));

/// 📖️ Serves ordinary workspace help from the registry compiled into this frontend.
pub(super) fn workspace_help(root: &std::path::Path, args: &[String], launcher: &Value, env: super::version::Environment<'_>) -> Option<i32> {
    use super::script_runtime::namespace::bounded_file;
    const ROUTER: &[u8] = include_bytes!("../../../../../../../📜️script.ts");
    const REGISTRY: &[u8] = include_bytes!("../../../📚️library/🎛️commands/🗂️registry/🔣️.json");
    const REGISTRY_PATH: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🗂️registry/🔣️.json";
    let command = args.first()?;
    if !args.iter().take_while(|word| word.as_str() != "--").any(|word| matches!(word.as_str(), "-h" | "--help")) { return None; }
    let workspace = &launcher["implementation"]["entries"]["workspace"];
    if workspace["script"] != "📜️script.ts" || !workspace["prefix"].as_array().is_some_and(Vec::is_empty) { return None; }
    let page = if command == "repo" {
        let nested = &args[1..];
        let (operands, language, globals) = build_options(nested, &env)?;
        if operands.is_empty() && globals { std::borrow::Cow::Owned(render_root(language)) }
        else { std::borrow::Cow::Owned(render_requested_help(nested, &env)?) }
    } else {
        let language = requested_language(args, env, super::version::system_languages)?;
        std::borrow::Cow::Borrowed(super::entrypoint::workspace_help_page(command, language)?)
    };
    let root = root.to_owned();
    let matched = semio_framework_store_gate::read_bounded(move || {
        let matches = |path: std::path::PathBuf, expected: &[u8]| bounded_file(&path, expected.len() as u64).as_deref() == Some(expected);
        matches(root.join("📜️script.ts"), ROUTER) && matches(root.join(REGISTRY_PATH), REGISTRY)
    });
    if matched != Some(true) { return None; }
    semio_framework_repo_profile::mark("cli.native.served", Some("workspace-help"));
    Some(print_help(&page))
}

fn render_operation(operation: &Value, subcommand: Option<&Value>, language: &str) -> String {
    let label = |key: &str| string(&HELP_INDEX["labels"][key][language]);
    let row = subcommand.unwrap_or(operation);
    let name = string(&operation["name"]);
    let synopsis = string(&row["synopsis"]);
    let command = subcommand.map_or_else(|| name.into(), |_| synopsis.split_whitespace().take(2).collect::<Vec<_>>().join(" "));
    let flags = rows(row.get("flags").unwrap_or(&operation["flags"]));
    let options = if flags.is_empty() { String::new() } else { format!(" [{}]", label("options").to_lowercase()) };
    let mut lines = vec![
        format!("repo {command} - {}", string(&row["summary"][language])),
        String::new(),
        format!("{}:", label("usage")),
        format!("  repo [--tool={}] {synopsis}{options}", string(&HELP_INDEX["alternatives"])),
    ];
    if let Some(subcommands) = operation.get("subcommands").filter(|_| subcommand.is_none()) {
        headings(&mut lines, label("subcommands"));
        summary_table(&mut lines, rows(subcommands), language);
    }
    if !flags.is_empty() {
        headings(&mut lines, label("options"));
        table(&mut lines, flags.iter().map(|key| {
            let candidates = rows(&HELP_INDEX["flags"]).iter().filter(|flag| &flag["name"] == key);
            let flag = candidates.clone().find(|flag| rows(&flag["operations"]).iter().any(|entry| entry == name))
                .or_else(|| candidates.into_iter().next()).expect("documented operation flag");
            (flag_spelling(flag), string(&flag["description"][language]).into())
        }).collect(), 46);
    }
    global_options(&mut lines, &HELP_INDEX, language);
    headings(&mut lines, label("examples"));
    let examples = rows(row.get("examples").unwrap_or(&operation["examples"]));
    let prefix = synopsis.split_whitespace().take_while(|word| {
        word.starts_with(|character: char| character.is_ascii_lowercase())
            && word.bytes().all(|byte| byte.is_ascii_lowercase() || byte == b'-')
    }).collect::<Vec<_>>().join(" ");
    let prefix = format!("repo {prefix}");
    let scoped = examples.iter().filter(|example| string(&example["command"]).starts_with(&prefix));
    if subcommand.is_some_and(|row| row.get("examples").is_none()) && scoped.clone().next().is_some() {
        example_lines(&mut lines, scoped, language);
    } else {
        example_lines(&mut lines, examples, language);
    }
    let notes = rows(&operation["notes"]);
    if !notes.is_empty() {
        headings(&mut lines, label("notes"));
        lines.extend(notes.iter().map(|note| format!("  - {}", string(&note[language]))));
    }
    lines.join("\n")
}


static LANGUAGE_PROTOCOL: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(semio_framework_runtime_language::PROTOCOL).expect("language protocol")
});

fn requested_language(args: &[String], env: super::version::Environment<'_>, system: impl FnOnce() -> Vec<String>) -> Option<&'static str> {
    super::version::language(&LANGUAGE_PROTOCOL, &LANGUAGES, args, env, system).ok()
}

pub(super) fn domain_language(explicit: Option<&str>) -> Result<&'static str, String> {
    let args: Vec<_> = explicit.map(|value| format!("--language={value}")).into_iter().collect();
    super::version::language(&LANGUAGE_PROTOCOL, &LANGUAGES, &args, &|name| std::env::var(name).ok(), super::version::system_languages)
}

pub(super) fn domain_help(parsed: &semio_framework_repo_cli_command_framework::Parsed<'_>) -> Result<String, String> {
    let path: Vec<_> = parsed.chain.iter().skip(1).map(|command| command.name()).collect();
    let language = domain_language(parsed.explicit_language())?;
    if path.is_empty() { return Ok(format!("{}\n",render_native_root(language))); }
    let labels = &HELP_INDEX["labels"];
    Ok(super::command_tree::command_help(&path, language, string(&labels["usage"][language]), string(&labels["commands"][language])))
}

/// 📖️ Renders the help page of a raw verb whose arguments were not parsed by the tree, e.g. `repo schema generate --help --language de`.
pub(super) fn raw_help(parsed: &semio_framework_repo_cli_command_framework::Parsed<'_>) -> Option<Result<String, String>> {
    const HELPED: [&str; 3] = ["lint", "format", "schema"];
    let selected = parsed.selected();
    if !selected.raw || !HELPED.contains(&selected.name()) { return None; }
    let words: Vec<&str> = parsed.positional.iter().map(String::as_str).take_while(|word| *word != "--").collect();
    if !words.iter().any(|word| matches!(*word, "-h" | "--help")) { return None; }
    Some(domain_language(parsed.explicit_language()).map(|language| {
        let child = words.iter().find(|word| !word.starts_with('-')).copied();
        let mut path = vec![selected.name()];
        if let Some(child) = child.filter(|child| super::command_tree::is_registered(&[selected.name(), child])) { path.push(child); }
        let labels = &HELP_INDEX["labels"];
        super::command_tree::command_help(&path, language, string(&labels["usage"][language]), string(&labels["commands"][language]))
    }))
}

pub(super) fn refuse_build_syntax(args: &[String], registry: &Value, env: &dyn Fn(&str) -> Option<String>) -> Option<i32> {
    let (message, code) = build_syntax_refusal(args, registry, env)?;
    eprintln!("{message}");
    Some(code)
}

fn build_syntax_refusal(args: &[String], registry: &Value, env: &dyn Fn(&str) -> Option<String>) -> Option<(String, i32)> {
    let index = super::version::build_operation_index(args)?;
    let command = args.get(index)?.as_str();
    let next = args.get(index + 1).map(String::as_str).filter(|word| !word.starts_with('-'));
    let (id, value_key, value, choices) = if let Some(word) = next {
        let choices = super::entrypoint::closed_subcommands(command)?;
        if choices.contains(&word) { return None; }
        ("unknownSubcommand", "subcommand", word, choices)
    } else {
        ("missingArgument", "usage", super::entrypoint::required_argument(command)?, &[][..])
    };
    if args.iter().take_while(|word| word.as_str() != "--").any(|word| {
        matches!(word.as_str(), "--help" | "-h" | "--service") || word.starts_with("--service=")
    }) { return None; }
    let (positional, language, _) = build_options(args, env)?;
    if next.is_none() && positional.as_slice() != [command] { return None; }
    static DEFAULT_BUILD: LazyLock<Value> = LazyLock::new(|| {
        serde_json::from_str::<Value>(LAUNCHER).expect("launcher registry")["implementation"]["entries"]["build"].take()
    });
    if registry["implementation"]["entries"]["build"] != *DEFAULT_BUILD { return None; }
    let message = DOOR_POLICY["texts"][id][language].as_str()?;
    let code = i32::try_from(DOOR_POLICY["refusedExitCode"].as_i64()?).ok()?;
    Some((super::language::expand(message, &[("command", command), ("known", &choices.join(", ")), (value_key, value)]), code))
}

/// 📋️ Lists public command names in the order used by the localized refusal.
pub(super) fn known_command_words(language: &str) -> &'static str {
    root_appendix(language).1
}

pub(super) fn unknown_domain_command(parsed: &semio_framework_repo_cli_command_framework::Parsed<'_>, word: &str, language: &str) -> String {
    let selected=parsed.selected();
    if parsed.chain.len()>1 {
        let known=selected.children.iter().map(|child|child.name()).collect::<Vec<_>>().join(", ");
        let parent=parsed.chain.iter().skip(1).map(|child|child.name()).collect::<Vec<_>>().join(" ");
        return super::language::expand(string(&DOOR_POLICY["texts"]["unknownSubcommand"][language]),
            &[("subcommand",word),("command",&parent),("known",&known)]);
    }
    let known=known_command_words(language);
    super::language::expand(string(&DOOR_POLICY["texts"]["unknownCommand"][language]), &[("command",word),("known",known)])
}

fn render_native_root(language: &str) -> String {
    let mut page = render_root(language);
    page.push_str("\n\n");
    page.push_str(root_appendix(language).0);
    page
}

fn build_options<'a>(args: &'a [String], env: &dyn Fn(&str) -> Option<String>) -> Option<(Vec<&'a str>, &'static str, bool)> {
    let mut head = args.iter().map(String::as_str).take_while(|arg| *arg != "--").peekable();
    let mut positional = Vec::new();
    let mut tool = env("SEMIO_BUILD_TOOL");
    let mut workers = env("SEMIO_BUILD_WORKERS");
    let mut root_options = true;
    while let Some(argument) = head.next() {
        if !argument.starts_with('-') {
            positional.push(argument);
            continue;
        }
        let (name, value) = argument.split_once('=').map_or((argument, None), |(name, value)| (name, Some(value)));
        let flag = help_flag(name);
        root_options &= flag.is_some_and(|(_, _, global)| global);
        let Some((canonical, true, _)) = flag else { continue };
        let value = value.or_else(|| head.next_if(|next| !next.starts_with('-')));
        match canonical {
            "--tool" => tool = Some(value?.into()),
            "--workers" => workers = Some(value?.into()),
            _ => {}
        }
    }
    if tool.as_deref().is_some_and(|value| !HELP_BACKENDS.split('|').any(|allowed| value == allowed))
        || workers.as_deref().is_some_and(|value| !matches!(value, "" | "on" | "off")) {
        return None;
    }
    let language = requested_language(args, env, super::version::system_languages)?;
    Some((positional, language, root_options))
}

fn render_requested_help(args: &[String], env: impl Fn(&str) -> Option<String>) -> Option<String> {
    let head = args.iter().map(String::as_str).take_while(|arg| *arg != "--");
    let implicit_root = match args {
        [] => true,
        [flag] => flag.strip_prefix("--language=").is_some_and(|value| !value.is_empty()),
        [flag, language] => flag == "--language" && !language.is_empty() && !language.starts_with('-'),
        _ => false,
    };
    if !implicit_root && !head.clone().any(|arg| matches!(arg, "--help" | "-h")) {
        return None;
    }
    let (positional, language, root_options) = build_options(args, &env)?;
    let Some(name) = positional.first().copied() else {
        return root_options.then(|| render_native_root(language));
    };
    if super::entrypoint::plan_native_entrypoint(args).kind != "build" { return None; }
    if name == "run" && positional.get(1).is_some_and(|target| {
        rows(&DOOR_POLICY["fullTargetPrefixes"]).iter().any(|prefix| target.starts_with(string(prefix)))
    }) {
        return None;
    }
    let operation: Value = serde_json::from_str(operation_help(name)?).expect("compiled operation help");
    let subcommand = positional.get(1).and_then(|name| rows(&operation["subcommands"]).iter().find(|row| row["name"] == *name));
    Some(render_operation(&operation, subcommand, language))
}

/// 🚪️ Prints catalogue help in process when the build request and its locale can be resolved locally.
pub fn show_fast_help(args: &[String]) -> Option<i32> {
    let help = render_requested_help(args, |name| std::env::var(name).ok())?;
    Some(print_help(&help))
}

fn print_help(help: &str) -> i32 {
    match writeln!(io::stdout().lock(), "{help}") {
        Ok(()) => 0,
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => 0,
        Err(error) => { eprintln!("{error}"); 1 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unresolved_command_paths_report_their_own_localized_error() {
        let cases:Value=serde_json::from_str(include_str!("../🌳️command-tree/🧪️tests/unknown-commands.json")).unwrap();
        for row in rows(&cases) {
            for language in ["en","de"] {
                for help in [None,Some("--help"),Some("-h")] {
                    let args=std::iter::once(format!("--language={language}"))
                        .chain(rows(&row["args"]).iter().map(|value|string(value).to_owned()))
                        .chain(help.map(str::to_owned)).collect::<Vec<_>>();
                    let mut out=Vec::new();
                    let mut err=Vec::new();
                    assert_eq!(super::super::run_and_projection::run_with(&args,&mut out,&mut err,false),1);
                    assert!(out.is_empty());
                    assert!(std::str::from_utf8(&err).unwrap().contains(string(&row["errors"][language])));
                }
            }
        }
    }

    #[test]
    fn flag_dispatch_matches_authored_catalogue() {
        let flags = rows(&HELP_INDEX["flags"]);
        for flag in flags {
            for spelling in std::iter::once(string(&flag["name"])).chain(rows(&flag["aliases"]).iter().map(string)) {
                let chosen = flags.iter()
                    .filter(|item| item["name"] == spelling || rows(&item["aliases"]).iter().any(|alias| alias == spelling))
                    .max_by_key(|item| item["value"] == "required").unwrap();
                assert_eq!(help_flag(spelling), Some((string(&chosen["name"]), chosen["value"] == "required", chosen.get("operations").is_none())));
            }
        }
        assert_eq!(help_flag("--missing-flag"), None);
    }

    #[test]
    fn published_root_commands_match_the_executable_tree_in_order() {
        let commands = super::super::root_command().children.into_iter().map(|command| (command.use_line, command.short)).collect::<Vec<_>>();
        assert_eq!(super::super::command_tree::summaries("en"), commands);
        for language in ["en", "de"] {
            let appendix = root_appendix(language).0;
            for ((usage, summary), line) in super::super::command_tree::summaries(language).iter().zip(appendix.lines().skip(1)) {
                assert_eq!(line.trim_start().strip_prefix(usage).unwrap().trim_start(), summary);
            }
            assert_eq!(appendix.lines().count(), commands.len() + 3);
        }
    }

    #[test]
    fn help_obeys_the_shared_language_contract_including_system_preferences() {
        let cases: Value = serde_json::from_str(include_str!("../../../../../../🔨️modules/⚙️runtime/🗣️language/🧪️tests/🔣️.json")).unwrap();
        for row in rows(&cases["resolve"]) {
            let args = rows(&row["args"]).iter().map(|arg| string(arg).to_owned()).collect::<Vec<_>>();
            let env = |name: &str| row["environment"][name].as_str().map(str::to_owned);
            let system = || rows(&row["os"]).iter().map(|tag| string(tag).to_owned()).collect();
            assert_eq!(requested_language(&args, &env, system), row["expected"]["language"].as_str(), "{}", row["name"]);
        }
    }

    #[test]
    fn native_build_syntax_matches_shared_public_vectors() {
        let cases: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🚪️entrypoint/required-arguments.json")).unwrap();
        let registry: Value = serde_json::from_str(LAUNCHER).unwrap();
        for row in rows(&cases) {
            let args = rows(&row["args"]).iter().map(|arg| string(arg).to_owned()).collect::<Vec<_>>();
            let env = |name: &str| (name == "SEMIO_LANGUAGE").then(|| string(&row["language"]).to_owned());
            assert_eq!(build_syntax_refusal(&args, &registry, &env), Some((string(&row["expected"]).into(), 2)), "{args:?}");
        }
        let args = vec!["run".into()];
        let mut custom = registry;
        custom["implementation"]["entries"]["build"]["script"] = "custom.ts".into();
        assert_eq!(build_syntax_refusal(&args, &custom, &|name| (name == "SEMIO_LANGUAGE").then(|| "en".into())), None);
    }

    #[test]
    fn native_help_matches_every_catalogue_snapshot() {
        let snapshots: Value = serde_json::from_str(include_str!("../../../📚️library/🏗️build/⚙️operations/🧪️tests/🧫️fixtures/📖️help/🔣️.json")).unwrap();
        for language in ["en", "de"] {
            for (page, lines) in snapshots["snapshots"][language].as_object().unwrap() {
                let expected = rows(lines).iter().map(string).collect::<Vec<_>>().join("\n");
                if page == "root" {
                    assert_eq!(render_root(language), expected, "{language} {page}");
                } else {
                    let args = page.split_whitespace().map(str::to_owned)
                        .chain(["--help".into(), format!("--language={language}")]).collect::<Vec<_>>();
                    assert_eq!(render_requested_help(&args, |_| None), Some(expected), "{language} {page}");
                }
            }
        }
    }

    #[test]
    fn native_help_reads_catalogue_options_and_preserves_other_routes() {
        let env = |name: &str| (name == "LANG").then(|| "de_CH.UTF-8".into());
        let render = |args: &[&str]| render_requested_help(&args.iter().map(|arg| (*arg).into()).collect::<Vec<_>>(), env);
        assert!(render(&[]).unwrap().starts_with("repo - "));
        let cases: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🚪️entrypoint/implicit-help.json")).unwrap();
        for row in rows(&cases) {
            let args = rows(&row["args"]).iter().map(string).collect::<Vec<_>>();
            let explicit = rows(&row["explicit"]).iter().map(string).collect::<Vec<_>>();
            assert_eq!(render(&args), Some(render(&explicit).unwrap()));
        }
        assert!(render(&["--language=en", "-h"]).unwrap().contains("\nUsage:\n"));
        assert_eq!(render(&["--tool", "bazel", "cache", "--workers", "on", "clear", "--help"]), render(&["cache", "clear", "-h"]));
        assert_eq!(render(&["run-many", "-t", "test", "-p", "a", "--help"]), render(&["run-many", "-h"]));
        assert_eq!(render(&["tools", "exec", "--help", "--", "--language=en"]), render(&["tools", "exec", "-h"]));
        for args in [
            &["file", "--help"][..], &["mcp", "--help"], &["script.ts", "--help"],
            &["tools", "exec", "--", "child", "--help"], &["--", "--help"],
            &["--language=fr", "--help"], &["--tool=unknown", "cache", "--help"],
            &["run", "@semio-tech/repo-dashboard-rs:run", "--help"],
        ] {
            assert_eq!(render(args), None, "{args:?}");
        }
    }
}
