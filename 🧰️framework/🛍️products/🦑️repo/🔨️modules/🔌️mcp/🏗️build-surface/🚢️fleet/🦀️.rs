//! 🚢️ Projects reviewed remote catalogue operations to the typed MCP build surface.
use super::{catalogue_flag, invalid, result_schema, BuildInput, BuildPolicy, BuildTool, Catalogue, Deserialize, Error, Schema, Tool, Value};
use super::policy::Text;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Remote {
    pub mode: String,
    pub execution: String,
    pub verb: Option<String>,
    pub capability: String,
    pub seconds: i64,
    pub memory_megabytes: i64,
    pub arguments: Vec<Argument>,
}

#[derive(Clone, Debug, Deserialize)]
pub(super) struct Argument {
    name: String,
    kind: String,
    flag: Option<String>,
    pattern: Option<String>,
    #[serde(default)]
    values: Vec<String>,
    #[serde(default)]
    min: u64,
    max: Option<u64>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Policy {
    controls: Vec<Control>,
    maximum_argument_characters: u64,
    maximum_words: u64,
    maximum_paths: u64,
    word_pattern: String,
    path_pattern: String,
    name_pattern: String,
    list_description: BTreeMap<String, Text>,
    note: Text,
    review_required: Text,
    routes: BTreeMap<String, Route>,
    excluded: BTreeMap<String, Text>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Control {
    name: String,
    flag: String,
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    required: bool,
    #[serde(default)]
    pattern: String,
    #[serde(rename = "enum", default)]
    enumeration: Vec<String>,
    minimum: Option<i64>,
    maximum: Option<i64>,
    description: Text,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Route {
    kind: String,
    name: Option<String>,
    summary: Option<Text>,
    arguments: BTreeSet<String>,
    #[serde(default)]
    bind: BTreeSet<String>,
}

pub(super) fn derive(catalogue: &Catalogue, build: &BuildPolicy, tools: &mut Vec<BuildTool>) -> Result<BTreeMap<String, Text>, Error> {
    let Some(policy) = &build.fleet else { return Ok(BTreeMap::new()) };
    if !catalogue.operations.iter().any(|op| op.name == "fleet" && op.subcommands.iter().any(|sub| sub.name == "run")) { return Ok(BTreeMap::new()); }
    let mut found = BTreeSet::new();
    let mut excluded = BTreeMap::new();
    for operation in &catalogue.operations {
        let primary = operation.remote.as_ref().map(|remote| (remote.verb.as_deref(), &operation.summary, remote));
        let subcommands = operation.subcommands.iter().filter_map(|sub| sub.remote.as_ref().map(|remote| (Some(sub.name.as_str()), &sub.summary, remote)));
        for (subcommand, summary, remote) in primary.into_iter().chain(subcommands) {
            if remote.mode != "allowed" { continue; }
            let id = subcommand.map_or_else(|| operation.name.clone(), |sub| format!("{} {sub}", operation.name));
            if !found.insert(id.clone()) { return Err(invalid(format!("duplicate remote operation {id}"))); }
            if let Some(reason) = policy.excluded.get(&id) { excluded.insert(id, reason.clone()); continue; }
            let tool = policy.routes.get(&id).filter(|route| {
                route.bind.iter().all(|name| remote.arguments.iter().any(|arg| arg.name == *name && arg.kind == "flag")) &&
                    route.arguments.iter().all(|name| remote.arguments.iter().any(|arg| arg.name == *name)) &&
                    remote.arguments.iter().all(|arg| arg.min == 0 || route.arguments.contains(&arg.name))
            }).filter(|_| remote.execution == "command");
            let Some(route) = tool else { excluded.insert(id, policy.review_required.clone()); continue; };
            match project(catalogue, build, policy, route, &id, &operation.name, remote, summary) {
                Ok(tool) => tools.push(tool),
                Err(_) => { excluded.insert(id, policy.review_required.clone()); }
            }
        }
    }
    Ok(excluded)
}

#[allow(clippy::too_many_arguments)]
fn project(catalogue: &Catalogue, build: &BuildPolicy, policy: &Policy, route: &Route, id: &str, operation: &str, remote: &Remote, summary: &Text) -> Result<BuildTool, Error> {
    let kind = build.kinds.get(&route.kind).ok_or_else(|| invalid("unknown fleet tool effect"))?;
    let mut annotations = kind.annotations.clone();
    annotations.open_world_hint = Some(true);
    let mut tool = BuildTool {
        schema: Tool {
            name: route.name.clone().unwrap_or_else(|| format!("fleet_run_{}", id.replace([' ', '-'], "_"))),
            title: format!("repo fleet run {id}"),
            description: format!("{}\n\nCLI: repo fleet run {id} --on=<worker|any>\n{}\nCapability: {}", route.summary.as_ref().unwrap_or(summary).bilingual(), policy.note.bilingual(), remote.capability),
            input_schema: Schema { kind: "object".into(), additional_properties: Some(false), ..Default::default() },
            output_schema: Some(result_schema()), annotations: Some(annotations), task_support: kind.task_support.clone(),
        },
        operation: "fleet".into(), subcommand: "run".into(), kind: route.kind.clone(), priority: String::new(), native: super::operation_of(catalogue, "fleet")?.native_owned(),
        inputs: Vec::new(), bound: BTreeMap::new(), any_of: Vec::new(), remote: Some(id.into()),
    };
    for control in &policy.controls {
        let max = match control.name.as_str() {
            "seconds" => control.maximum.map(|max| max.min(remote.seconds)),
            _ => control.maximum,
        };
        let min = if control.name == "memory_megabytes" { Some(remote.memory_megabytes) } else { control.minimum };
        tool.add(BuildInput { name:control.name.clone(), flag:control.flag.clone(), ..Default::default() }, Schema {
            kind:control.kind.clone(), description:control.description.bilingual(), pattern:control.pattern.clone(), enumeration:control.enumeration.clone(), minimum:min, maximum:max, ..Default::default()
        }, control.required)?;
    }
    for arg in &remote.arguments {
        let flag = arg.flag.clone().unwrap_or_default();
        if route.bind.contains(&arg.name) { tool.bound.insert(flag, Value::Bool(true)); continue; }
        if !route.arguments.contains(&arg.name) { continue; }
        let mut input = BuildInput { name:arg.name.clone(), flag:flag.clone(), ..Default::default() };
        let schema = if let Some(description) = policy.list_description.get(&arg.kind) {
            input.remote_list = arg.kind.clone();
            let (pattern, maximum) = match arg.kind.as_str() {
                "paths" => (&policy.path_pattern, policy.maximum_paths),
                "words" => (&policy.word_pattern, policy.maximum_words),
                "names" => (&policy.name_pattern, policy.maximum_words),
                _ => return Err(invalid("unknown fleet list kind")),
            };
            Schema { kind:"array".into(), description:description.bilingual(), min_items:arg.min, max_items:arg.max.unwrap_or(maximum).min(maximum),
                items:Some(Box::new(Schema { kind:"string".into(), pattern:pattern.clone(), min_length:1, max_length:policy.maximum_argument_characters, ..Default::default() })), ..Default::default() }
        } else {
            let description = catalogue_flag(catalogue, &flag, operation)?.description.bilingual();
            match arg.kind.as_str() {
                "flag" => Schema::boolean(&description),
                "choice" => Schema { enumeration:arg.values.clone(), max_length:policy.maximum_argument_characters, ..Schema::string(&description) },
                "token" => Schema { pattern:arg.pattern.clone().ok_or_else(|| invalid("remote token needs a pattern"))?, min_length:1, max_length:policy.maximum_argument_characters, ..Schema::string(&description) },
                _ => return Err(invalid("unknown fleet argument kind")),
            }
        };
        tool.add(input, schema, arg.min != 0)?;
    }
    let lang = build.globals.iter().find(|row| row.flag == "--language").ok_or_else(|| invalid("fleet language declaration"))?;
    let choices = super::enumeration(&catalogue_flag(catalogue, &lang.flag, "")?.value_name);
    tool.add(BuildInput { name:lang.input.clone(), flag:lang.flag.clone(), variable:lang.environment.clone(), ..Default::default() }, Schema { enumeration:choices, ..Schema::string(&lang.description.bilingual()) }, false)?;
    let agent = &build.identity;
    tool.add(BuildInput { name:agent.argument.clone(), agent:true, ..Default::default() }, Schema { pattern:agent.pattern.clone(), min_length:1, ..Schema::string(&agent.description.bilingual()) }, false)?;
    tool.schema.input_schema.required.sort_unstable();
    tool.schema.input_schema.any_of = vec![
        Schema { not: Some(Box::new(Schema { required: vec!["headroom_megabytes".into()], ..Default::default() })), ..Default::default() },
        Schema { properties: BTreeMap::from([("worker".into(), Schema { enumeration: vec!["any".into()], ..Default::default() })]), ..Default::default() },
    ];
    Ok(tool)
}
