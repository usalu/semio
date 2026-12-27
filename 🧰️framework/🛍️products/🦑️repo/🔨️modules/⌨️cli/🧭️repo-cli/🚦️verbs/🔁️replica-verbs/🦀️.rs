//! 🔁️ The native `repo replica undo|confirm|status|run`: closed options, the language protocol without a default, the bilingual catalogues of the replica and one handler per verb. The handlers know no terminal: they take a [`Context`] and answer an exit code, so the same fixture drives them and the TypeScript command.
//! @see ./🧬️schema/🔣️.json

use semio_framework_repo_cli_command_framework::{CliError, Invocation};
use serde_json::Value;
use std::{collections::{BTreeMap, BTreeSet}, path::{Path, PathBuf}, sync::LazyLock};

#[path = "✅️confirm/🦀️.rs"]
pub mod confirm;
#[path = "🔓️release-set/🦀️.rs"]
pub mod release_set;
#[path = "🔌️sync/🦀️.rs"]
pub mod sync;
#[path = "▶️run/🦀️.rs"]
pub mod run;
#[path = "🪪️identity/🦀️.rs"]
pub mod identity;
#[path = "🔬️self-check/🦀️.rs"]
pub mod self_check;
#[path = "📋️status/🦀️.rs"]
pub mod status;
#[path = "🕰️time/🦀️.rs"]
pub mod time;
#[path = "↩️undo/🦀️.rs"]
pub mod undo;
#[path = "🗑️restore/🦀️.rs"]
pub mod restore;
#[path = "🚧️quarantine/🦀️.rs"]
pub mod quarantine;
#[path = "🏷️intend/🦀️.rs"]
pub mod intend;

pub const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
pub const REPLICA_SCHEMA: &str = include_str!("../../../../🤝️shared-worktree/🔁️replica/🧬️schema/🔣️.json");
const CATALOGUES: [&str; 6] = [
    include_str!("../../../../🤝️shared-worktree/🔁️replica/📣️conflicts/📖️texts/🔣️.json"),
    include_str!("../../../../🤝️shared-worktree/🔁️replica/📖️texts/🔣️.json"),
    include_str!("../../../../🤝️shared-worktree/🔁️replica/🧯️delete-breaker/📖️texts/🔣️.json"),
    include_str!("../../../../🤝️shared-worktree/🔁️replica/↩️undo/📖️texts/🔣️.json"),
    include_str!("../../../../🤝️shared-worktree/🔁️replica/🚧️quarantine/📖️texts/🔣️.json"),
    include_str!("📖️texts/🔣️.json"),
];

static DEFINITIONS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(SCHEMA).expect("replica verbs schema")["definitions"].clone());
static MESSAGES: LazyLock<BTreeMap<String, Value>> = LazyLock::new(|| {
    let mut merged = BTreeMap::new();
    for text in CATALOGUES { for (key, value) in serde_json::from_str::<Value>(text).expect("replica catalogue")["messages"].as_object().expect("messages") { merged.insert(key.clone(), value.clone()); } }
    merged
});

/// 📐️ One declared constant of the schema (`Verbs`, `Exit`, `Run`, …).
pub fn declared(name: &str) -> &'static Value { &DEFINITIONS[name]["const"] }

/// 🌐️ The offered languages, in the order of the catalogues; no language is the default.
pub fn languages() -> Vec<&'static str> { declared("Languages").as_array().expect("languages").iter().filter_map(Value::as_str).collect() }

/// 💬️ One catalogue message in one language; a variable the message names must be given.
pub fn render(language: &str, key: &str, variables: &[(&str, String)]) -> Result<String, String> {
    let message = MESSAGES.get(key).and_then(|row| row[language].as_str()).ok_or_else(|| format!("Declared replica message required: {key}"))?;
    let mut out = String::new();
    let mut rest = message;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let tail = &rest[start + 1..];
        match tail.find('}').filter(|end| tail[..*end].bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())) {
            Some(end) => {
                let name = &tail[..end];
                let value = variables.iter().find(|(known, _)| *known == name).ok_or_else(|| format!("Replica message variable missing: {name}"))?;
                out.push_str(&value.1);
                rest = &tail[end + 1..];
            }
            None => { out.push('{'); rest = tail; }
        }
    }
    out.push_str(rest);
    Ok(out)
}

