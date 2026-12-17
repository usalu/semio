//! 🌱️ Admits explicit fresh direct dry runs to the bounded native planner.

use semio_framework_repo_library_build_graph::{projection::current::HeadError, run_many_request::{ParseError, pinned_plan::Plan}};

fn flag(word: &str) -> &str {
    word.split_once('=').map_or(word, |(name, _)| name)
}

fn explicit_true(words: &[&str], names: &[&str]) -> bool {
    let mut flags = words.iter().filter(|word| names.contains(&flag(word)));
    flags.next().is_some_and(|word| word.split_once('=').is_none_or(|(_, value)| value == "true")) && flags.next().is_none()
}

/// 🚪️ Selects only an explicit CLI fresh policy with affirmative dry-run and direct-selection options.
pub(super) fn words<'a>(args: &'a [String], env: &dyn Fn(&str) -> Option<String>,
    normalize: impl FnOnce() -> Option<(Vec<&'a str>, Option<String>, String)>) -> Option<Vec<&'a str>> {
    if args.iter().any(|arg| arg == "--") || [
        "SEMIO_BUILD_REUSE_GRAPH", "SEMIO_BUILD_GRAPH_PATH", "SEMIO_BUILD_GRAPH_DIGEST",
        "SEMIO_BUILD_TASK_PLAN_REPLY", "SEMIO_BUILD_PLAN_REPLY",
    ].iter().any(|name| env(name).is_some()) { return None; }

    let mut policies = args.iter().enumerate().filter(|(_, word)| flag(word) == "--graph-policy");
    let (index, policy) = policies.next()?;
    if policies.next().is_some() || !(policy == "--graph-policy=fresh"
        || policy == "--graph-policy" && args.get(index + 1).is_some_and(|value| value == "fresh")) { return None; }

    let (words, policy, tool) = normalize()?;
    if policy.as_deref() != Some("fresh") || tool != "semio"
        || !matches!(words.as_slice(), ["run", _, ..]) || words.iter().any(|word| flag(word) == "--graph")
        || !explicit_true(&words, &["--dry-run"])
        || !explicit_true(&words, &["--exclude-dependencies", "--exclude-task-dependencies"]) { return None; }
    Some(words)
}

/// 🧭️ Preserves the existing fallback for unsupported facts while keeping cancellation in the native route.
pub(super) fn attempt(words: &[&str], mode: Option<&str>, cancelled: &dyn Fn() -> bool,
    plan: impl FnOnce(&Plan) -> Result<String, HeadError>) -> Result<Option<String>, i32> {
    if cancelled() { return Err(130); }
    let request = match Plan::parse(words, mode, cancelled) {
        Ok(Some(request)) if request.dry_run && request.single.is_some() && request.report.is_none()
            && request.git.is_none() && request.admission["kind"] == "tasks"
            && request.admission["excludeDependencies"] == true => request,
        Err(ParseError::Cancelled) => return Err(130),
        _ => return Ok(None),
    };
    let answer = plan(&request);
    if cancelled() { return Err(130); }
    match answer {
        Ok(document) => Ok(Some(document)),
        Err(HeadError::Cancelled) => Err(130),
        Err(_) => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::cell::Cell;

    #[test]
    fn fresh_direct_route_matches_cli_contract() {
        let data: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🚪️entrypoint/fresh-direct-plan.json")).unwrap();
        let selection = data["selection"].as_str().unwrap();
        for row in data["cases"].as_array().unwrap() {
            let name = row["name"].as_str().unwrap();
            let tool = row["tool"].as_str().unwrap();
            let policy = row["policy"].as_str();
            let mut task = vec!["run", selection];
            task.extend(row["flags"].as_array().unwrap().iter().map(|word| word.as_str().unwrap()));
            let mut args = task.iter().map(|word| (*word).to_owned()).collect::<Vec<_>>();
            if let Some(policy) = policy {
                if name == "admittedAliases" { args.extend(["--graph-policy".into(), policy.into()]); }
                else { args.push(format!("--graph-policy={policy}")); }
            }
            args.push(format!("--tool={tool}"));
            let env = |name: &str| row["env"][name].as_str().map(str::to_owned);
            let source = row["source"].as_str().unwrap();
            let attempted = Cell::new(false);
            let verdict = match words(&args, &env, || Some((task, Some(policy.unwrap_or("fresh").into()), tool.into()))) {
                None => "fallback",
                Some(words) => match attempt(&words, None, &|| source == "signal", |request| {
                    attempted.set(true);
                    assert_eq!(request.admission["tasks"][0]["configuration"], "release", "{name}");
                    match source {
                        "ok" => Ok("plan".into()),
                        "unsupported" => Err(HeadError::Unsupported),
                        "changed" => Err(HeadError::Changed),
                        "cancelled" => Err(HeadError::Cancelled),
                        _ => panic!("{name} unexpectedly reached the native planner"),
                    }
                }) {
                    Ok(Some(output)) if output == "plan" => "served",
                    Ok(None) => "fallback",
                    Err(130) => "cancelled",
                    other => panic!("{name}: {other:?}"),
                },
            };
            assert_eq!(verdict, row["verdict"].as_str().unwrap(), "{name}");
            let source_expected = verdict == "served" || matches!(source, "unsupported" | "changed" | "cancelled");
            assert_eq!(attempted.get(), source_expected, "{name}");
        }
    }
}
