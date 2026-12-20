//! 🗂️ Compiles the incremental and concurrency listings from their authored catalogues.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{fs, path::Path};

#[derive(Serialize)]
struct ScenarioListingRow<'a> {
    id: &'a str,
    area: &'a str,
    kind: &'a str,
    target: &'a str,
    title: &'a str,
}

#[derive(Deserialize, Serialize)]
struct Session {
    id: String,
    group: String,
}

#[derive(Deserialize, Serialize)]
struct Workload {
    id: String,
    criteria: String,
    sessions: Vec<Session>,
}

fn read(path: &str) -> Value {
    println!("cargo:rerun-if-changed={path}");
    serde_json::from_slice(&fs::read(path).expect("read catalogue")).expect("parse catalogue")
}

fn text(value: &Value) -> String {
    value.as_str().expect("catalogue text").to_owned()
}

fn grid(rows: Vec<[String; 5]>, right: Option<usize>) -> String {
    let widths: [usize; 5] = std::array::from_fn(|i| {
        rows.iter().map(|row| row[i].encode_utf16().count()).max().unwrap_or_default()
    });
    rows.into_iter().map(|row| {
        let cells = row.into_iter().enumerate().map(|(i, value)| {
            let pad = " ".repeat(widths[i] - value.encode_utf16().count());
            if Some(i) == right { pad + &value } else { value + &pad }
        }).collect::<Vec<_>>();
        cells.join("  ").trim_end().to_owned()
    }).collect::<Vec<_>>().join("\n")
}

#[derive(Serialize)]
struct Subcommand<'a> {
    name: &'a str,
    flags: &'a Value,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BuildRoute<'a> {
    operation: &'a str,
    requires: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_requirements: Option<&'a Value>,
    kernel: &'a str,
    module: &'a str,
    native_handlers: Vec<&'a str>,
    native_graph_requests: Vec<&'a str>,
    flags: &'a Value,
    subcommands: Vec<Subcommand<'a>>,
    dry_run: bool,
    progress: bool,
    cancellable: bool,
    reads_graph: bool,
    memory_capped: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RouteInventory<'a> { version: u8, global_flags: Vec<&'a str>, examples: &'a Value, operations: Vec<BuildRoute<'a>> }

fn write_workspace_help(source: &mut String, registry: &Value) {
    use std::fmt::Write as _;
    source.push_str("pub(super) fn workspace_help_page(command: &str, language: &str) -> Option<&'static str> { match (command, language) {\n");
    for row in registry["commands"].as_array().expect("workspace commands") {
        let command = row["id"].as_str().expect("workspace command");
        if command == "repo" { continue; }
        for language in registry["languages"].as_array().expect("workspace languages").iter().map(|value| value.as_str().unwrap()) {
            let label = |name: &str| registry["labels"][name][language].as_str().expect("workspace help label");
            let requires = |row: &Value| label(match row["requires"].as_str().expect("workspace prerequisite") {
                "none" => "requiresNone", "dependencies" => "requiresDependencies", "staged" => "requiresStaged",
                other => panic!("unknown workspace prerequisite {other}"),
            });
            let default_synopsis = format!("{command} [arguments]");
            let synopsis = row["synopsis"].as_str().unwrap_or(&default_synopsis);
            let summary = row["summary"][language].as_str().expect("workspace summary");
            let mut page = format!("{command} - {summary}\n\n{}:\n  repo ./📜️script.ts {synopsis}\n\n{}: {}", label("usage"), label("requires"), requires(row));
            for route in row["routes"].as_array().into_iter().flatten() {
                let segments = route["segments"].as_array().expect("route segments").iter().map(|word| word.as_str().unwrap()).collect::<Vec<_>>();
                write!(page, "\n  {command} {}: {}", segments.join(" "), requires(route)).unwrap();
            }
            writeln!(source, "    ({command:?}, {language:?}) => Some({page:?}),").unwrap();
        }
    }
    source.push_str("    _ => None,\n} }\n");
}

