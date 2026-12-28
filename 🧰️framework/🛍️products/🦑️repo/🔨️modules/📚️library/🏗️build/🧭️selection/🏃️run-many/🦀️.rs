//! 🧮️ Loads one Original run-many selection before task planning.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::LazyLock;

/// 📜️ Shared argument policy and normalized selection contract.
pub const SCHEMA: &str = include_str!("🧬️schema/🔣️.json");

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Policy {
    values: Vec<String>,
    compiler_placement: String,
    booleans: Vec<String>,
    optional: Vec<String>,
    output_style: Vec<String>,
    pattern_order: Vec<String>,
    invalid_pattern_characters: String,
}

static POLICY: LazyLock<Policy> = LazyLock::new(|| {
    let rows: serde_json::Value = serde_json::from_str(SCHEMA).expect("run-many schema");
    serde_json::from_value(rows["definitions"]["TaskArguments"]["const"].clone()).expect("run-many task arguments")
});

#[derive(Debug, Eq, PartialEq)]
pub enum ParseError {
    Refusal(String),
    Cancelled,
}

/// 🎯️ The exact selector occurrences and literal arguments given to the existing task planner.
#[derive(Serialize, Debug, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Request<'a> {
    pub projects: Vec<&'a str>,
    pub exclude: Vec<&'a str>,
    pub targets: Vec<&'a str>,
    pub args: Vec<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub configuration: Option<&'a str>,
    pub exclude_dependencies: bool,
    #[serde(skip)]
    dry_run: bool,
}

#[derive(Serialize, Debug, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SingleTask<'a> {
    pub task: &'a str,
    pub args: Vec<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub configuration: Option<&'a str>,
    pub exclude_dependencies: bool,
}

#[derive(Serialize, Debug, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Exec<'a> {
    pub projects: Vec<&'a str>,
    pub exclude: Vec<&'a str>,
    pub args: Vec<&'a str>,
    pub dry_run: bool,
}

struct OptionWord<'a> {
    name: &'a str,
    value: Option<&'a str>,
    long: bool,
}

fn refuse(prefix: &str, word: &str) -> ParseError {
    ParseError::Refusal(format!("{prefix}: {word}"))
}

struct TaskOptions<'a> {
    rows: Vec<OptionWord<'a>>,
    tail: Vec<&'a str>,
}

impl<'a> TaskOptions<'a> {
    fn list(&self, names: &[&str]) -> Vec<&'a str> {
        self.rows.iter().filter(|row| names.contains(&row.name)).filter_map(|row| row.value)
            .flat_map(|value| value.split(',')).filter(|part| !part.is_empty()).collect()
    }

    fn last(&self, names: &[&str]) -> Option<&'a str> {
        self.rows.iter().rev().find(|row| names.contains(&row.name)).and_then(|row| row.value)
    }

    fn enabled(&self, names: &[&str]) -> bool {
        self.rows.iter().rev().find(|row| row.long && names.contains(&row.name))
            .is_some_and(|row| row.value != Some("false"))
    }

    fn request(self) -> Request<'a> {
        Request { projects: self.list(&["projects","p"]), exclude: self.list(&["exclude"]),
            targets: self.list(&["targets","target","t"]), configuration: self.last(&["configuration","c"]),
            exclude_dependencies: self.enabled(&["exclude-dependencies","exclude-task-dependencies"]),
            dry_run: self.rows.iter().any(|row| row.long && row.name == "graph") || self.enabled(&["dry-run"]),
            args: self.tail }
    }
}

