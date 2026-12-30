"""📖️ Splits the default tool: queries read with the registry's reading backend, execution keeps the default. Exact hunks, each applied once, nothing written when one no longer fits. Usage: python3 apply-reading.py [--check [--out DIRECTORY]]"""
import json, os, sys

ROOT = os.path.dirname(os.path.abspath(__file__))
while not os.path.exists(os.path.join(ROOT, "CLAUDE.md")):
    ROOT = os.path.dirname(ROOT)
MODULES = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"
BUILD = MODULES + "📚️library/🏗️build/"
BACKENDS = BUILD + "🔌️backends/"
OPERATIONS = BUILD + "⚙️operations/"
GRAPH = BUILD + "🕸️graph/"
RUNTIME = MODULES + "⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs"
LIB = GRAPH + "🦀️rust/🦀️.rs"
NATIVE = GRAPH + "🦀️rust/native_graph_output.rs"
QUERIES = BUILD + "🗂️queries/🦀️.rs"
DASHBOARD = MODULES + "🎛️dashboard/🌀️daemon/✉️ipc/🦀️.rs"
REGISTRY = BACKENDS + "📋️registry/🔣️.json"
SCHEMA = BACKENDS + "🧬️schema/🔣️.json"
INVOCATION = BUILD + "🧭️invocation/🟦️.ts"
CHILD = BUILD + "📥️caller/📤️child/🟦️.ts"
TEXTS = BUILD + "📖️texts/🔣️.json"
CATALOG = OPERATIONS + "🔣️catalog.json"
CATALOG_RUNTIME = OPERATIONS + "🗜️runtime/🔣️.json"
HELP = [CATALOG, OPERATIONS + "📖️help/🗜️runtime/🔣️.json", OPERATIONS + "🧪️tests/🧫️fixtures/📖️help/🔣️.json"]
SURFACE = MODULES + "🔌️mcp/🖼️assets/🏗️build-surface.json"
SERVER = MODULES + "🔌️mcp/🗄️repository/🦀️.rs"
CASES = BACKENDS + "🧪️tests/🧫️fixtures/🧭️operation-tool/🔣️.json"
RUST_TEST = GRAPH + "🧪️tests/🧭️operation-tool/🦀️.rs"
HUNKS = []


def hunk(path, old, new, count=1):
    HUNKS.append((path, old, new, count))


hunk(REGISTRY, '"kind": "in-house",\n', '"kind": "in-house",\n   "reading": true,\n')
hunk(SCHEMA, '"default": { "type": "boolean" },', '"default": { "type": "boolean" },\n        "reading": { "type": "boolean" },')
hunk(BACKENDS + "🟦️.ts", "default?:boolean;module:string;", "default?:boolean;reading?:boolean;module:string;")
hunk(BACKENDS + "🟦️.ts", """/** 🧾️ The ids as a help-text alternation""", """/** 📖️ The backend a query reads with when nothing selects one: the registry row marked as reading. */
export function buildBackendReadingIdV1():BuildBackendIdV1{return rows.find(row=>row.reading===true)!.id;}
/** 🧾️ The ids as a help-text alternation""")
ONE_DEFAULT = ' if(rows.filter(row=>row.default===true).length!==1)throw refuseBuildV1("invalid","backends.exactly-one-default-build-backend-required");\n'
hunk(BACKENDS + "📜️registry/🟦️.ts", ONE_DEFAULT, ONE_DEFAULT + ' if(rows.filter(row=>row.reading===true).length!==1)throw refuseBuildV1("invalid","backends.exactly-one-reading-build-backend-required");\n')