fn write_native_dispatch(out: &Path, routes: &[BuildRoute<'_>], catalogue: &Value) {
    use std::fmt::Write as _;
    let names: Vec<_> = routes.iter().map(|row| row.operation).collect();
    let mut source = format!("const BUILD_VERBS: &[&str] = &{names:?};\n");
    let registry = read("../../../📚️library/🎛️commands/🗂️registry/🔣️.json");
    let tree = read("../../🧭️repo-cli/🌳️command-tree/root.json");
    let roots = tree.as_array().expect("native commands").iter().map(|row| {
        row["usage"].as_str().expect("native command usage").split_ascii_whitespace().next().expect("native command name")
    }).collect::<std::collections::BTreeSet<_>>();
    let workspace = registry["commands"].as_array().expect("workspace commands").iter()
        .map(|row| row["id"].as_str().expect("workspace command name"))
        .filter(|name| !names.contains(name) && !matches!(*name, "mcp" | "dashboard") && !roots.contains(name))
        .collect::<Vec<_>>();
    writeln!(source, "const WORKSPACE_COMMANDS: &[&str] = &{workspace:?};").unwrap();
    write_workspace_help(&mut source, &registry);
    println!("cargo:rerun-if-changed=../../../📚️library/🏗️build/🚪️door/🔣️.json");
    let policy: Value = serde_json::from_str(include_str!("../../🚪️door/🔣️.json")).expect("parse build door policy");
    source.push_str("const BUILD_ALIASES: &[BuildAlias] = &[\n");
    for alias in policy["aliases"].as_array().expect("build door aliases") {
        let options = |key: &str| alias[key].as_array().expect("alias options").iter().map(text).collect::<Vec<_>>();
        let command = text(&alias["command"]);
        let operation = text(&alias["operation"]);
        assert!(names.contains(&operation.as_str()), "unknown alias operation {operation}");
        let path_operands = alias["launcherPathOperands"].as_bool().expect("alias path operand policy");
        writeln!(source, "BuildAlias {{ command: {command:?}, operation: {operation:?}, path_operands: {path_operands}, any_of: &{:?}, insert: &{:?} }},", options("launcherAnyOf"), options("insert")).unwrap();
    }
    source.push_str("];\n");
    source.push_str("pub(super) fn required_argument(command: &str) -> Option<&'static str> { match command {\n");
    for row in catalogue["operations"].as_array().expect("build operations") {
        let name = row["name"].as_str().expect("operation name");
        let synopsis = row["synopsis"].as_str().expect("operation synopsis");
        if let Some(operand) = synopsis.split_whitespace().nth(1).filter(|word| word.starts_with('<')) {
            writeln!(source, "{name:?} => Some({operand:?}),").unwrap();
        }
    }
    source.push_str("_ => None, } }\n");
    source.push_str("pub(super) fn closed_subcommands(command: &str) -> Option<&'static [&'static str]> { match command {\n");
    for name in policy["closedSubcommands"].as_array().expect("closed build operations").iter().map(text) {
        let operation = catalogue["operations"].as_array().unwrap().iter().find(|row| row["name"] == name)
            .expect("catalogued closed operation");
        let choices: Vec<_> = operation["subcommands"].as_array().expect("closed subcommands").iter()
            .map(|row| text(&row["name"])).collect();
        writeln!(source, "{name:?} => Some(&{choices:?}),").unwrap();
    }
    source.push_str("_ => None, } }\n");
    source.push_str("pub(super) fn native_graph_requests(operation: &str) -> &'static [&'static str] { match operation {\n");
    for route in routes.iter().filter(|row| !row.native_graph_requests.is_empty()) {
        writeln!(source, "{:?} => &{:?},", route.operation, route.native_graph_requests).unwrap();
    }
    source.push_str("_ => &[],\n} }\n");
    source.push_str("pub(super) fn query_route(operation: &str, subcommand: Option<&str>) -> bool { match (operation, subcommand) {\n");
    for operation in catalogue["operations"].as_array().expect("catalogue operations") {
        let name = text(&operation["name"]);
        let effect = |row: &Value| row["effect"].as_str().map(|effect| { assert!(matches!(effect, "query" | "command"), "invalid effect {effect} of {name}"); effect == "query" });
        let default = effect(operation).expect("declared operation effect");
        for sub in operation["subcommands"].as_array().into_iter().flatten() {
            if let Some(query) = effect(sub).filter(|query| *query != default) { writeln!(source, "({name:?}, Some({:?})) => {query},", text(&sub["name"])).unwrap(); }
        }
        writeln!(source, "({name:?}, _) => {default},").unwrap();
    }
    source.push_str("_ => false,\n} }\n");
    source.push_str("fn local_native_query(operation: &str, subcommand: Option<&str>) -> bool { match (operation, subcommand) {\n");
    for query in policy["localNativeQueries"].as_array().expect("local native queries") {
        let name = text(&query["operation"]);
        let verb = text(&query["subcommand"]);
        let operation = catalogue["operations"].as_array().unwrap().iter().find(|row| row["name"] == name)
            .expect("catalogued local query operation");
        let subcommand = operation["subcommands"].as_array().unwrap().iter().find(|row| row["name"] == verb)
            .expect("catalogued local query subcommand");
        assert_eq!(subcommand["effect"].as_str().or(operation["effect"].as_str()), Some("query"), "{name} {verb} must be a query");
        assert_eq!(subcommand["requires"].as_str().or(operation["requires"].as_str()), Some("none"), "{name} {verb} must be available without a store requirement");
        assert!(routes.iter().any(|route| route.operation == name && !route.native_handlers.is_empty()), "{name} must have a native handler");
        writeln!(source, "({name:?}, Some({verb:?})) => true,").unwrap();
    }
    source.push_str("_ => false,\n} }\n");
    source.push_str("fn native_handlers(operation: &str) -> &'static [NativeHandler] { match operation {\n");
    for route in routes.iter().filter(|row| !row.native_handlers.is_empty()) {
        write!(source, "{:?} => &[", route.operation).unwrap();
        for handler in &route.native_handlers {
            let (module, function) = handler.split_once("::").expect("native module and function");
            for identifier in [module, function] {
                assert!(identifier.starts_with(|c: char| c.is_ascii_lowercase())
                    && identifier.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_'), "invalid native handler {handler}");
            }
            write!(source, "NativeHandler {{ name: {handler:?}, run: super::{module}::{function} }},").unwrap();
        }
        source.push_str("],\n");
    }
    source.push_str("_ => &[],\n} }\n");
    fs::write(out.join("build-verbs.rs"), source).expect("emit native dispatch");
}

fn write_build_routes(out: &Path) {
    let catalogue = read("../../../📚️library/🏗️build/⚙️operations/🔣️catalog.json");
    let schema = read("../../../📚️library/🏗️build/⌨️command/🧭️selection/🧬️schema/🔣️.json");
    let policy = &schema["properties"];
    let graph = &policy["graph"]["const"];
    let contains = |items: &Value, id: &str| items.as_array().unwrap().iter().any(|item| item.as_str() == Some(id));
    let operations: Vec<_> = catalogue["operations"].as_array().unwrap().iter().map(|row| {
        let operation = row["name"].as_str().expect("operation name");
        let kernel = row["kernel"].as_str().expect("operation kernel");
        let module = policy["kernels"]["const"][kernel].as_str().expect("registered kernel module");
        let reads_graph = contains(&graph["kinds"], kernel) && !contains(&graph["freeVerbs"], operation);
        let memory_capped = reads_graph || contains(&policy["capped"]["const"]["kinds"], kernel);
        let native_handlers = row["nativeHandlers"].as_array().into_iter().flatten()
            .map(|handler| handler.as_str().expect("native handler name")).collect();
        let native_graph_requests = row["nativeGraphRequests"].as_array().into_iter().flatten().map(|request| request.as_str().expect("native graph request")).collect();
        let flags = &row["flags"];
        let subcommands = row["subcommands"].as_array().into_iter().flatten().map(|sub| Subcommand {
            name: sub["name"].as_str().expect("subcommand name"),
            flags: sub.get("flags").unwrap_or(flags),
        }).collect();
        let capability = |name: &str| row[name].as_bool().expect("declared operation capability");
        BuildRoute { operation, requires: row["requires"].as_str().expect("operation prerequisite"), tool_requirements: row.get("toolRequirements"), kernel, module, native_handlers, native_graph_requests, reads_graph, memory_capped, flags, subcommands,
            dry_run: capability("dryRun"), progress: capability("progress"), cancellable: capability("cancellable") }
    }).collect();
    write_native_dispatch(out, &operations, &catalogue);
    let routing = read("../../../📚️library/🏗️build/⌨️command/🧭️selection/🔣️.json");
    let global_flags = catalogue["flags"].as_array().expect("catalogue flags").iter()
        .filter(|flag| flag.get("operations").is_none()).map(|flag| flag["name"].as_str().expect("flag name")).collect();
    let mut bytes = serde_json::to_vec(&RouteInventory {version: 1, global_flags, examples: &routing["cases"], operations}).expect("encode build routes");
    bytes.push(b'\n');
    fs::write(out.join("build-routes.json"), bytes).expect("emit build routes");
}

pub(super) fn write(out: &Path) {
    write_build_routes(out);
    let inc_schema = read("../../../📚️library/🏗️build/📏️incremental/🧬️schema/🔣️.json");
    let con_schema = read("../../../📚️library/🏗️build/📏️incremental/🤝️concurrent/🧬️schema/🔣️.json");
    let phases = inc_schema["definitions"]["Policy"]["const"]["phases"].as_array().unwrap().iter().map(text).collect::<Vec<_>>();
    let limit = con_schema["definitions"]["Policy"]["const"]["maximumSessions"].as_u64().unwrap();
    fs::write(out.join("scenario-options.rs"), format!("const PHASES: &[&str] = &{phases:?};\nconst MAX_SESSIONS: u64 = {limit};")).unwrap();
    let incremental = read("../../../📚️library/🏗️build/📏️incremental/📋️scenarios/🔣️.json");
    let concurrent = read("../../../📚️library/🏗️build/📏️incremental/🤝️concurrent/🎬️workloads/🔣️.json");
    let workloads: Vec<Workload> = serde_json::from_value(concurrent["workloads"].clone()).expect("workload rows");
    fs::write(out.join("concurrency-list.json"), serde_json::to_string_pretty(&workloads).unwrap()).unwrap();
    for lang in ["en", "de"] {
        let heading = |catalogue: &Value, keys: [&str; 5]| keys.map(|key| text(&catalogue["labels"][key][lang]));
        let mut scenarios = vec![heading(&incremental, ["scenario", "area", "kind", "target", "title"])];
        for row in incremental["scenarios"].as_array().expect("scenarios") {
            scenarios.push([text(&row["id"]), text(&row["area"]), text(&row["kind"]), text(&row["target"]), text(&row["title"][lang])]);
        }
        let listing: Vec<_> = scenarios.iter().skip(1).map(|[id, area, kind, target, title]| ScenarioListingRow {
            id, area, kind, target, title,
        }).collect();
        fs::write(out.join(format!("incremental-list-{lang}.json")), serde_json::to_string_pretty(&listing).unwrap()).unwrap();
        let mut groups = vec![heading(&concurrent, ["workload", "criteria", "sessions", "group", "title"])];
        for (row, facts) in workloads.iter().zip(concurrent["workloads"].as_array().unwrap()) {
            let sessions = row.sessions.iter().map(|s| format!("{}[{}]", s.id, s.group)).collect::<Vec<_>>();
            groups.push([row.id.clone(), row.criteria.clone(), sessions.len().to_string(), sessions.join(" "), text(&facts["title"][lang])]);
        }
        fs::write(out.join(format!("incremental-list-{lang}.txt")), grid(scenarios, None)).unwrap();
        fs::write(out.join(format!("concurrency-list-{lang}.txt")), grid(groups, Some(2))).unwrap();
    }
}
