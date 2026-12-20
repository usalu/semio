//! 🏗️ Derived MCP tools for the tool-neutral repository build catalogue.

use super::{CallToolParams, CallToolResult, Context, Error, HandlerError, Progress, Resource, ResourceContent, Schema, Server, Tool, ToolAnnotations};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

#[path = "📋️coverage/🦀️.rs"]
mod coverage;
#[path = "🚢️fleet/🦀️.rs"]
mod fleet;
#[path = "📜️policy/🦀️.rs"]
mod policy;
use policy::{Backends, Catalogue, Flag, FlagType, Kind, Operation, ToolSpec};
pub use policy::{BuildAgentEnvironment, BuildEnvironment, BuildGlobal, BuildIdentity, BuildLimits, BuildPolicy, BuildPriority};

use semio_framework_repo_build_catalogue::JSON as CATALOGUE;
const BACKENDS: &str = include_str!("../../📚️library/🏗️build/🔌️backends/📋️registry/🔣️.json");
const POLICY: &str = include_str!("../🖼️assets/🏗️build-surface.json");
const URI: &str = "repo://build-surface";

/// 🧾️ How a declared tool input maps to the neutral repository invocation.
#[derive(Clone, Debug, Default)]
pub struct BuildInput {
    pub name: String,
    pub flag: String,
    pub separate: bool,
    pub positional: bool,
    pub argv: bool,
    pub(crate) remote_list: String,
    pub suffix: String,
    pub variable: String,
    pub agent: bool,
}

/// 🔧️ A registered tool, its input constraints, and the neutral operation behind it.
#[derive(Clone, Debug)]
pub struct BuildTool {
    pub schema: Tool,
    pub operation: String,
    pub subcommand: String,
    pub kind: String,
    pub inputs: Vec<BuildInput>,
    pub bound: BTreeMap<String, Value>,
    pub any_of: Vec<Vec<String>>,
    pub priority: String,
    pub native: bool,
    pub(crate) remote: Option<String>,
}

impl BuildTool {
    /// 📋️ Identifies the task plan selected by the authored dry-run binding.
    pub fn returns_plan(&self) -> bool { self.operation == "run" && self.bound.get("--dry-run").and_then(Value::as_bool) == Some(true) }

    /// 📊️ Identifies the public remote-cache report, which the status command prints as JSON unless --text is given.
    pub(crate) fn returns_remote_cache_status(&self) -> bool {
        self.remote.is_none() && self.operation == "remote-cache" && self.subcommand == "status"
    }

    /// 🧾️ Identifies the local cache status command that accepts an exact action selector.
    pub(crate) fn supports_action_receipt(&self) -> bool {
        self.remote.is_none() && self.operation == "cache" && self.subcommand == "status"
    }

    fn add(&mut self, input: BuildInput, schema: Schema, required: bool) -> Result<(), Error> {
        let schema_object = &mut self.schema.input_schema;
        if schema_object.properties.insert(input.name.clone(), schema).is_some() {
            return Err(invalid(format!("tool {} has duplicate input {}", self.schema.name, input.name)));
        }
        if required { schema_object.required.push(input.name.clone()); }
        self.inputs.push(input);
        Ok(())
    }
}

#[cfg(test)]
#[test]
fn task_plan_is_identified_by_its_bound_operation() {
    let surface = BuildSurface::embedded().unwrap();
    for (name, expected) in [("plan_task", true), ("run", false), ("units_plan", false)] {
        assert_eq!(surface.tools.iter().find(|tool| tool.schema.name == name).unwrap().returns_plan(), expected, "{name}");
    }
}

/// 📚️ The tools and exclusions derived from the same documents as the Go server.
pub struct BuildSurface {
    pub tools: Vec<BuildTool>,
    pub policy: BuildPolicy,
    remote_excluded: BTreeMap<String, policy::Text>,
}

impl BuildSurface {
    /// 📦️ Derives the built-in server catalogue without reading workspace state.
    pub fn embedded() -> Result<Self, Error> { Self::from_documents(CATALOGUE, BACKENDS, POLICY) }