fn task_options<'a>(arguments: &[&'a str], cancelled: &dyn Fn() -> bool) -> Result<TaskOptions<'a>, ParseError> {
    let boundary = arguments.iter().position(|word| *word == "--");
    let (head, tail) = boundary.map_or((arguments, &[][..]), |at| (&arguments[..at], &arguments[at + 1..]));
    let mut head = head.iter().copied().peekable();
    let mut options: Vec<OptionWord<'_>> = Vec::new();
    while let Some(word) = head.next() {
        if cancelled() { return Err(ParseError::Cancelled); }
        let Some(flag) = word.strip_prefix('-') else { return Err(refuse("Unexpected build argument before --", word)); };
        let long = flag.starts_with('-');
        let flag = flag.strip_prefix('-').unwrap_or(flag);
        let (name, value) = flag.split_once('=').map_or((flag, None), |(name, value)| (name, Some(value)));
        let candidate = head.peek().copied().filter(|next| !next.is_empty() && !next.starts_with('-'));
        if name == "compiler-placement" && (word != POLICY.compiler_placement || options.iter().any(|row| row.name == name)) { return Err(refuse("Unsupported build option", word)); }
        let contains = |rules: &[String]| rules.iter().any(|option| option == name);
        let value = if contains(&POLICY.values) {
            if value.is_none() && candidate.is_none() { return Err(refuse("Build option requires a value", word)); }
            value.or_else(|| head.next())
        } else if contains(&POLICY.booleans) {
            if value.is_some_and(|text| !matches!(text, "true" | "false")) { return Err(refuse("Build option requires a boolean", word)); }
            if name == "bail" && value.is_none() && matches!(candidate, Some("true" | "false")) { head.next(); }
            value
        } else if contains(&POLICY.optional) {
            value.or_else(|| candidate.and_then(|_| head.next()))
        } else {
            return Err(refuse("Unsupported build option", word));
        };
        options.push(OptionWord { name, value, long });
    }

    let options = TaskOptions { rows: options, tail: tail.to_vec() };
    for name in &POLICY.pattern_order {
        for pattern in options.list(&[name]) {
            if cancelled() { return Err(ParseError::Cancelled); }
            if pattern.chars().any(|part| POLICY.invalid_pattern_characters.contains(part)) {
                return Err(refuse("Unsupported build selector pattern", pattern));
            }
        }
    }
    if let Some(output) = options.last(&["output"]).or_else(|| options.last(&["output-style"])) {
        if !output.is_empty() && !POLICY.output_style.iter().any(|allowed| allowed == output) {
            return Err(refuse("Unsupported build output style", output));
        }
    }
    if cancelled() { return Err(ParseError::Cancelled); }
    Ok(options)
}

/// 🚦️ Validates the portable options and preserves the first literal argument boundary.
pub fn parse<'a>(arguments: &[&'a str], cancelled: &dyn Fn() -> bool) -> Result<Request<'a>, ParseError> {
    let options = task_options(arguments, cancelled)?;
    if options.rows.iter().any(|row| row.name == "compiler-placement") { return Err(refuse("Unsupported build option", &POLICY.compiler_placement)); }
    Ok(options.request())
}

#[path = "pinned_plan.rs"]
pub mod pinned_plan;

fn affected_options<'a>(arguments: &[&'a str], cancelled: &dyn Fn() -> bool) -> Result<TaskOptions<'a>, ParseError> {
    let options = task_options(arguments, cancelled)?;
    if options.rows.iter().any(|row| row.name == "compiler-placement") { return Err(refuse("Unsupported build option", &POLICY.compiler_placement)); }
    if options.last(&["projects", "p"]).is_some() {
        return Err(ParseError::Refusal("Affected cannot be narrowed with --projects; select the projects with run-many or drop --projects".into()));
    }
    Ok(options)
}

/// 🎯️ Checks the public affected argument grammar before opening a graph or observing Git.
pub fn validate_affected(arguments: &[&str], cancelled: &dyn Fn() -> bool) -> Result<(), ParseError> {
    affected_options(arguments, cancelled).map(|_| ())
}

