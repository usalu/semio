//! 🗓️ Projects the semio task closure over a complete admitted graph.

use serde::Serialize;
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};

#[path = "🎯️affected/🦀️.rs"]
mod affected;
#[path = "🎯️affected/✉️wire/🦀️.rs"]
pub(super) mod affected_wire;
#[path = "🏗️execution/🦀️.rs"]
pub(super) mod execution;

/// 🚧️ A projection can stop, defer a dependency selector, or reject a request.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Error {
    Cancelled,
    Unsupported,
    Rejected(Refusal),
}

/// 🚦️ Reports a terminal planner refusal without formatting it for a command or language.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub(super) enum Refusal {
    #[serde(rename = "task.arguments-policy")]
    ArgumentsPolicy { task: String },
    #[serde(rename = "task.arguments-refused")]
    ArgumentsRefused { task: String },
    DependencyCycle { tasks: Vec<String> },
    #[serde(skip)]
    Message(String),
}

#[cfg(test)]
impl Refusal {
    fn expectation_text(&self) -> String {
        match self {
            Self::ArgumentsPolicy { .. } => "task.arguments-policy".to_owned(),
            Self::ArgumentsRefused { .. } => "task.arguments-refused".to_owned(),
            Self::DependencyCycle { tasks } => format!("Build task dependency cycle: {}", tasks.join(" -> ")),
            Self::Message(message) => message.clone(),
        }
    }
}

type Result<T> = std::result::Result<T, Error>;

fn reject(message: impl Into<String>) -> Error { Error::Rejected(Refusal::Message(message.into())) }

#[derive(Clone)]
struct Target<'a> {
    project: &'a str,
    target: &'a str,
    configuration: Option<&'a str>,
    id: String,
}

struct Visit<'a> {
    target: Target<'a>,
    inherited: Option<&'a str>,
    arguments: bool,
}

struct Frame<'a> {
    target: Target<'a>,
    pending: Vec<Result<Visit<'a>>>,
    edges: Vec<String>,
    arguments: bool,
}

#[derive(Serialize)]
struct Task {
    id: String,
    project: String,
    target: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    configuration: Option<String>,
    dependencies: Vec<String>,
    arguments: bool,
}

#[derive(Serialize)]
struct Plan {
    tasks: Vec<Task>,
    selected: Vec<String>,
    #[serde(skip)]
    requested: Option<Vec<String>>,
}

struct Planner<'a> {
    graph: &'a Value,
    project_order: Vec<&'a str>,
    target_order: Vec<&'a str>,
    project_edges: &'a HashMap<&'a str, Vec<&'a str>>,
    matched_targets: HashMap<&'a str, Vec<&'a str>>,
    explicit: HashSet<String>,
    complete: HashSet<String>,
    authority: Option<&'a str>,
    exclude: bool,
    arguments: bool,
    cancelled: &'a dyn Fn() -> bool,
}

fn string_array(row: &Value) -> Result<Vec<&str>> {
    row.as_array().ok_or(Error::Unsupported)?.iter().map(|value| value.as_str().ok_or(Error::Unsupported)).collect()
}

/// 🎯️ Selects the affected project names without resolving or executing any target.
pub(super) fn affected_projects<'a>(graph: &'a Value, files: &[String], cancelled: &dyn Fn() -> bool) -> Result<Vec<&'a str>> {
    let files: Vec<_> = files.iter().map(String::as_str).collect();
    let mut names: Vec<_> = affected::projects(graph, &files, cancelled)?.into_iter().collect();
    names.sort_unstable_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    Ok(names)
}

fn mode(value: &str) -> bool {
    matches!(value, "prototype" | "release")
}

fn definition<'a>(graph: &'a Value, target: &Target<'_>) -> &'a Value {
    &graph["projects"][target.project]["targets"][target.target]
}

fn identify<'a>(graph: &'a Value, strings: &'a str, inherited: Option<&'a str>) -> Result<Target<'a>> {
    let mut parts = strings.split(':');
    let project = parts.next().unwrap();
    let target = parts.next().ok_or_else(|| reject(format!("Unknown build task: {strings}")))?;
    let configuration = parts.next();
    if parts.next().is_some() || !graph["projects"][project]["targets"][target].is_object() {
        return Err(reject(format!("Unknown build task: {strings}")));
    }
    resolve(graph, project, target, configuration, inherited)
}

