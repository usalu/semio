//! 🚦️ Native front-door admission for a public watch callback.

use crate::repo_cli::build_request;
use serde_json::Value;

const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
const LIVE_SCHEMA: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️selection/👁️watch/🧬️schema/🔣️.json";

fn callback<'a>(args: &[&'a str], minimum: u64) -> Option<&'a str> {
    let boundary = args.iter().position(|word| *word == "--")?;
    args.get(boundary + 1).copied().filter(|word| word.chars().take(minimum as usize).count() as u64 >= minimum)
}

pub(super) fn try_run(args: &[String]) -> Option<i32> {
    let (tail, root) = build_request::read(args, "watch", LIVE_SCHEMA, SCHEMA)?;
    let policy: Value = serde_json::from_str(SCHEMA).ok()?;
    let definitions = policy.get("definitions")?;
    let minimum = definitions.get("Program")?.get("minLength")?.as_u64()?;
    if callback(&tail, minimum).is_some() {
        return None;
    }
    let usage = definitions.get("Usage")?.get("const")?;
    build_request::refuse(&root, args, |language| usage[language].as_str().expect("watch usage language").to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_delimiter_selects_only_nonempty_callback_from_neutral_corpus() {
        let cases: Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        let policy: Value = serde_json::from_str(SCHEMA).unwrap();
        let limit = policy["definitions"]["Program"]["minLength"].as_u64().unwrap();
        for row in cases["watchGrammar"].as_array().unwrap() {
            let args = row["args"].as_array().unwrap().iter().map(|word| word.as_str().unwrap()).collect::<Vec<_>>();
            assert_eq!(callback(&args, limit).is_some(), row["valid"].as_bool().unwrap(), "{}", row["name"]);
        }
    }
}
