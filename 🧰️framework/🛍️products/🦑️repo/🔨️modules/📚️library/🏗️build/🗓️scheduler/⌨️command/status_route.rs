//! 🚦️ Routes the scheduler's read-only operation before starting the build runtime.

use super::build_options::BuildValueOption;

pub(super) fn arguments(
    argv: &[String],
    env: impl Fn(&str) -> Option<String>,
    backend_known: impl FnOnce(&str) -> bool,
) -> Option<bool> {
    let mut args = argv.iter().map(String::as_str);
    let mut words = Vec::new();
    let mut json = false;
    let (mut tool, mut workers, mut graph) = (None, None, None);
    while let Some(word) = args.next() {
        let (key, value) = word.split_once('=').map_or((word, None), |(key, value)| (key, Some(value)));
        if let Some(flag) = BuildValueOption::named(key) {
            let value = value.or_else(|| args.next().filter(|next| !next.starts_with('-')))?;
            match flag {
                BuildValueOption::Language if matches!(value, "en" | "de") => {}
                BuildValueOption::Language => return None,
                BuildValueOption::Tool => tool = Some(value),
                BuildValueOption::Workers => workers = Some(value),
                BuildValueOption::GraphPolicy => graph = Some(value),
            }
        } else if word == "--json" && words.ends_with(&["scheduler", "status"]) {
            json = true;
        } else if word.starts_with('-') {
            return None;
        } else {
            words.push(word);
        }
    }
    if !matches!(words.as_slice(), ["scheduler", "status"] | ["build", "scheduler", "status"]) {
        return None;
    }
    let invalid = |flag: Option<&str>, variable, accepts: fn(&str) -> bool| {
        if let Some(value) = flag { !accepts(value) }
        else { env(variable).as_deref().is_some_and(|value| !accepts(value)) }
    };
    let tool = tool.map(str::to_owned).or_else(|| env("SEMIO_BUILD_TOOL"));
    if tool.as_deref().is_some_and(|id| !backend_known(id))
        || invalid(workers, "SEMIO_BUILD_WORKERS", |value| matches!(value, "" | "on" | "off"))
        || invalid(graph, "SEMIO_BUILD_GRAPH_POLICY", |value| matches!(value, "fresh" | "current"))
    {
        return None;
    }
    Some(json)
}