fn resolve<'a>(graph: &'a Value, project: &'a str, target: &'a str, requested: Option<&'a str>, inherited: Option<&'a str>) -> Result<Target<'a>> {
    let base = &graph["projects"][project]["targets"][target];
    let admitted = |value: &str| match base["configurations"].as_object() {
        Some(configs) if !configs.is_empty() => configs.contains_key(value),
        _ => mode(value),
    };
    if let Some(value) = requested.filter(|value| !value.is_empty() && !admitted(value)) {
        let identity = format!("{project}:{target}:{value}");
        return Err(reject(format!("Unknown build configuration: {identity}\nUnbekannte Build-Konfiguration: {identity}")));
    }
    let configuration = requested.or(inherited).filter(|value| admitted(value)).or_else(|| base["defaultConfiguration"].as_str().filter(|value| admitted(value)));
    let id = configuration.map_or_else(|| format!("{project}:{target}"), |value| format!("{project}:{target}:{value}"));
    Ok(Target { project, target, configuration, id })
}

fn wildcard(pattern: &str, value: &str) -> bool {
    let Some((first, rest)) = pattern.split_once('*') else { return pattern == value; };
    let Some(mut middle) = value.strip_prefix(first) else { return false; };
    let mut pieces = rest.split('*').peekable();
    while let Some(piece) = pieces.next() {
        if pieces.peek().is_none() { return middle.ends_with(piece); }
        let Some((_, tail)) = middle.split_once(piece) else { return false; };
        middle = tail;
    }
    false
}

fn match_glob(pattern: &str, value: &str) -> Result<bool> {
    if !pattern.contains(['*', '?', '[', ']', '{', '}', '(', ')', '\\', '!']) { return Ok(pattern == value); }
    if pattern.is_empty() || pattern.contains(['?', '[', ']', '{', '}', '(', ')', '\\', '!', '/', '\n', '\r'])
        || value.contains(['/', '\n', '\r']) || value.starts_with('.') { return Err(Error::Unsupported); }
    Ok(wildcard(pattern, value))
}

impl<'a> Planner<'a> {
    fn check(&self) -> Result<()> {
        if (self.cancelled)() { Err(Error::Cancelled) } else { Ok(()) }
    }

    fn options(&mut self, pattern: &'a str) -> Result<Vec<&'a str>> {
        if let Some(matches) = self.matched_targets.get(pattern) { return Ok(matches.clone()); }
        let mut matches = Vec::new();
        for &name in &self.target_order {
            self.check()?;
            if match_glob(pattern, name)? { matches.push(name); }
        }
        self.matched_targets.insert(pattern, matches.clone());
        Ok(matches)
    }

    fn candidates(&self, owner: &str, target: &str) -> Result<Vec<&'a str>> {
        let mut seen = HashSet::new();
        let mut pending = self.project_edges.get(owner).cloned().unwrap_or_default();
        let mut matches = Vec::new();
        while let Some(candidate) = pending.pop() {
            self.check()?;
            if !seen.insert(candidate) { continue; }
            if self.graph["projects"][candidate]["targets"][target].is_object() { matches.push(candidate); }
            else { pending.extend(self.project_edges.get(candidate).into_iter().flatten().copied()); }
        }
        Ok(matches)
    }