MESSAGES = {
    "backends.exactly-one-reading-build-backend-required": {
        "en": "Exactly one reading build backend required",
        "de": "Genau ein lesendes Build-Backend erforderlich",
    },
    "command.read-needs-planner.inputs": {
        "en": "`repo {command}` reads with `{tool}`, and its native reader did not answer (no sealed generation it can read, or a form it does not take, such as --json or --file). Nothing was planned. `repo graph --graph-policy=fresh` seals a generation to read; `repo --tool={tool} {command}` plans with TypeScript on purpose.",
        "de": "`repo {command}` liest mit `{tool}`, und dessen nativer Leser hat nicht geantwortet (keine lesbare versiegelte Generation oder eine Form, die er nicht annimmt, etwa --json oder --file). Es wurde nichts geplant. `repo graph --graph-policy=fresh` versiegelt eine lesbare Generation; `repo --tool={tool} {command}` plant absichtlich mit TypeScript.",
    },
    "command.read-needs-planner.fresh": {
        "en": "`repo {command}` asks for a fresh graph in a form the native producer does not take. Nothing was planned. Read the sealed generation with --graph-policy=current, or plan with TypeScript on purpose: `repo --tool={tool} {command}`.",
        "de": "`repo {command}` verlangt einen frischen Graphen in einer Form, die der native Erzeuger nicht annimmt. Es wurde nichts geplant. Lies die versiegelte Generation mit --graph-policy=current oder plane absichtlich mit TypeScript: `repo --tool={tool} {command}`.",
    },
    "command.read-needs-planner.selection": {
        "en": "`repo {command}` asks about selected projects, which only a planner answers without a graph policy. Nothing was planned. Add --graph-policy=current to read the sealed generation, or plan with TypeScript on purpose: `repo --tool={tool} {command}`.",
        "de": "`repo {command}` fragt nach ausgewählten Projekten, die ohne Graph-Richtlinie nur ein Planer beantwortet. Es wurde nichts geplant. Mit --graph-policy=current wird die versiegelte Generation gelesen; absichtlich mit TypeScript planen: `repo --tool={tool} {command}`.",
    },
}
ANCHOR = '    "backends.unique-build-backend-ids-required": {'
hunk(TEXTS, ANCHOR, "".join('    %s: {\n      "en": %s,\n      "de": %s\n    },\n' % tuple(json.dumps(value, ensure_ascii=False) for value in (key, text["en"], text["de"])) for key, text in MESSAGES.items()) + ANCHOR)

hunk(INVOCATION, 'import {buildBackendDefaultIdV1} from "../🔌️backends/🟦️.ts";\n', 'import {buildBackendDefaultIdV1} from "../🔌️backends/🟦️.ts";\nimport {buildBackendReadingIdV1} from "../🔌️backends/🟦️.ts";\nimport catalogue from "../⚙️operations/🔣️catalog.json" with {type:"json"};\n')
hunk(INVOCATION, """/** 🛠️ Selects a configured implementation without consuming""", """/** 🎚️ The tool of an operation when neither `--tool` nor `SEMIO_BUILD_TOOL` names one: a query reads, everything else executes. */
export function buildOperationToolV1(operation:string|undefined):string{
  return (catalogue.operations as readonly Readonly<{name:string;effect:string}>[]).some(row=>row.name===operation&&row.effect==="query")?buildBackendReadingIdV1():buildBackendDefaultIdV1();
}

/** 🚫️ Refuses a read that named no tool and that only a planner could answer: a planner never runs unasked. */
export function requireServedReadV1(typed:readonly string[],selected:readonly string[],graphPolicy:"fresh"|"current"|undefined,environment:NodeJS.ProcessEnv):void{
  const command=selected[0];
  if(environment.SEMIO_BUILD_TOOL!==undefined||namedBuildToolV1(typed)!==undefined||environment.SEMIO_BUILD_REUSE_GRAPH==="true"||environment.SEMIO_BUILD_GRAPH_VERIFY==="1"||command!=="inputs"&&command!=="graph"&&command!=="show")return;
  const reason=command==="inputs"?"inputs":graphPolicy==="fresh"?"fresh":graphPolicy!=="current"&&buildInvocationGraphSelectionV1(selected).kind!=="all"?"selection":undefined;
  if(reason)throw refuseBuildV1("usage",`command.read-needs-planner.${reason}`,{command:selected.join(" "),tool:buildBackendReadingIdV1()});
}

/** 🛠️ Selects a configured implementation without consuming""")
hunk(INVOCATION, "  let tool=environment.SEMIO_BUILD_TOOL??buildBackendDefaultIdV1(),workers=environment.SEMIO_BUILD_WORKERS;\n", "  let tool=environment.SEMIO_BUILD_TOOL,workers=environment.SEMIO_BUILD_WORKERS;\n")
hunk(INVOCATION, """  if(args[0]==="fleet"&&args[1]==="run"){
    requireBuildBackendIdV1(tool);""", """  if(args[0]==="fleet"&&args[1]==="run"){
    tool??=buildBackendDefaultIdV1();
    requireBuildBackendIdV1(tool);""")