    /// 🛠️ Derives the registry from the neutral catalogue, backend registry, and exposure policy.
    pub fn from_documents(catalogue: &str, backends: &str, policy: &str) -> Result<Self, Error> {
        let registry: Backends = read("backend registry", backends)?;
        let ids: Vec<_> = registry.backends.iter().map(|backend| backend.id.as_str()).collect();
        if ids.is_empty() || ids.iter().any(|id| id.is_empty() || id.contains(['|', '{', '}', '[', ']', '<', '>', '=', ',', ' ', '"'])) {
            return Err(invalid("backend registry has no valid closed set"));
        }
        let catalogue: Catalogue = read("catalogue", &catalogue.replace("{backends}", &ids.join("|")))?;
        let policy: BuildPolicy = read("build surface policy", policy)?;
        if catalogue.version != 1 || catalogue.operations.is_empty() || policy.version != 1 || policy.tools.is_empty() {
            return Err(invalid("unsupported build catalogue or policy version, or no tools"));
        }
        if policy.priority.variable.is_empty() || policy.identity.pattern.is_empty() || !policy.identity.description.complete() {
            return Err(invalid("build policy is missing its lease priority or agent identity"));
        }
        let mut tools = policy.tools.iter().map(|spec| derive(&catalogue, &policy, spec)).collect::<Result<Vec<_>, _>>()?;
        let remote_excluded = fleet::derive(&catalogue, &policy, &mut tools)?;
        tools.sort_unstable_by(|left, right| left.schema.name.cmp(&right.schema.name));
        if tools.windows(2).any(|pair| pair[0].schema.name == pair[1].schema.name) {
            return Err(invalid("duplicate tool in build surface policy"));
        }
        check_coverage(&catalogue, &policy, &tools)?;
        Ok(Self { tools, policy, remote_excluded })
    }

    /// 🌐️ Registers the derived tools and the discoverable resource in the same MCP session.
    pub fn register<F>(self, server: &mut Server, call: F) -> Result<(), Error>
    where
        F: Fn(&BuildTool, &BuildPolicy, &Context, &CallToolParams, &Progress<'_>) -> Result<CallToolResult, HandlerError> + Send + Sync + 'static,
    {
        let listing = self.listing();
        let policy = Arc::new(self.policy);
        let call = Arc::new(call);
        for tool in self.tools {
            let policy = Arc::clone(&policy);
            let call = Arc::clone(&call);
            server.register_tool(tool.schema.clone(), Box::new(move |context, params, progress| call(&tool, &policy, context, params, progress)))?;
        }
        let mime = "application/json";
        server.register_resource(Resource {
            uri: URI.into(),
            name: "build-surface".into(),
            title: "Build surface".into(),
            description: "The build tools derived from the neutral repo catalogue and the operations left out, with reasons in English and German.".into(),
            mime_type: mime.into(),
        }, Box::new(move |_, _, _| Ok(vec![ResourceContent { uri: URI.into(), mime_type: mime.into(), text: listing.clone(), blob: String::new() }])))
    }

    /// 🗂️ The tool and exclusion summary listed by the build-surface resource.
    pub fn listing(&self) -> String {
        let tools: Vec<_> = self.tools.iter().map(|tool| {
            let mut row = json!({"tool": tool.schema.name, "operation": tool.operation, "kind": tool.kind});
            if !tool.subcommand.is_empty() { row["subcommand"] = json!(tool.subcommand); }
            if let Some(id) = &tool.remote { row["remoteOperation"] = json!(id); }
            row
        }).collect();
        serde_json::to_string_pretty(&json!({"version": self.policy.version, "tools": tools, "excluded": self.policy.excluded, "remoteExcluded": self.remote_excluded})).expect("build surface listing values serialize")
    }
}

fn invalid(message: impl Into<String>) -> Error { Error::Invalid(message.into()) }

fn read<T: serde::de::DeserializeOwned>(name: &str, data: &str) -> Result<T, Error> {
    serde_json::from_str(data).map_err(|error| invalid(format!("{name}: {error}")))
}

fn property(flag: &str) -> String { flag.trim_start_matches("--").replace('-', "_") }

fn enumeration(name: &str) -> Vec<String> {
    let placeholder = ["ids", "id", "names", "name", "paths", "path", "files", "file", "projects", "targets", "n", "number", "text"];
    if !name.contains('|') { return Vec::new(); }
    let values = name.split('|');
    if values.clone().any(|value| value.is_empty() || value.contains(['[', ']', '<', '>', '=', ',', ' ']) || placeholder.contains(&value)) {
        return Vec::new();
    }
    values.map(str::to_string).collect()
}

fn catalogue_flag<'a>(catalogue: &'a Catalogue, name: &str, operation: &str) -> Result<&'a Flag, Error> {
    let rows = catalogue.flags.iter().filter(|row| row.name == name);
    rows.clone().find(|row| row.operations.iter().any(|allowed| allowed == operation))
        .or_else(|| rows.clone().find(|row| row.operations.is_empty()))
        .or_else(|| rows.into_iter().next())
        .ok_or_else(|| invalid(format!("catalogue has no flag {name}")))
}