    fn matching_projects(&self, patterns: &[&'a str]) -> Result<Vec<&'a str>> {
        if let [name] = patterns {
            if !name.contains(['*', '?', '[', ']', '{', '}', '(', ')', '\\', '!']) {
                return Ok(self.graph["projects"].get(*name).map(|_| vec![*name]).unwrap_or_default());
            }
        }
        let mut projects = Vec::new();
        for &project in &self.project_order {
            self.check()?;
            let mut positive = false;
            let mut excluded = false;
            for pattern in patterns {
                if let Some(negative) = pattern.strip_prefix('!') { excluded |= match_glob(negative, project)?; }
                else { positive |= match_glob(pattern, project)?; }
            }
            if positive && !excluded { projects.push(project); }
        }
        Ok(projects)
    }

    fn add(&self, pending: &mut Vec<Result<Visit<'a>>>, owner: &Visit<'a>, project: &'a str, target: &'a str,
        configuration: Option<&'a str>, forwarded: bool) -> Result<()> {
        let label = || configuration.map_or_else(|| format!("{project}:{target}"), |name| format!("{project}:{target}:{name}"));
        if !self.graph["projects"][project].is_object() {
            if self.exclude { return Ok(()); }
            return Err(reject(format!("Unknown build task dependency: {} depends on {}, but project {project} is not in the build graph", owner.target.id, label())));
        }
        if !self.graph["projects"][project]["targets"][target].is_object() {
            return Err(reject(format!("Unknown build task dependency: {} depends on {}, but project {project} defines no target {target}", owner.target.id, label())));
        }
        if configuration.is_some_and(|name| name.contains(':')) { return Err(Error::Unsupported); }
        let target = resolve(self.graph, project, target, configuration, owner.inherited)?;
        if target.id != owner.target.id && (!self.exclude || self.explicit.contains(&target.id)) {
            pending.push(Ok(Visit { inherited: configuration.or(owner.inherited).or(target.configuration), target, arguments: forwarded }));
        }
        Ok(())
    }

    fn frame(&mut self, mut visit: Visit<'a>) -> Result<Frame<'a>> {
        self.check()?;
        let task = &visit.target;
        let base = definition(self.graph, task);
        if let Some(configuration) = task.configuration {
            if mode(configuration) {
                if self.authority.is_some_and(|value| configuration != value) { return Err(Error::Unsupported); }
                let fixed = base.pointer("/metadata/semio/buildMode/fixed").and_then(Value::as_str);
                if fixed.is_some_and(|value| value != configuration) { return Err(Error::Unsupported); }
            }
            if let Some(configured) = base["configurations"].get(configuration) {
                validate_configuration(base, configured)?;
            }
        }
        if self.explicit.contains(&task.id) { visit.arguments = self.arguments; }
        if let Some(policy) = base.pointer("/metadata/semio/arguments") {
            if policy.as_object().is_none_or(|fields| fields.len() != 1 || fields.get("maximum").and_then(Value::as_f64) != Some(0.0)) {
                return Err(Error::Rejected(Refusal::ArgumentsPolicy { task: task.id.clone() }));
            }
            if visit.arguments { return Err(Error::Rejected(Refusal::ArgumentsRefused { task: task.id.clone() })); }
        }
        let mut pending = Vec::new();
        if let Err(error) = self.expand_dependencies(&visit, &mut pending) {
            if error == Error::Cancelled { return Err(error); }
            pending.push(Err(error));
        }
        pending.reverse();
        Ok(Frame { target: visit.target, pending, edges: Vec::new(), arguments: visit.arguments })
    }

    fn expand_dependencies(&mut self, visit: &Visit<'a>, pending: &mut Vec<Result<Visit<'a>>>) -> Result<()> {
        let task = &visit.target;
        let base = definition(self.graph, task);
        for dependency in base["dependsOn"].as_array().into_iter().flatten() {
            self.check()?;
            let pattern = dependency.as_str().or_else(|| dependency["target"].as_str()).ok_or(Error::Unsupported)?;
            let projects = &dependency["projects"];
            let from_dependencies = pattern.starts_with('^') || projects == "dependencies" || dependency["dependencies"] == true;
            let operation = pattern.strip_prefix('^').unwrap_or(pattern);
            let forwarded = dependency["params"] == "forward" && visit.arguments;
            if let Some((project, tail)) = operation.split_once(':') {
                let (target, configuration) = tail.split_once(':').map_or((tail, None), |(target, config)| (target, Some(config)));
                self.add(pending, visit, project, target, configuration, forwarded)?;
                continue;
            }
            let patterns = match projects {
                Value::Null => vec![task.project],
                Value::String(value) if value == "self" => vec![task.project],
                Value::String(value) => vec![value.as_str()],
                list => string_array(list)?,
            };
            let names = self.options(operation)?;
            if names.is_empty() { continue; }
            let projects = if from_dependencies { Vec::new() } else { self.matching_projects(&patterns)? };
            for name in names {
                let candidates = if from_dependencies { self.candidates(task.project, name)? } else { projects.clone() };
                for project in candidates {
                    if self.graph["projects"][project]["targets"][name].is_object() { self.add(pending, visit, project, name, None, forwarded)?; }
                }
            }
        }
        Ok(())
    }
}

fn validate_configuration(base: &Value, configured: &Value) -> Result<()> {
    let fields = configured.as_object().ok_or(Error::Unsupported)?;
    let row = configured["execution"].as_object().ok_or(Error::Unsupported)?;
    let fixed = ["kind", "program", "ownerArguments", "nativeOwnerCommand", "executor", "inputs", "outputs", "dependsOn", "cache", "continuous", "parallelism", "metadata", "defaultConfiguration", "configurations", "options"];
    if fields.len() != 1 || row.keys().any(|key| fixed.contains(&key.as_str())) { return Err(Error::Unsupported); }
    if row.get("env").is_some_and(|env| env.as_object().is_none_or(|fields| fields.values().any(|value| !value.is_string())))
        || row.get("args").is_some_and(|args| string_array(args).is_err()) { return Err(Error::Unsupported); }
    let has = |name| row.contains_key(name);
    let previous = base["execution"].as_object().ok_or(Error::Unsupported)?;
    if previous.contains_key("program") && (has("command") || has("commands"))
        || has("command") && (has("commands") || previous.contains_key("commands"))
        || has("commands") && previous.contains_key("command") { return Err(Error::Unsupported); }
    Ok(())
}

fn ordered<'a>(declared: &'a Value, actual: HashSet<&str>) -> Result<Vec<&'a str>> {
    let order = string_array(declared)?;
    if order.len() != actual.len() || order.iter().copied().collect::<HashSet<_>>() != actual { return Err(Error::Unsupported); }
    Ok(order)
}

fn selector(pattern: &str, value: &str) -> Result<bool> {
    if pattern.contains(['?', '[', ']', '{', '}', '(', ')', '\\']) { return Err(Error::Unsupported); }
    if pattern.contains('*') && value.contains(['\n', '\r', '\u{2028}', '\u{2029}']) { return Err(Error::Unsupported); }
    Ok(wildcard(pattern, value))
}

fn matches_project(pattern: &str, name: &str, project: &Value) -> Result<bool> {
    if let Some(tag) = pattern.strip_prefix("tag:") {
        for value in project["tags"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            if selector(tag, value)? { return Ok(true); }
        }
        return Ok(false);
    }
    let root = project["root"].as_str().ok_or(Error::Unsupported)?;
    if let Some(pattern) = pattern.strip_prefix("name:") { return selector(pattern, name); }
    if let Some(pattern) = pattern.strip_prefix("directory:") { return selector(pattern, root); }
    Ok(selector(pattern, name)? || selector(pattern, root)?)
}

fn task_id(project: &str, target: &str, configuration: Option<&str>, environment: Option<&str>, base: &Value) -> String {
    let implicit = environment.filter(|value| base["configurations"].get(*value).is_some());
    configuration.or(implicit).filter(|value| !value.is_empty()).map_or_else(|| format!("{project}:{target}"), |value| format!("{project}:{target}:{value}"))
}

fn selected_owners<'a>(projects: &'a Map<String, Value>, patterns: &[&str], exclusions: &[&str],
    eligible: impl Fn(&str) -> bool, cancelled: &dyn Fn() -> bool) -> Result<Vec<&'a String>> {
    let mut selected = Vec::new();
    for (name, project) in projects {
        if cancelled() { return Err(Error::Cancelled); }
        if !eligible(name) { continue; }
        let mut include = patterns.first().is_none_or(|pattern| pattern.starts_with('!'));
        for pattern in patterns {
            if cancelled() { return Err(Error::Cancelled); }
            let negative = pattern.starts_with('!');
            if matches_project(pattern.strip_prefix('!').unwrap_or(pattern), name, project)? { include = !negative; }
        }
        if include {
            for pattern in exclusions {
                if cancelled() { return Err(Error::Cancelled); }
                if matches_project(pattern, name, project)? { include = false; break; }
            }
        }
        if include { selected.push(name); }
    }
    selected.sort_unstable_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    Ok(selected)
}