/// 🚫️ A message in every language, one per line: the text of a refusal.
pub fn both(key: &str, variables: &[(&str, String)]) -> String {
    languages().into_iter().map(|language| render(language, key, variables).unwrap_or_else(|error| error)).collect::<Vec<_>>().join("\n")
}

/// 🎬️ What a handler needs from its caller.
pub struct Context<'a> {
    pub root: PathBuf,
    pub environment: &'a dyn Fn(&str) -> Option<String>,
    pub cancelled: &'a dyn Fn() -> bool,
    pub write: &'a mut dyn FnMut(&str),
    pub notice: &'a mut dyn FnMut(&str),
}

/// 🗣️ The languages of the notices: the explicit request, else the one the environment chooses, else all of them.
pub fn notice_languages(requested: Option<&str>, environment: &dyn Fn(&str) -> Option<String>) -> Result<Vec<&'static str>, String> {
    let offered = languages();
    if let Some(language) = requested { return offered.iter().copied().find(|known| *known == language).map(|known| vec![known]).ok_or_else(|| both("error.language", &[("language", language.to_owned())])); }
    Ok(semio_framework_runtime_language::host_language(&offered, environment, Vec::new).and_then(|chosen| offered.iter().copied().find(|known| *known == chosen)).map_or(offered, |chosen| vec![chosen]))
}

/// 📣️ Says a message in every chosen language on the notice stream; a value that starts with `@` is a message key of the same language.
pub struct Voice { pub languages: Vec<&'static str> }

impl Voice {
    pub fn say(&self, context: &mut Context<'_>, key: &str, variables: &[(&str, String)]) -> Result<(), String> {
        for language in &self.languages {
            let resolved = variables.iter().map(|(name, value)| match value.strip_prefix('@') { Some(inner) => render(language, inner, &[]).map(|text| (*name, text)), None => Ok((*name, value.clone())) }).collect::<Result<Vec<_>, _>>()?;
            (context.notice)(&render(language, key, &resolved)?);
        }
        Ok(())
    }
}

/// 📝️ The closed arguments of one verb.
#[derive(Debug, Default)]
pub struct Arguments { pub values: BTreeMap<String, String>, pub flags: BTreeSet<String> }

/// 🧭️ Reads `--name value` and `--name=value`; an unknown, misplaced, repeated or valueless option is refused in both languages.
pub fn parse(operation: &str, args: &[String]) -> Result<Arguments, String> {
    let allowed = &declared("Verbs")[operation];
    let names = |key: &str| allowed[key].as_array().expect("option list").iter().filter_map(Value::as_str).collect::<Vec<_>>();
    let (valued, plain) = (names("valued"), names("plain"));
    let mut seen = BTreeSet::new();
    let mut parsed = Arguments::default();
    let mut index = 0;
    while index < args.len() {
        let argument = &args[index];
        let cut = argument.find('=');
        let name = cut.map_or(argument.as_str(), |at| &argument[..at]);
        if seen.contains(name) { return Err(both("error.repeated", &[("option", name.to_owned())])); }
        if valued.contains(&name) {
            let value = match cut { Some(at) => Some(argument[at + 1..].to_owned()), None => { index += 1; args.get(index).cloned() } };
            match value { Some(value) if !value.is_empty() && !value.starts_with("--") => { parsed.values.insert(name.to_owned(), value); } _ => return Err(both("error.value", &[("option", name.to_owned())])) }
        } else if plain.contains(&name) && cut.is_none() { parsed.flags.insert(name.to_owned()); }
        else { return Err(both("error.option", &[("operation", operation.to_owned()), ("option", argument.clone())])); }
        seen.insert(name.to_owned());
        index += 1;
    }
    Ok(parsed)
}

/// 📍️ A path as given, or below the root when relative.
pub fn locate(root: &Path, path: &str) -> PathBuf { let given = Path::new(path); if given.is_absolute() { given.to_owned() } else if path == "." { root.to_owned() } else { root.join(given) } }

/// 🪪️ The identity of this machine from `.cache/f/machine.json`, validated against the `Machine` definition; `None` when the file is missing.
pub fn machine_of(worktree: &Path) -> Result<Option<(String, String, String)>, String> {
    let text = match std::fs::read_to_string(worktree.join(".cache").join("f").join("machine.json")) { Ok(text) => text, Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None), Err(error) => return Err(error.to_string()) };
    let mut schema: Value = serde_json::from_str(REPLICA_SCHEMA).map_err(|error| error.to_string())?;
    schema["$ref"] = Value::from("#/definitions/Machine");
    semio_framework_schema_validator::OwnedJsonSchemaValidator::compile(&schema.to_string()).map_err(|error| format!("{error:?}"))?.validate_json(&text).map_err(|_| "Closed replica machine required".to_owned())?;
    let value: Value = serde_json::from_str(&text).map_err(|error| error.to_string())?;
    let field = |name: &str| value[name].as_str().unwrap_or_default().to_owned();
    Ok(Some((field("originId"), field("groupId"), field("storeRoot"))))
}