fn input_of_flag(row: &Flag, override_type: Option<&FlagType>, fallback: Option<&Value>) -> Result<Schema, Error> {
    let mut schema = Schema { description: row.description.bilingual(), default_value: fallback.cloned(), ..Default::default() };
    if let Some(value) = fallback {
        let shown = value.as_str().map_or_else(|| value.to_string(), str::to_string);
        schema.description.push_str(&format!("\nDefault of this tool / Standard dieses Werkzeugs: {shown}"));
    }
    schema.kind = if row.value == "none" {
        "boolean"
    } else if let Some(spec) = override_type.filter(|spec| spec.kind == "integer") {
        schema.minimum = spec.minimum;
        schema.maximum = spec.maximum;
        "integer"
    } else if let Some(spec) = override_type.filter(|spec| spec.kind == "enum") {
        if spec.items.is_empty() { return Err(invalid(format!("flag {} has no closed value set", row.name))); }
        schema.enumeration = spec.items.clone();
        "string"
    } else if let Some(spec) = override_type.filter(|spec| spec.kind == "list") {
        let choices = if spec.closed { enumeration(&row.value_name) } else { spec.items.clone() };
        if spec.closed && choices.is_empty() { return Err(invalid(format!("flag {} has no closed value set", row.name))); }
        schema.items = Some(Box::new(Schema { kind: "string".into(), min_length: 1, enumeration: choices, ..Default::default() }));
        schema.min_items = 1;
        schema.unique_items = true;
        "array"
    } else {
        if row.value == "optional" { return Err(invalid(format!("flag {} takes an optional value", row.name))); }
        schema.enumeration = enumeration(&row.value_name);
        schema.min_length = u64::from(schema.enumeration.is_empty());
        "string"
    }.into();
    Ok(schema)
}

fn annotations(defaults: &Kind, overrides: Option<&ToolAnnotations>) -> ToolAnnotations {
    let Some(overrides) = overrides else { return defaults.annotations.clone() };
    ToolAnnotations {
        read_only_hint: overrides.read_only_hint.or(defaults.annotations.read_only_hint),
        destructive_hint: overrides.destructive_hint.or(defaults.annotations.destructive_hint),
        idempotent_hint: overrides.idempotent_hint.or(defaults.annotations.idempotent_hint),
        open_world_hint: overrides.open_world_hint.or(defaults.annotations.open_world_hint),
    }
}

fn operation_of<'a>(catalogue: &'a Catalogue, operation: &str) -> Result<&'a Operation, Error> {
    catalogue.operations.iter().find(|row| row.name == operation).ok_or_else(|| invalid(format!("catalogue has no operation {operation}")))
}