#[derive(serde::Serialize)]
struct ExecTarget<'a> {
    project: &'a str,
    target: &'static str,
}

#[derive(serde::Serialize)]
struct ExecTask<'a> {
    id: &'a str,
    target: ExecTarget<'a>,
}

struct OrderedEntries<'a, T>(Vec<(&'a str, T)>);

impl<T: serde::Serialize> serde::Serialize for OrderedEntries<'_, T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.collect_map(self.0.iter().map(|(key, value)| (key, value)))
    }
}

#[derive(serde::Serialize)]
struct ExecGraph<'a> {
    roots: &'a [String],
    tasks: OrderedEntries<'a, ExecTask<'a>>,
    dependencies: OrderedEntries<'a, [String; 0]>,
}

pub(super) fn exec_plan(request: &Value, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>> {
    if cancelled() { return Err(Error::Cancelled); }
    let owners = request["owners"].as_object().ok_or(Error::Unsupported)?;
    let (patterns, exclusions, forwarded) = if request["operation"] == "exec-argv" {
        let argv = string_array(&request["argv"])?;
        let parsed = crate::run_many_request::parse_exec(&argv, cancelled).map_err(|error| {
            if error == crate::run_many_request::ParseError::Cancelled { Error::Cancelled } else { Error::Unsupported }
        })?;
        if request["dryRun"].as_bool() != Some(parsed.dry_run) {
            return Err(Error::Unsupported);
        }
        (parsed.projects, parsed.exclude, Some(parsed.args))
    } else {
        (string_array(&request["projects"])?, string_array(&request["exclude"])?, None)
    };
    for pattern in patterns.iter().chain(&exclusions) {
        if cancelled() { return Err(Error::Cancelled); }
        selector(pattern, "")?;
    }
    let selected = selected_owners(owners, &patterns, &exclusions, |_| true, cancelled)?;
    let ids: Vec<_> = selected.iter().map(|name| format!("{name}:repo-exec")).collect();
    let mut tasks = Vec::with_capacity(ids.len());
    let mut dependencies = Vec::with_capacity(ids.len());
    for (id, project) in ids.iter().map(String::as_str).zip(selected) {
        if cancelled() { return Err(Error::Cancelled); }
        tasks.push((id, ExecTask { id, target: ExecTarget { project, target: "repo-exec" } }));
        dependencies.push((id, []));
    }
    let graph = ExecGraph { roots: &ids, tasks: OrderedEntries(tasks), dependencies: OrderedEntries(dependencies) };
    #[derive(serde::Serialize)]
    struct Plan<'a> { tasks: ExecGraph<'a> }
    #[derive(serde::Serialize)]
    struct Execution<'a> {
        plan: Plan<'a>,
        forwarded: Vec<&'a str>,
    }
    #[derive(serde::Serialize)]
    #[serde(untagged)]
    enum Reply<'a> {
        Plan { version: u8, plan: Plan<'a> },
        Original { version: u8, execution: Execution<'a> },
    }
    let plan = Plan { tasks: graph };
    let reply = match forwarded {
        Some(forwarded) => Reply::Original { version: 1, execution: Execution { plan, forwarded } },
        None => Reply::Plan { version: 1, plan },
    };
    Ok(serde_json::to_vec(&reply).expect("serializable exec plan"))
}