/// 🔍️ Selects the revisions and untracked-file observation for the issuing process.
pub(crate) fn git_query(arguments: &[&str], cancelled: &dyn Fn() -> bool) -> Result<Value, ParseError> {
    let options = affected_options(arguments, cancelled)?;
    let mut revisions = Vec::new();
    let mut list_untracked = false;
    if !options.enabled(&["all"]) && options.list(&["files"]).is_empty() {
        let uncommitted = options.enabled(&["uncommitted"]);
        let untracked = options.enabled(&["untracked"]);
        let end = options.last(&["head"]).filter(|value| !value.is_empty());
        if !untracked || uncommitted {
            revisions.push(if uncommitted { "HEAD" } else { options.last(&["base"]).unwrap_or("HEAD") });
            if !uncommitted { revisions.extend(end); }
        }
        list_untracked = untracked || !uncommitted && end.is_none();
    }
    Ok(json!({"revisions":revisions,"untracked":list_untracked}))
}

/// 🧰️ Extracts the project selectors and literal program arguments for the Original's exec request.
pub fn parse_exec<'a>(arguments: &[&'a str], cancelled: &dyn Fn() -> bool) -> Result<Exec<'a>, ParseError> {
    let request = parse(arguments, cancelled)?;
    if !request.dry_run && request.args.first().is_none_or(|program| program.is_empty()) {
        return Err(ParseError::Refusal("Expected repo exec --projects=<projects> -- <command>".to_owned()));
    }
    Ok(Exec { projects: request.projects, exclude: request.exclude, args: request.args, dry_run: request.dry_run })
}

/// 🎯️ Extracts the single task operand and applies the shared task option grammar.
pub fn parse_run<'a>(arguments: &[&'a str], cancelled: &dyn Fn() -> bool) -> Result<SingleTask<'a>, ParseError> {
    if cancelled() { return Err(ParseError::Cancelled); }
    let (task, options) = arguments.split_first().filter(|(task, _)| **task != "--")
        .ok_or_else(|| ParseError::Refusal("Expected repo run project:target[:configuration]".to_owned()))?;
    let request = task_options(options, cancelled)?.request();
    Ok(SingleTask { task, args: request.args, configuration: request.configuration, exclude_dependencies: request.exclude_dependencies })
}

/// 📨️ Binds a native planner request to one authority for the selection and literal arguments.
pub(crate) fn normalize(source: &mut Value, cancelled: &dyn Fn() -> bool) -> Result<Option<Vec<String>>, ParseError> {
    let selection = &source["selection"];
    let run = selection["operation"] == "run-argv";
    let affected = selection["operation"] == "affected-argv";
    if !run && !affected && selection["operation"] != "run-many-argv" { return Ok(None); }
    let invalid = || ParseError::Refusal("Closed task argument envelope required".to_owned());
    if source.get("tasks").is_some() || source.get("configuration").is_some() || source["excludeDependencies"] != false
        || source["args"].as_array().is_none_or(|args| !args.is_empty())
    {
        return Err(invalid());
    }
    let argv = selection["argv"].as_array().ok_or_else(invalid)?.iter()
        .map(|value| value.as_str().ok_or_else(invalid)).collect::<Result<Vec<_>, _>>()?;
    let (mut selected, configuration, arguments, exclude_dependencies) = if run {
        let request = parse_run(&argv, cancelled)?;
        (json!({"operation":"run","task":request.task}), request.configuration, request.args, request.exclude_dependencies)
    } else if affected {
        let options = affected_options(&argv, cancelled)?;
        let all = options.enabled(&["all"]);
        let explicit = options.list(&["files"]);
        let files = match (all, explicit.is_empty(), selection.get("observedFiles")) {
            (true, _, None) => json!([]),
            (false, false, None) => json!(explicit),
            (false, true, Some(files)) if files.is_array() => files.clone(),
            _ => return Err(invalid()),
        };
        let request = options.request();
        (json!({"operation":"affected","all":all,"files":files,"exclude":request.exclude,"targets":request.targets}),
            request.configuration, request.args, request.exclude_dependencies)
    } else {
        let request = parse(&argv, cancelled)?;
        (json!({"operation":"run-many","projects":request.projects,"exclude":request.exclude,"targets":request.targets}),
            request.configuration, request.args, request.exclude_dependencies)
    };
    if let Some(mode) = selection.get("mode") { selected["mode"] = mode.clone(); }
    let configuration = configuration.map(str::to_owned);
    let forwarded = arguments.into_iter().map(str::to_owned).collect::<Vec<_>>();
    source["selection"] = selected;
    source["args"] = json!(forwarded);
    source["excludeDependencies"] = json!(exclude_dependencies);
    if let Some(configuration) = configuration { source["configuration"] = json!(configuration); }
    Ok(Some(forwarded))
}