fn derive(catalogue: &Catalogue, policy: &BuildPolicy, spec: &ToolSpec) -> Result<BuildTool, Error> {
    let operation = operation_of(catalogue, &spec.operation)?;
    let subcommand = if spec.subcommand.is_empty() { None } else {
        Some(operation.subcommands.iter().find(|row| row.name == spec.subcommand).ok_or_else(|| invalid(format!("catalogue has no subcommand {} {}", spec.operation, spec.subcommand)))?)
    };
    let name = spec.name.clone().unwrap_or_else(|| [&spec.operation, &spec.subcommand].into_iter().filter(|word| !word.is_empty()).map(|word| word.replace('-', "_")).collect::<Vec<_>>().join("_"));
    let kind = policy.kinds.get(&spec.kind).ok_or_else(|| invalid(format!("unknown build tool kind {}", spec.kind)))?;
    let summary = spec.summary.as_ref().unwrap_or_else(|| subcommand.map_or(&operation.summary, |row| &row.summary));
    if !summary.complete() || !kind.note.complete() { return Err(invalid(format!("tool {name} needs bilingual descriptions"))); }
    if !spec.priority.is_empty() && !["interactive", "agent", "background"].contains(&spec.priority.as_str()) {
        return Err(invalid(format!("tool {name} names unknown lease priority {}", spec.priority)));
    }
    let synopsis = subcommand.map_or(&operation.synopsis, |row| &row.synopsis);
    let implementation = if operation.implementations.is_empty() { String::new() } else {
        let values = operation.implementations.iter().map(|(name, value)| format!("{name}={value}")).collect::<Vec<_>>().join(", ");
        format!("\nImplementations: {values}")
    };
    let mut tool = BuildTool {
        schema: Tool {
            name: name.clone(),
            title: format!("repo {} {}", spec.operation, spec.subcommand).trim_end().to_string(),
            description: format!("{}\n\nCLI: repo {synopsis}{implementation}\n{}", summary.bilingual(), kind.note.bilingual()),
            input_schema: Schema { kind: "object".into(), additional_properties: Some(false), ..Default::default() },
            output_schema: Some(result_schema()),
            annotations: Some(annotations(kind, spec.annotations.as_ref())),
            task_support: kind.task_support.clone(),
        },
        operation: spec.operation.clone(), subcommand: spec.subcommand.clone(), kind: spec.kind.clone(),
        inputs: Vec::new(), bound: spec.bind.clone(), any_of: spec.any_of.iter().map(|group| group.iter().map(|flag| property(flag)).collect()).collect(),
        priority: spec.priority.clone(), native: operation.native_owned(), remote: None,
    };
    if tool.returns_remote_cache_status() || tool.supports_action_receipt() {
        let code: Value = serde_json::from_str(include_str!("../🧬️schema/build-result-code.json")).expect("authored MCP result code schema");
        let mut property = Schema::string(code["description"].as_str().expect("result code description"));
        property.enumeration = code["enum"].as_array().expect("closed result codes").iter()
            .map(|code| code.as_str().expect("result code string"))
            .filter(|code| *code != "output-identity-mismatch" || tool.supports_action_receipt())
            .map(str::to_owned).collect();
        tool.schema.output_schema.as_mut().expect("build output schema").properties.insert("resultCode".into(), property);
    }
    for row in &spec.positional {
        if row.allow_empty && !row.argv { return Err(invalid(format!("tool {name} allows an empty word for non-argv input {}", row.name))); }
        let mut schema = Schema::string(&row.description.bilingual());
        if row.argv {
            schema.kind = "array".into();
            schema.items = Some(Box::new(Schema { kind: "string".into(), min_length: u64::from(!row.allow_empty), ..Default::default() }));
            schema.min_items = 1;
            schema.max_items = policy.limits.max_arguments as u64;
        } else if row.enumeration.is_empty() {
            schema.min_length = 1;
            schema.pattern = row.pattern.clone();
        } else {
            schema.enumeration = row.enumeration.clone();
        }
        tool.add(BuildInput { name: row.name.clone(), positional: true, suffix: row.suffix.clone(), argv: row.argv, ..Default::default() }, schema, !row.optional)?;
    }
    let mut flags = spec.flags.as_ref().or_else(|| subcommand.and_then(|row| row.flags.as_ref())).unwrap_or(&operation.flags).clone();
    if spec.flags.is_some() && flags.iter().any(|flag| !operation.flags.contains(flag)) {
        return Err(invalid(format!("tool {name} overrides flags outside its catalogue operation")));
    }
    for flag in spec.bind.keys().chain(spec.defaults.keys()).chain(&spec.required).chain(spec.any_of.iter().flatten()) {
        if !flags.contains(flag) { return Err(invalid(format!("tool {name} constrains unlisted flag {flag}"))); }
    }
    flags.sort_unstable();
    for flag in flags {
        if tool.bound.contains_key(&flag) || policy.omitted_flags.iter().any(|row| row.flag == flag) { continue; }
        let row = catalogue_flag(catalogue, &flag, &spec.operation)?;
        let schema = input_of_flag(row, policy.flag_types.get(&flag), spec.defaults.get(&flag))?;
        let required = spec.required.contains(&flag);
        tool.add(BuildInput { name: property(&flag), flag, separate: row.value == "separate", ..Default::default() }, schema, required)?;
    }
    for variable in &spec.environment {
        let row = policy.environment.get(variable).ok_or_else(|| invalid(format!("tool {name} has unknown environment input {variable}")))?;
        tool.add(BuildInput { name: variable.clone(), variable: row.variable.clone(), ..Default::default() }, Schema {
            enumeration: row.values.clone(), ..Schema::string(&row.description.bilingual())
        }, false)?;
    }
    for global in &policy.globals {
        let row = catalogue_flag(catalogue, &global.flag, "")?;
        let choices = enumeration(&row.value_name);
        if choices.is_empty() || !global.description.complete() || !row.description.en.contains(&global.environment) {
            return Err(invalid(format!("global {} needs a closed set and a bilingual description", global.flag)));
        }
        tool.add(BuildInput { name: global.input.clone(), flag: global.flag.clone(), variable: global.environment.clone(), ..Default::default() }, Schema {
            enumeration: choices, ..Schema::string(&global.description.bilingual())
        }, false)?;
    }
    let identity = &policy.identity;
    tool.add(BuildInput { name: identity.argument.clone(), agent: true, ..Default::default() }, Schema {
        min_length: 1, pattern: identity.pattern.clone(), ..Schema::string(&identity.description.bilingual())
    }, false)?;
    tool.schema.input_schema.required.sort_unstable();
    tool.schema.input_schema.any_of = tool.any_of.iter().cloned().map(|mut required| {
        required.sort_unstable();
        Schema { required, ..Default::default() }
    }).collect();
    if let Some(flags) = &spec.exclusive_flags {
        let schema = &mut tool.schema.input_schema;
        let fields:Vec<_> = flags.iter().map(|flag| property(flag)).collect();
        let unique:BTreeSet<_> = fields.iter().collect();
        if fields.len() < 2 || unique.len() != fields.len() || !fields.iter().all(|field| {
            !schema.required.contains(field) && schema.properties.get(field).is_some_and(|property|
                property.kind == "boolean" && property.default_value.is_none())
        }) {
            return Err(invalid(format!("tool {name} needs distinct optional boolean flags without defaults for exclusiveFlags")));
        }
        schema.definitions.insert("enabled".into(), super::J::from_value(&json!({"const":true})));
        let conflicts = fields.iter().enumerate().flat_map(|(index,left)| {
            fields[index+1..].iter().map(move |right| {
                let required=vec![left.clone(),right.clone()];
                let properties=required.iter().map(|field|(field.clone(),Schema{
                    reference:"#/definitions/enabled".into(), ..Default::default()
                })).collect();
                Schema {required,properties,..Default::default()}
            })
        }).collect();
        schema.not = Some(Box::new(Schema { any_of:conflicts, ..Default::default() }));
    }
    Ok(tool)
}