pub(super) fn select(graph: &Value, request: &Value, cancelled: &dyn Fn() -> bool) -> Result<Vec<String>> {
    if cancelled() { return Err(Error::Cancelled); }
    let configuration = request["configuration"].as_str();
    let input = &request["selection"];
    let environment = input["mode"].as_str();
    match input["operation"].as_str() {
        Some("run") => {
            let identity = input["task"].as_str().ok_or(Error::Unsupported)?;
            let parts: Vec<_> = identity.split(':').collect();
            if !(2..=3).contains(&parts.len()) || parts.iter().any(|part| part.is_empty()) { return Err(Error::Unsupported); }
            let (project, target, literal) = (parts[0], parts[1], parts.get(2).copied());
            let base = &graph["projects"][project]["targets"][target];
            if !base.is_object() || configuration.zip(literal).is_some_and(|(left, right)| left != right) { return Err(Error::Unsupported); }
            Ok(vec![task_id(project, target, literal.or(configuration), environment, base)])
        }
        Some("run-many" | "affected") => {
            let affected = input["operation"] == "affected";
            let mut patterns = if affected { Vec::new() } else { string_array(&input["projects"])? };
            if patterns.is_empty() { patterns.push("*"); }
            let exclusions = string_array(&input["exclude"])?;
            let targets = string_array(&input["targets"])?;
            if targets.is_empty() { return Err(Error::Unsupported); }
            for pattern in patterns.iter().chain(&exclusions).chain(&targets) {
                if cancelled() { return Err(Error::Cancelled); }
                selector(pattern, "")?;
            }
            let changed = if affected && input["all"] != true {
                Some(affected::projects(graph, &string_array(&input["files"])?, cancelled)?)
            } else { None };
            let projects = graph["projects"].as_object().ok_or(Error::Unsupported)?;
            let selected = selected_owners(projects, &patterns, &exclusions, |name| changed.as_ref().is_none_or(|rows| rows.contains(name)), cancelled)?;
            let mut tasks = Vec::new();
            for project in selected {
                if cancelled() { return Err(Error::Cancelled); }
                let available = projects[project]["targets"].as_object().ok_or(Error::Unsupported)?;
                let mut names: Vec<_> = available.keys().collect();
                names.sort_unstable_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
                for target in names {
                    for pattern in &targets {
                        if cancelled() { return Err(Error::Cancelled); }
                        if selector(pattern, target)? {
                            tasks.push(task_id(project, target, configuration, environment, &available[target]));
                            break;
                        }
                    }
                }
            }
            Ok(tasks)
        }
        _ => Err(Error::Unsupported),
    }
}