#[cfg(test)]
#[test]
fn portable_original_argv_is_normalized_or_refused() {
    for (command, fixture) in [
        ("run-many", include_str!("🧪️tests/🔣️.json")),
        ("run", include_str!("🧪️tests/single.json")),
        ("exec", include_str!("🧪️tests/exec.json")),
    ] {
        let rows: Value = serde_json::from_str(fixture).unwrap();
        for row in rows["accepted"].as_array().unwrap().iter().chain(rows["refused"].as_array().unwrap()) {
            let arguments = row["arguments"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect::<Vec<_>>();
            let evaluate = |cancelled: &dyn Fn() -> bool| {
                match command {
                    "run" => parse_run(&arguments, cancelled).map(|request| serde_json::to_value(request).unwrap()),
                    "exec" => parse_exec(&arguments, cancelled).map(|request| serde_json::to_value(request).unwrap()),
                    _ => parse(&arguments, cancelled).map(|request| serde_json::to_value(request).unwrap()),
                }
            };
            let actual = evaluate(&|| false);
            if let Some(reason) = row["error"].as_str() {
                assert_eq!(actual, Err(ParseError::Refusal(reason.to_owned())), "{arguments:?}");
            } else {
                assert_eq!(actual.unwrap(), row["request"], "{arguments:?}");
            }
            assert_eq!(evaluate(&|| true), Err(ParseError::Cancelled));
        }
    }
}

#[cfg(test)]
#[test]
fn affected_argv_distinguishes_explicit_changes_from_observed_files() {
    let corpus: Value = serde_json::from_str(include_str!("🧪️tests/affected.json")).unwrap();
    for row in corpus["accepted"].as_array().unwrap().iter().chain(corpus["refused"].as_array().unwrap()) {
        let mut selection = json!({"operation":"affected-argv","argv":row["argv"]});
        if let Some(files) = row.get("observedFiles") { selection["observedFiles"] = files.clone(); }
        let mut request = json!({"selection":selection,"args":[],"excludeDependencies":false});
        assert_eq!(normalize(&mut request, &|| true), Err(ParseError::Cancelled));
        let result = normalize(&mut request, &|| false);
        if row.get("requested").is_none() {
            assert!(matches!(result, Err(ParseError::Refusal(_))), "{row}");
        } else {
            assert_eq!(json!(result.unwrap().unwrap()), row.get("args").cloned().unwrap_or(json!([])));
            assert_eq!(request["selection"]["files"], row["files"]);
            assert_eq!(request["selection"]["targets"], row["targets"]);
            assert_eq!(request["selection"]["all"], row["all"] == true);
        }
    }
}

#[cfg(test)]
#[test]
fn affected_revision_choices_match_the_shared_git_corpus() {
    let corpus: Value = serde_json::from_str(include_str!("🧪️tests/changed-revisions.json")).unwrap();
    for row in corpus.as_array().unwrap() {
        let argv = row["argv"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect::<Vec<_>>();
        assert_eq!(git_query(&argv, &|| false).unwrap(), json!({"revisions":row["revisions"],"untracked":row["untracked"]}));
        assert_eq!(git_query(&argv, &|| true), Err(ParseError::Cancelled));
    }
}