hunk(INVOCATION, """  requireBuildBackendIdV1(tool);
  readWorkerSwitchV1(workers);
  return {tool,args:buildOperationArgumentsV1(selected),""", """  const operation=buildOperationArgumentsV1(selected);
  tool??=buildOperationToolV1(operation[0]);
  requireBuildBackendIdV1(tool);
  readWorkerSwitchV1(workers);
  return {tool,args:operation,""")
hunk(CHILD, """  const {createNativeBuildCallerCapabilitiesV1,readBuildAuthoringCapabilitiesV1}=await import("../🟦️.ts");
""", """  if(authored===undefined){const{requireServedReadV1}=await import("../../🧭️invocation/🟦️.ts");requireServedReadV1(args,resolved.args,selected.graphPolicy,environment);}
  const {createNativeBuildCallerCapabilitiesV1,readBuildAuthoringCapabilitiesV1}=await import("../🟦️.ts");
""")
hunk(BUILD + "🧭️invocation/🏃️run/🟦️.ts", 'buildOperationRequiresV1(command)==="dependencies"', 'buildOperationRequiresV1(command,request.tool)==="dependencies"')

hunk(LIB, """/// 🔌️ Reads the authored registry of build backends, the only place that lists them.""", """/// 📖️ Returns the authored backend a query reads with when no tool is named.
pub fn registered_reading_tool() -> &'static str {
    build_backend_registry()["backends"].as_array().and_then(|rows| rows.iter().find(|row| row["reading"]==true))
        .and_then(|row| row["id"].as_str()).expect("authored reading build backend")
}

/// 🔎️ Whether the operation catalogue declares this operation a query.
pub fn is_query_operation(operation: &str) -> bool {
    static CATALOGUE: OnceLock<serde_json::Value> = OnceLock::new();
    CATALOGUE.get_or_init(|| serde_json::from_str(include_str!("../../⚙️operations/🔣️catalog.json")).expect("neutral operation catalogue"))["operations"]
        .as_array().is_some_and(|rows| rows.iter().any(|row| row["name"] == operation && row["effect"] == "query"))
}

/// 🧭️ The operation word of a Repo command line, past the global options that precede it.
pub fn operation_word(args: &[String]) -> Option<&str> {
    let mut words = args.iter().map(String::as_str);
    while let Some(word) = words.next() {
        if word == "--" { return None; }
        if matches!(word, "--tool" | "--workers" | "--graph-policy" | "--language") { words.next(); }
        else if !word.starts_with('-') { return Some(word); }
    }
    None
}

/// 🎚️ The tool of an operation when neither `--tool` nor `SEMIO_BUILD_TOOL` names one: a query reads, everything else executes.
pub fn registered_tool_for(operation: Option<&str>) -> &'static str {
    if operation.is_some_and(is_query_operation) { registered_reading_tool() } else { registered_default_tool() }
}

/// 🔌️ Reads the authored registry of build backends, the only place that lists them.""")
hunk(LIB, '#[path = "native_graph_output.rs"]', '#[cfg(test)]\n#[path = "../🧪️tests/🧭️operation-tool/🦀️.rs"]\nmod operation_tool;\n#[path = "native_graph_output.rs"]')
hunk(NATIVE, "use crate::{public_catalogue, registered_default_tool};", "use crate::{public_catalogue, registered_reading_tool};")
hunk(NATIVE, "public_catalogue::seals_first(args, environment, registered_default_tool())", "public_catalogue::seals_first(args, environment, registered_reading_tool())")