pub(super) struct IndexedGraph<'a> {
    pub(super) graph: &'a Value,
    pub(super) projects: &'a Map<String, Value>,
    pub(super) edges: HashMap<&'a str, Vec<&'a str>>,
}

impl<'a> IndexedGraph<'a> {
    pub(super) fn read(graph: &'a Value, cancelled: &dyn Fn() -> bool) -> Result<Self> {
        if cancelled() { return Err(Error::Cancelled); }
        if graph["version"] != 1 || graph["lean"] == true { return Err(Error::Unsupported); }
        let projects = graph["projects"].as_object().ok_or(Error::Unsupported)?;
        let mut edges: HashMap<&str, Vec<&str>> = HashMap::new();
        for edge in graph["dependencies"].as_array().ok_or(Error::Unsupported)? {
            if cancelled() { return Err(Error::Cancelled); }
            let source = edge["source"].as_str().ok_or(Error::Unsupported)?;
            let target = edge["target"].as_str().ok_or(Error::Unsupported)?;
            if projects.contains_key(target) { edges.entry(source).or_default().push(target); }
        }
        Ok(Self { graph, projects, edges })
    }
}

fn solve(graph: &Value, request: &Value, cancelled: &dyn Fn() -> bool) -> Result<Plan> {
    solve_indexed(&IndexedGraph::read(graph, cancelled)?, request, cancelled)
}

