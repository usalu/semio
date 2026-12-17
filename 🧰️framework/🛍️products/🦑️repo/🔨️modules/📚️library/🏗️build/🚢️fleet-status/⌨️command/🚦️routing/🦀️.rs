//! 🚦️ Selects native fleet observations without capturing commands that can mutate fleet state.

use serde_json::Value;

pub(super) enum FleetRead<'a> { Readiness(Option<&'a str>), MeshReach }

pub(super) fn fleet_read<'a>(argv: &'a [String], env: impl Fn(&str) -> Option<String>, backends: &[Value]) -> Option<(FleetRead<'a>, bool)> {
    let mut args = argv.iter().map(String::as_str);
    let mut words = Vec::new();
    let mut json = false;
    let mut backend = env("SEMIO_BUILD_TOOL");
    let mut workers = env("SEMIO_BUILD_WORKERS");
    let mut graph = env("SEMIO_BUILD_GRAPH_POLICY");
    while let Some(word) = args.next() {
        let (key, value) = word.split_once('=').map_or((word, None), |(key, value)| (key, Some(value)));
        match key {
            "--tool" => backend = Some(value.or_else(|| args.next())?.to_owned()),
            "--workers" => workers = Some(value.or_else(|| args.next())?.to_owned()),
            "--graph-policy" => graph = Some(value.or_else(|| args.next())?.to_owned()),
            "--language" => { value.or_else(|| args.next()).filter(|value| !value.is_empty() && !value.starts_with('-'))?; }
            "--json" if value.is_none() && !json => json = true,
            _ if !word.starts_with('-') => words.push(word),
            _ => return None,
        }
    }
    let words = words.strip_prefix(&["build"]).unwrap_or(&words);
    let request = match words {
        ["fleet", "mesh", "reach"] => FleetRead::MeshReach,
        ["fleet", "why-not-ready"] => FleetRead::Readiness(None),
        ["fleet", "why-not-ready", worker] => FleetRead::Readiness(Some(*worker)),
        _ => return None,
    };
    if backend.is_some_and(|id| !backends.iter().any(|entry| entry["id"] == id))
        || workers.is_some_and(|value| !matches!(value.as_str(), "" | "on" | "off"))
        || graph.is_some_and(|value| !matches!(value.as_str(), "fresh" | "current")) {
        return None;
    }
    Some((request, json))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mesh_reach_routes_only_the_exact_read() {
        let env = |_: &str| None;
        let argv = |words: &[&str]| words.iter().map(|word| word.to_string()).collect::<Vec<_>>();
        assert!(matches!(fleet_read(&argv(&["--language", "en", "build", "fleet", "mesh", "reach", "--json"]), env, &[]), Some((FleetRead::MeshReach, true))));
        for words in [
            &["fleet", "mesh", "probe"][..],
            &["fleet", "mesh", "call", "g1-m17", "ping"],
            &["fleet", "mesh", "reach", "--", "--json"],
            &["fleet", "mesh", "reach", "--json", "--json"],
            &["fleet", "mesh", "reach", "g1-m17"],
        ] {
            assert!(fleet_read(&argv(words), env, &[]).is_none());
        }
        assert!(matches!(fleet_read(&argv(&["fleet", "why-not-ready", "g1-m17"]), env, &[]), Some((FleetRead::Readiness(Some("g1-m17")), false))));
    }
}
