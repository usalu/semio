//! 🧷 Adds `--locked` to every lockfile-reading Cargo subcommand so a build, check, test, doc, run or metadata fails on a stale lock instead of rewriting it; only the explicit lock operation may write a `Cargo.lock`.
//! @see 🧬️schema/🔣️.json

use serde_json::Value;
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("locked arguments schema"));

fn policy() -> &'static Value { &SCHEMA["definitions"]["Policy"]["const"] }

fn listed(name: &str, word: &str) -> bool { policy()[name].as_array().is_some_and(|rows| rows.iter().any(|row| row.as_str() == Some(word))) }

fn head(args: &[String]) -> usize { let delimiter = policy()["delimiter"].as_str().unwrap_or("--"); args.iter().position(|word| word == delimiter).unwrap_or(args.len()) }

/// 🎬 Reads the Cargo subcommand after a `+toolchain` selector, global flags and their values.
pub fn subcommand(args: &[String]) -> Option<&str> {
    let mut words = args[..head(args)].iter();
    while let Some(word) = words.next() {
        if word.starts_with('-') { if listed("valueFlags", word) { words.next(); } continue; }
        if !word.starts_with('+') { return Some(word.as_str()); }
    }
    None
}

/// 🔒 Whether a Cargo invocation is the explicit lock operation.
pub fn lock_operation(args: &[String]) -> bool { subcommand(args).is_some_and(|name| listed("lockOperations", name)) }

/// 🧷 The arguments with `--locked` before the delimiter when the subcommand reads the lock and neither `--locked` nor `--frozen` is present.
pub fn locked(args: &[String]) -> Vec<String> {
    let end = head(args);
    if !subcommand(args).is_some_and(|name| listed("reading", name)) || args[..end].iter().any(|word| listed("satisfiedBy", word)) { return args.to_vec(); }
    let mut result = args[..end].to_vec();
    result.push(policy()["flag"].as_str().unwrap_or("--locked").to_owned());
    result.extend_from_slice(&args[end..]);
    result
}

/// 🚫 The refusal texts of a lock the build must not rewrite (`outOfDate` or `registryChanged`), in both languages and naming the explicit lock command.
pub fn texts(key: &str, workspace: &str, manifest: &str) -> (String, String) {
    let command = policy()["lockCommand"].as_str().unwrap_or_default().replace("{manifest}", manifest);
    let say = |language: &str| SCHEMA["definitions"]["Messages"]["const"][key][language].as_str().unwrap_or_default().replace("{workspace}", workspace).replace("{command}", &command);
    (say("en"), say("de"))
}

/// 🚫 The `outOfDate` refusal of [`texts`].
pub fn out_of_date(workspace: &str, manifest: &str) -> (String, String) { texts("outOfDate", workspace, manifest) }

fn registry_entries(text: &str) -> Vec<Vec<String>> {
    let prefixes: Vec<&str> = policy()["pathOnly"]["sourcePrefixes"].as_array().map(|rows| rows.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
    let keys: Vec<&str> = policy()["pathOnly"]["key"].as_array().map(|rows| rows.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
    let mut rows: Vec<Vec<String>> = text.split("[[package]]").skip(1).filter_map(|block| {
        let field = |name: &str| block.lines().find_map(|line| line.strip_prefix(name).and_then(|rest| rest.strip_prefix(" = \"")).and_then(|rest| rest.split('"').next())).unwrap_or("").to_owned();
        let source = field("source");
        prefixes.iter().any(|prefix| source.starts_with(prefix)).then(|| keys.iter().map(|key| field(key)).collect())
    }).collect();
    rows.sort();
    rows
}

/// 🔄 The arguments of the minimal offline refresh before the manifest path.
pub fn refresh_arguments() -> Vec<String> { policy()["pathOnly"]["refreshArguments"].as_array().map(|rows| rows.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default() }

/// 🧭 Whether a refreshed lock only keeps or prunes registry and git entries: every entry after the refresh was already pinned before it, so a pinned yanked version survives and nothing is added or changed.
pub fn path_only(before: &str, after: &str) -> bool { let pinned = registry_entries(before); registry_entries(after).iter().all(|row| pinned.contains(row)) }

#[cfg(test)]
mod tests {
    use super::*;

    fn words(value: &Value) -> Vec<String> { value.as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect() }

    #[test]
    fn every_vector_of_the_policy_is_answered_as_the_typescript_module_and_the_python_oracle_do() {
        let rows: Vec<Value> = serde_json::from_str(include_str!("🧪️tests/vectors.json")).unwrap();
        assert!(rows.len() > 30);
        for row in rows {
            let args = words(&row["args"]);
            assert_eq!(locked(&args), words(&row["locked"]), "{}", row["name"]);
            assert_eq!(lock_operation(&args), row["operation"].as_bool().unwrap(), "{}", row["name"]);
            assert_eq!(locked(&words(&row["locked"])), words(&row["locked"]), "{}", row["name"]);
        }
    }

    #[test]
    fn the_path_only_rule_answers_every_vector_as_the_typescript_module_and_the_python_oracle_do() {
        let rows: Vec<Value> = serde_json::from_str(include_str!("🧪️tests/path-only.json")).unwrap();
        for row in rows { assert_eq!(path_only(row["before"].as_str().unwrap(), row["after"].as_str().unwrap()), row["pathOnly"].as_bool().unwrap(), "{}", row["name"]); }
    }

    #[test]
    fn the_refusal_names_the_lock_command_in_both_languages() {
        let (en, de) = out_of_date("/w", "/w/Cargo.toml");
        for text in [&en, &de] { assert!(text.contains("/w") && text.contains("-- update --workspace --manifest-path /w/Cargo.toml"), "{text}"); }
        assert!(en != de && de.contains("veraltet"));
    }
}