fn solve_indexed(index: &IndexedGraph<'_>, request: &Value, cancelled: &dyn Fn() -> bool) -> Result<Plan> {
    let IndexedGraph { graph, projects, edges: project_edges } = index;
    let project_order = ordered(&request["projectOrder"], projects.keys().map(String::as_str).collect())?;
    let target_order = ordered(&request["targetOrder"], projects.values().filter_map(|project| project["targets"].as_object()).flat_map(|targets| targets.keys().map(String::as_str)).collect())?;
    let configuration = request["configuration"].as_str();
    let authority = request["authority"].as_str();
    let selecting = request.get("selection").is_some();
    let inherited = if selecting { authority } else { configuration.or(authority) };
    let arguments = request.get("args").map(string_array).transpose()?.is_some_and(|args| !args.is_empty());
    let requested = selecting.then(|| select(graph, request, cancelled)).transpose()?;
    let tasks = if let Some(selected) = &requested {
        selected.iter().map(String::as_str).collect()
    } else { string_array(&request["tasks"])? };
    let initial: Vec<_> = tasks.into_iter().map(|value| {
        let target = identify(graph, value, inherited)?;
        Ok(Visit { inherited: value.split(':').nth(2).or(inherited).or(target.configuration), target, arguments })
    }).collect::<Result<_>>()?;
    if initial.is_empty() && request["selection"]["operation"] != "affected" {
        return Err(reject("At least one selected build task is required"));
    }
    let mut planner = Planner { graph, project_order, target_order, project_edges, matched_targets: HashMap::new(), explicit: initial.iter().map(|visit| visit.target.id.clone()).collect(),
        complete: HashSet::new(), authority, exclude: request["excludeDependencies"] == true, arguments, cancelled };
    let mut tasks = Vec::new();
    let mut selected = Vec::new();
    let mut selected_ids = HashSet::new();
    let mut active = HashSet::new();
    for visit in initial {
        planner.check()?;
        let id = &visit.target.id;
        if selected_ids.insert(id.clone()) { selected.push(id.clone()); }
        if planner.complete.contains(id) { continue; }
        active.insert(id.clone());
        let mut stack = vec![planner.frame(visit)?];
        while let Some(frame) = stack.last_mut() {
            planner.check()?;
            if let Some(visit) = frame.pending.pop() {
                let visit = visit?;
                let id = &visit.target.id;
                frame.edges.push(id.clone());
                if planner.complete.contains(id) { continue; }
                if !active.insert(id.clone()) {
                    let tasks = stack.iter().map(|frame| frame.target.id.clone()).chain(std::iter::once(id.clone())).collect();
                    return Err(Error::Rejected(Refusal::DependencyCycle { tasks }));
                }
                stack.push(planner.frame(visit)?);
                continue;
            }
            let Frame { target, pending: _, mut edges, arguments } = stack.pop().unwrap();
            active.remove(&target.id);
            planner.complete.insert(target.id.clone());
            edges.sort_unstable_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
            edges.dedup();
            tasks.push(Task { id: target.id, project: target.project.to_owned(), target: target.target.to_owned(),
                configuration: target.configuration.map(str::to_owned), dependencies: edges, arguments });
        }
    }
    Ok(Plan { tasks, selected, requested })
}

/// 🗂️ Binds input declarations to one task after applying the ordinary planner's selection checks.
pub(super) fn inputs_for_task<'a>(index: &IndexedGraph<'a>, request: &Value, cancelled: &dyn Fn() -> bool) -> Result<(String, Option<&'a Value>)> {
    let target = request["target"].as_str().ok_or(Error::Unsupported)?;
    let planned = solve_indexed(index, &json!({
        "tasks":[target],"args":[],"excludeDependencies":true,
        "projectOrder":request["projectOrder"],"targetOrder":request["targetOrder"],
    }), cancelled)?;
    let [task] = planned.tasks.as_slice() else { return Err(Error::Unsupported); };
    if planned.selected.as_slice() != [task.id.as_str()] { return Err(Error::Unsupported); }
    let inputs = index.projects[&task.project]["targets"][&task.target].get("inputs").filter(|row| !row.is_null());
    Ok((task.project.clone(), inputs))
}

/// 📋️ Builds the canonical dry-run plan from the authorized target selection and complete graph.
pub(super) fn plan(graph: &Value, request: &Value, cancelled: &dyn Fn() -> bool) -> Result<(Value, Vec<String>)> {
    let Plan { tasks: planned, selected, .. } = solve(graph, request, cancelled)?;
    let mut order = Vec::new();
    let mut tasks = Map::new();
    let mut dependencies = Map::new();
    let mut continuous = Map::new();
    let mut roots = Vec::new();
    let mut services = HashSet::new();
    for Task { id, project, target, configuration, dependencies: edges, arguments: _ } in planned {
        if cancelled() { return Err(Error::Cancelled); }
        if graph["projects"][&project]["targets"][&target]["continuous"] == true { services.insert(id.clone()); }
        if edges.is_empty() { roots.push(id.clone()); }
        let (waiting, ordered): (Vec<_>, Vec<_>) = edges.into_iter().partition(|dependency| services.contains(dependency));
        let mut identity = json!({"project":project,"target":target});
        if let Some(configuration) = configuration { identity["configuration"] = json!(configuration); }
        order.push(id.clone());
        tasks.insert(id.clone(), json!({"id":id,"target":identity}));
        dependencies.insert(id.clone(), json!(ordered));
        continuous.insert(id, json!(waiting));
    }
    Ok((json!({"tasks":{"roots":roots,"tasks":tasks,"dependencies":dependencies,"continuousDependencies":continuous},"selected":selected}), order))
}