pub fn adapt(invocation: &mut Invocation<'_>, handler: fn(&mut Context<'_>, &[String]) -> Result<i32, String>) -> Result<(), CliError> {
    let mut args = invocation.args().to_vec();
    if args.iter().any(|word| word == "--help" || word == "-h") { return invocation.show_help(); }
    if let Some(language) = invocation.parsed.explicit_language() { args.extend(["--language".to_owned(), language.to_owned()]); }
    let root = invocation.root();
    let control = invocation.control();
    let never = || false;
    let cancelled: &dyn Fn() -> bool = match &control { Some(control) => &*control.cancelled, None => &never };
    let environment = |name: &str| std::env::var(name).ok();
    let (out, err) = (&mut *invocation.out, &mut *invocation.err);
    let (mut write, mut notice) = (|line: &str| { let _ = writeln!(out, "{line}"); }, |line: &str| { let _ = writeln!(err, "{line}"); });
    let mut context = Context { root, environment: &environment, cancelled, write: &mut write, notice: &mut notice };
    match handler(&mut context, &args)? { 0 => Ok(()), code => Err(CliError::Exit(code)) }
}

/// ↩️ `repo replica undo --origin <origin> --since <time> [--until <time>] [--dry-run] [--json]`.
pub fn undo(invocation: &mut Invocation<'_>) -> Result<(), CliError> { adapt(invocation, undo::run) }
/// 🗑️ `repo replica restore [--path <path> | --batch <id>] [--dry-run] [--json]`.
pub fn restore(invocation: &mut Invocation<'_>) -> Result<(), CliError> { adapt(invocation, restore::run) }

/// 🚧️ `repo replica quarantine --origin <id>[,<id>] --since <time> [--dry-run] [--json]`.
pub fn quarantine(invocation: &mut Invocation<'_>) -> Result<(), CliError> { adapt(invocation, quarantine::run) }
/// 🏷️ `repo replica intend --prefix <path> --max <count> [--minutes <m>]`.
pub fn intend(invocation: &mut Invocation<'_>) -> Result<(), CliError> { adapt(invocation, intend::run) }
/// ✅️ `repo replica confirm [--origin <origin>] [--discard]`.
pub fn confirm(invocation: &mut Invocation<'_>) -> Result<(), CliError> { adapt(invocation, confirm::run) }
/// 🔓️ `repo replica release-set --origin <origin> [--count <n>]`.
pub fn release_set(invocation: &mut Invocation<'_>) -> Result<(), CliError> { adapt(invocation, release_set::run) }
/// 🔌️ `repo replica sync off|on [--intent deliberate|temporary]`.
pub fn sync(invocation: &mut Invocation<'_>) -> Result<(), CliError> { adapt(invocation, sync::run) }
/// 📋️ `repo replica status [--json]`.
pub fn status(invocation: &mut Invocation<'_>) -> Result<(), CliError> { adapt(invocation, status::run) }
/// 🔬️ `repo replica self-check [--boot-seconds <s>]`.
pub fn self_check(invocation: &mut Invocation<'_>) -> Result<(), CliError> { adapt(invocation, self_check::run) }
/// ▶️ `repo replica run`.
pub fn run(invocation: &mut Invocation<'_>) -> Result<(), CliError> { adapt(invocation, run::run) }