fn check_coverage(catalogue: &Catalogue, policy: &BuildPolicy, tools: &[BuildTool]) -> Result<(), Error> {
    let mut rows: BTreeSet<_> = tools.iter().map(|tool| (tool.operation.as_str(), tool.subcommand.as_str())).collect();
    if policy.fleet.is_some() && catalogue.operations.iter().any(|operation| operation.name == "fleet" && operation.subcommands.iter().any(|sub| sub.name == "run")) { rows.insert(("fleet", "run")); }
    for excluded in &policy.excluded {
        let operation = operation_of(catalogue, &excluded.operation)?;
        if !excluded.reason.complete() || (!excluded.subcommand.is_empty() && !operation.subcommands.iter().any(|row| row.name == excluded.subcommand))
            || !rows.insert((&excluded.operation, &excluded.subcommand)) {
            return Err(invalid(format!("invalid exclusion of {} {}", excluded.operation, excluded.subcommand)));
        }
    }
    let operations = catalogue.operations.iter().map(|op| (op.name.as_str(), op.subcommands.iter().map(|sub| sub.name.as_str())));
    let missing = coverage::missing(operations, &rows);
    if missing.is_empty() { Ok(()) } else { Err(invalid(format!("catalogue rows neither exposed nor excluded: {}", missing.join(", ")))) }
}

fn result_schema() -> Schema {
    let primitive = |kind: &str| Schema { kind: kind.into(), ..Default::default() };
    let text = primitive("string");
    let whole = primitive("integer");
    let flag = primitive("boolean");
    let mut agent = Schema::object(vec![("id", text.clone()), ("session", text.clone()), ("lane", text.clone())], &["id", "session", "lane"]);
    agent.additional_properties = Some(true);
    let mut truncated = Schema::object(vec![("stdout", flag.clone()), ("stderr", flag.clone())], &["stdout", "stderr"]);
    truncated.additional_properties = Some(true);
    let mut schema = Schema::object(vec![
        ("version", whole.clone()), ("tool", text.clone()), ("operation", text.clone()), ("subcommand", text.clone()),
        ("buildTool", Schema { min_length: 1, ..text.clone() }), ("ok", flag.clone()), ("exitCode", whole.clone()),
        ("cancelled", flag), ("durationMs", whole.clone()), ("command", Schema::array("")), ("agent", agent),
        ("data", Schema { description: "The JSON the operation printed.".into(), ..Default::default() }),
        ("dataOmitted", whole.clone()), ("stdout", text.clone()), ("stderr", text.clone()), ("truncated", truncated),
        ("progressEvents", whole), ("hint", text),
    ], &["version", "tool", "operation", "ok", "exitCode", "cancelled", "durationMs", "command", "agent", "stdout", "stderr", "truncated", "progressEvents"]);
    schema.additional_properties = Some(true);
    schema.description = "Structured result of one build operation.".into();
    schema
}