/// 📄️ Serializes the public plan in planner completion order and the defined JSON field order.
pub(super) fn wire(plan: &Value, order: &[String]) -> String {
    let graph = &plan["tasks"];
    let object = |field: &str| order.iter().map(|id| {
        let entry = &graph[field][id];
        let value = if field == "tasks" {
            let target = &entry["target"];
            let configuration = target.get("configuration").map_or(String::new(), |value| format!(r#","configuration":{value}"#));
            format!(r#"{{"id":{},"target":{{"project":{},"target":{}{configuration}}}}}"#, entry["id"], target["project"], target["target"])
        } else { entry.to_string() };
        format!("{}:{value}", json!(id))
    }).collect::<Vec<_>>().join(",");
    format!(r#"{{"tasks":{{"roots":{},"tasks":{{{}}},"dependencies":{{{}}},"continuousDependencies":{{{}}}}},"selected":{}}}"#,
        graph["roots"], object("tasks"), object("dependencies"), object("continuousDependencies"), plan["selected"])
}

#[cfg(test)]
#[test]
fn shared_affected_dry_run_plan() {
    let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
    for row in fixture["affected"].as_array().unwrap() {
        let all = row["all"] == true;
        let request = json!({
            "selection":{"operation":"affected","files":row["files"],"targets":row["targets"],"exclude":row.get("exclude").cloned().unwrap_or(json!([])),"all":all},
            "projectOrder":["app","bridge","lib","other"],"targetOrder":["test","watch","locked","compile","lint-css","lint-js","check","loop-a","loop-b"],"args":[],"excludeDependencies":false
        });
        let actual = plan(&fixture["graph"], &request, &|| false);
        if let Some(error) = row["error"].as_str() {
            assert!(matches!(actual, Err(Error::Rejected(reason)) if reason.expectation_text().contains(error)));
        } else {
            let (plan, order) = actual.unwrap_or_else(|error| panic!("{row}: {error:?}"));
            assert_eq!(plan["selected"], row["selected"], "{row}");
            assert_eq!(serde_json::from_str::<Value>(&wire(&plan, &order)).unwrap(), plan);
        }
    }
}

#[cfg(test)]
#[test]
fn shared_dry_run_plan() {
    let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
    let graph = &fixture["graph"];
    let input = |row: &Value| {
        let mut request = row["request"].clone();
        request["projectOrder"] = json!(["app","bridge","lib","other"]);
        request["targetOrder"] = json!(["test","watch","locked","compile","lint-css","lint-js","check","loop-a","loop-b"]);
        request
    };
    let cases = fixture["cases"].as_array().unwrap();
    for selection in fixture["selections"].as_array().unwrap() {
        let (selected, order) = plan(graph, &input(selection), &|| false).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&wire(&selected, &order)).unwrap(), selected);
        let expected = &cases[selection["case"].as_u64().unwrap() as usize];
        assert_eq!(&selected["selected"], selection.get("selected").unwrap_or(&expected["selected"]));
        assert_eq!(selected["tasks"]["roots"], expected["roots"]);
    }
    for row in cases {
        let request = input(row);
        let result = plan(graph, &request, &|| false);
        if let Some(error) = row["error"].as_str() {
            assert!(matches!(result, Err(Error::Rejected(reason)) if reason.expectation_text().starts_with(error)));
            continue;
        }
        let (actual, order) = result.unwrap();
        assert_eq!(serde_json::from_str::<Value>(&wire(&actual, &order)).unwrap(), actual);
        let source = json!({"operation":"dry-run","graph":graph,"request":request}).to_string();
        let response = super::project(&source, 75, &|| false).unwrap();
        assert_eq!(serde_json::from_slice::<Value>(&response).unwrap(), json!({"version":1,"plan":actual}));
        assert_eq!(actual["selected"], row["selected"]);
        assert_eq!(actual["tasks"]["roots"], row["roots"]);
        for (result, expected) in [("dependencies", "edges"), ("continuousDependencies", "continuous")] {
            let edges = actual["tasks"][result].as_object().unwrap().iter().filter(|(_, edges)| !edges.as_array().unwrap().is_empty()).map(|(id, edges)| (id.clone(), edges.clone())).collect::<Map<_,_>>();
            assert_eq!(Value::Object(edges), row[expected]);
        }
        assert_eq!(plan(graph, &request, &|| true), Err(Error::Cancelled));
    }
}