for head, call in (
    ("use semio_framework_repo_library_build_graph::{registered_default_tool};", "Request::parse(args, &env, registered_default_tool())"),
    ("use semio_framework_repo_library_build_graph::{projection::current,registered_default_tool};", "current::requested(args, &env, registered_default_tool())"),
    ("use semio_framework_repo_library_build_graph::{public_catalogue::Query, registered_default_tool};", "Query::parse(args, &env, registered_default_tool())"),
    ("use semio_framework_repo_library_build_graph::{public_catalogue::PinnedQuery, registered_default_tool};", "PinnedQuery::parse(args,&env,registered_default_tool())"),
):
    hunk(RUNTIME, head, head.replace("registered_default_tool", "registered_reading_tool"))
    hunk(RUNTIME, "            " + call + "\n", "            " + call.replace("registered_default_tool", "registered_reading_tool") + "\n")

hunk(QUERIES, "let sole_reader = query.is_some() || project.is_some() || (task.is_none() && file.is_none());", "let sole_reader = query.is_some() || project.is_some() || task.is_some() || file.is_none();")

hunk(DASHBOARD, """            Some(tool) => tool.to_string(),
            None => { if default.is_none()""", """            Some(tool) => tool.to_string(),
            None if command.reads(root) => build_authority::registered_reading_tool().to_string(),
            None => { if default.is_none()""")
hunk(DASHBOARD, """    /// 🧷️ Identifies the direct Repo executable path""", """    /// 📖️ Whether this Repo launch is a query, which reads with the reading backend when none is named.
    pub fn reads(&self, root: &Path) -> bool {
        self.build_offset(root).and_then(|offset| build_authority::operation_word(&self.args[offset..])).is_some_and(build_authority::is_query_operation)
    }

    /// 🧷️ Identifies the direct Repo executable path""")
hunk(DASHBOARD, """#[cfg(test)]
#[test]
fn missing_workspace_build_policy_is_contextual_in_both_languages() {""", """#[cfg(test)]
#[test]
fn a_query_binds_the_reading_tool_without_reading_the_build_policy() {
    let root = std::env::temp_dir().canonicalize().unwrap();
    let mut command = SessionCommand { cmd: "repo".into(), args: vec!["show".into(), "projects".into()], ..SessionCommand::default() };
    bind_build_tools(&root, None, std::iter::once(&mut command)).unwrap();
    assert!(command.env.iter().any(|(name, value)| name == BUILD_TOOL_ENVIRONMENT && value == build_authority::registered_reading_tool()));
}

#[cfg(test)]
#[test]
fn missing_workspace_build_policy_is_contextual_in_both_languages() {""")

hunk(SURFACE, "otherwise the default of the build policy.", "otherwise queries (graph, show, inputs) read with semio and execution runs with the default of the build policy.")
hunk(SURFACE, "sonst der Standard der Build-Richtlinie.", "sonst liest semio die Abfragen (graph, show, inputs), und die Ausführung übernimmt der Standard der Build-Richtlinie.")
hunk(SERVER, "The build policy chooses the default build tool; select", "The build policy chooses the default build tool for execution and queries (graph, show, inputs) read with semio; select")
hunk(SERVER, "Die Build-Richtlinie wählt das Standardwerkzeug;", "Die Build-Richtlinie wählt das Standardwerkzeug für die Ausführung, Abfragen (graph, show, inputs) liest semio;")

SENTENCES = (
    ("then the policy default (nx).", "then by operation: queries read with semio, everything else runs with nx, the policy default."),
    ("dann der Standard der Richtlinie (nx).", "dann je nach Operation: Abfragen liest semio, alles andere führt nx aus, der Standard der Richtlinie."),
)


def row(args, tool, environment=None):
    return {"args": args.split(" "), "environment": environment or {}, "tool": tool}


def read(args, reason, environment=None):
    return {"args": args.split(" "), "environment": environment or {}, "refusal": reason}