#[cfg(test)]
#[test]
fn fleet_catalogue_changes_do_not_hide_the_reviewed_build_surface() {
    let fixture: Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🚢️fleet-surface.json")).unwrap();
    let mut catalogue: Value = serde_json::from_str(CATALOGUE).unwrap();
    for key in ["existing", "new"] {
        let row = &fixture[key];
        let operation = catalogue["operations"].as_array_mut().unwrap().iter_mut().find(|item| item["name"] == row["operation"]).unwrap();
        let sub = operation["subcommands"].as_array_mut().unwrap().iter_mut().find(|item| item["name"] == row["subcommand"]).unwrap();
        if key == "existing" { sub["remote"]["arguments"].as_array_mut().unwrap().retain(|arg| arg["name"] != row["boundArgument"]); }
        else { sub["remote"] = row["remote"].clone(); }
    }
    let surface = BuildSurface::from_documents(&catalogue.to_string(), BACKENDS, POLICY).unwrap();
    let listed: Value = serde_json::from_str(&surface.listing()).unwrap();
    for key in fixture["unreviewed"].as_array().unwrap() {
        let key = key.as_str().unwrap();
        assert!(listed["remoteExcluded"][key]["en"].as_str().is_some());
        assert!(!surface.tools.iter().any(|tool| tool.remote.as_deref() == Some(key)));
    }
    assert!(!surface.tools.iter().any(|tool| tool.schema.name == fixture["existing"]["tool"]));
    assert!(surface.tools.iter().any(|tool| tool.schema.name == fixture["unchanged"]));
}

#[cfg(test)]
#[test]
fn build_report_schema_is_listed_and_serves_the_authored_document() {
    let fixture: Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/build-report-resource.json")).unwrap();
    let mut server = crate::repository_server(crate::RecordingRepository::new(), crate::Profile::Generic, crate::Limits::default()).unwrap();
    BuildSurface::embedded().unwrap().register(&mut server, |_, _, _, _, _| panic!("the schema resource must not run a tool")).unwrap();
    let session = Arc::new(server).connect("build-report-schema", None).unwrap();
    let init = json!({
        "jsonrpc": "2.0", "id": 0, "method": "initialize",
        "params": {"protocolVersion": crate::PROTOCOL_VERSION, "capabilities": {}, "clientInfo": {"name": "schema-test", "version": "1"}}
    });
    session.dispatch(init.to_string().as_bytes()).unwrap();
    session.dispatch(br#"{"jsonrpc":"2.0","method":"notifications/initialized","params":{}}"#).unwrap();

    let dispatch = |request: &Value| -> Value {
        let response = session.dispatch(request.to_string().as_bytes()).unwrap().unwrap();
        serde_json::from_str(&response).unwrap()
    };
    let listing = dispatch(&fixture["list"]);
    let resource = listing["result"]["resources"].as_array().unwrap().iter().find(|row| row["uri"] == fixture["read"]["params"]["uri"]).unwrap();
    assert_eq!(resource["mimeType"], fixture["mimeType"]);

    let data = dispatch(&fixture["read"]);
    let content = &data["result"]["contents"][0];
    assert_eq!(content["uri"], resource["uri"]);
    assert_eq!(content["mimeType"], resource["mimeType"]);
    let document: Value = serde_json::from_str(content["text"].as_str().unwrap()).unwrap();
    let authored: Value = serde_json::from_str(include_str!("../../📚️library/🏗️build/🧾️ci-report/🧬️schema/🔣️.json")).unwrap();
    assert_eq!(document, authored);
    assert_eq!(document["definitions"]["DryRunPlan"]["required"], fixture["planRequired"]);
}