FIXTURE = {
    "cases": [
        row("graph", "semio"), row("show projects --json", "semio"), row("inputs app:build", "semio"), row("leases", "semio"),
        row("run app:build", "nx"), row("run-many -t test", "nx"), row("affected -t test", "nx"), row("exec -- ls", "nx"), row("fleet run doctor", "nx"),
        row("--tool=nx graph", "nx"), row("show projects --tool bazel", "bazel"), row("--tool=semio run app:build", "semio"),
        row("graph", "nx", {"SEMIO_BUILD_TOOL": "nx"}), row("run app:build", "bazel", {"SEMIO_BUILD_TOOL": "bazel"}),
        row("--tool=nx inputs app:build", "nx", {"SEMIO_BUILD_TOOL": "semio"}), row("exec -- ls --tool=semio", "nx"),
    ],
    "reads": [
        read("inputs app:build", "inputs"), read("inputs app:build --tool=semio", None), read("inputs app:build", None, {"SEMIO_BUILD_TOOL": "semio"}),
        read("graph", None), read("show projects", None), read("show project app --graph-policy=current", None), read("run app:build", None),
        read("graph --graph-policy=fresh", "fresh"), read("show project app", "selection"), read("show targets app", "selection"),
    ],
}

RUST = '''//! 🧭️ The tool each operation gets when none is named, on the shared cases and against the raw registry.

use serde_json::Value;

#[test]
fn every_operation_gets_the_tool_of_the_shared_cases() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🔌️backends/🧪️tests/🧫️fixtures/🧭️operation-tool/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let args: Vec<String> = serde_json::from_value(case["args"].clone()).unwrap();
        let head: Vec<&str> = args.iter().map(String::as_str).take_while(|word| *word != "--").collect();
        let named = head.iter().enumerate().rev().find_map(|(index, word)| word.strip_prefix("--tool=")
            .or_else(|| (*word == "--tool").then(|| head.get(index + 1).copied()).flatten()));
        let tool = named.or_else(|| case["environment"]["SEMIO_BUILD_TOOL"].as_str())
            .unwrap_or_else(|| crate::registered_tool_for(crate::operation_word(&args)));
        assert_eq!(Some(tool), case["tool"].as_str(), "{case}");
    }
}

#[test]
fn one_reading_backend_is_registered_and_the_native_inputs_reader_takes_it() {
    let registry: Value = serde_json::from_str(include_str!("../../../🔌️backends/📋️registry/🔣️.json")).unwrap();
    let reading: Vec<&Value> = registry["backends"].as_array().unwrap().iter().filter(|row| row["reading"] == true).collect();
    assert_eq!(reading.len(), 1);
    assert_eq!(reading[0]["id"], crate::registered_reading_tool());
    let wire: Value = serde_json::from_str(include_str!("../../🕰️generations/📖️documents/📡️worker/🔣️.json")).unwrap();
    assert_eq!(wire["definitions"]["Ingress"]["const"]["inputsBackend"], crate::registered_reading_tool());
    let args = ["inputs".to_string(), "app:build".to_string()];
    let asked = |tool| crate::projection::current::requested(&args, &|_| None, tool).and_then(|request| request.task);
    assert_eq!(asked(crate::registered_reading_tool()), Some("app:build"));
    assert_eq!(asked(crate::registered_default_tool()), None);
}
'''

BACKEND_TEST = '''
import {createRequire} from "node:module";
import operationTools from "./🧫️fixtures/🧭️operation-tool/🔣️.json" with {type:"json"};
import {parseBuildInvocationV1,requireServedReadV1} from "../../🧭️invocation/🟦️.ts";

test("the tool of every operation follows the shared cases, restated from the raw registry and catalogue with yargs-parser",()=>{
 const parse=createRequire(import.meta.url)("yargs-parser"),marked=(key:"default"|"reading")=>(registry.backends as readonly Record<string,unknown>[]).find(row=>row[key]===true)!.id;
 for(const item of operationTools.cases){
  const boundary=item.args.indexOf("--"),words=parse(item.args.slice(0,boundary<0?undefined:boundary),{string:["tool"],boolean:["json"]}),query=(catalog as any).operations.some((row:any)=>row.name===words._[0]&&row.effect==="query");
  expect(words.tool??(item.environment as NodeJS.ProcessEnv).SEMIO_BUILD_TOOL??marked(query?"reading":"default"),item.args.join(" ")).toBe(item.tool);
  expect(parseBuildInvocationV1(item.args,item.environment as NodeJS.ProcessEnv).tool,item.args.join(" ")).toBe(item.tool);
 }
});

test("a read that named no tool is refused where only a planner could answer it",()=>{
 for(const item of operationTools.reads){
  const environment=item.environment as NodeJS.ProcessEnv,selected=parseBuildInvocationV1(item.args,environment),serve=()=>requireServedReadV1(item.args,selected.args,selected.graphPolicy,environment);
  if(item.refusal===null)expect(serve,item.args.join(" ")).not.toThrow();else expect(serve,item.args.join(" ")).toThrow();
 }
});

test("the registry names exactly one reading backend",()=>{
 expect(()=>readBackendRegistryV1(mutated(copy=>{copy.backends[0].reading=true;}))).toThrow();
 expect(()=>readBackendRegistryV1(mutated(copy=>{delete copy.backends[2].reading;}))).toThrow();
});
'''


def requirements(text):
    """📖️ Lets graph and show need no dependencies under the reading tool, like inputs."""
    for name in ("graph", "show"):
        start = text.index('"name": "%s",\n      "effect": "query"' % name)
        anchor = '"requires": "dependencies",'
        end = text.index(anchor, start) + len(anchor)
        added = '\n      "toolRequirements": { "semio": "none" },'
        if not text.startswith(added, end):
            text = text[:end] + added + text[end:]
    return text


def main():
    arguments = sys.argv[1:]
    check = "--check" in arguments
    out = arguments[arguments.index("--out") + 1] if "--out" in arguments else None
    texts, originals, problems = {}, {}, []

    def load(path):
        if path not in texts:
            with open(os.path.join(ROOT, path), encoding="utf-8", newline="") as handle:
                texts[path] = originals[path] = handle.read()
        return texts[path]

    for path, old, new, count in HUNKS:
        text = load(path)
        if new in text:
            continue
        if text.count(old) != count:
            problems.append(f"{path}: expected {count} of {old[:90]!r}, found {text.count(old)}")
            continue
        texts[path] = text.replace(old, new)
    for path in HELP:
        for old, new in SENTENCES:
            text = load(path)
            if old not in text and new not in text:
                problems.append(f"{path}: neither wording of {old!r}")
            texts[path] = text.replace(old, new)
    test_path = BACKENDS + "🧪️tests/🟦️.ts"
    if BACKEND_TEST not in load(test_path):
        texts[test_path] += BACKEND_TEST
    try:
        texts[CATALOG] = requirements(load(CATALOG))
        load(CATALOG_RUNTIME)
        texts[CATALOG_RUNTIME] = json.dumps(json.loads(texts[CATALOG]), ensure_ascii=False, separators=(",", ":")) + "\n"
    except ValueError as error:
        problems.append(f"{CATALOG}: {error}")
    for path, content in ((CASES, json.dumps(FIXTURE, ensure_ascii=False, indent=1) + "\n"), (RUST_TEST, RUST)):
        texts[path] = content
        originals[path] = None
        if os.path.exists(os.path.join(ROOT, path)):
            with open(os.path.join(ROOT, path), encoding="utf-8", newline="") as handle:
                originals[path] = handle.read()
            if originals[path] != content:
                problems.append(f"{path}: exists with other content")
    for path, text in texts.items():
        if len(os.path.join(ROOT, path)) > 256:
            problems.append(f"{path}: longer than 256 characters")
        if path.endswith(".json"):
            try:
                json.loads(text)
            except ValueError as error:
                problems.append(f"{path}: {error}")
    for problem in problems:
        print(problem)
    if problems:
        sys.exit(1)
    for path, text in texts.items():
        if originals[path] == text:
            continue
        print(("would change " if check else "changed ") + path)
        target = os.path.join(out, path) if check and out else None if check else os.path.join(ROOT, path)
        if target:
            os.makedirs(os.path.dirname(target), exist_ok=True)
            with open(target, "w", encoding="utf-8", newline="") as handle:
                handle.write(text)


main()
