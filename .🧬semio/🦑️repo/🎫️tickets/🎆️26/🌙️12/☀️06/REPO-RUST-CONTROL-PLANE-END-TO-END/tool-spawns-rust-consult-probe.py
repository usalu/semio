"""🧪 Compile the exact consultation and renderer with the existing ordered scanner capture."""
from pathlib import Path
import ast
import collections
import json
import os
import re
import shlex
import sqlite3
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
capture_path = generated / "tool-spawns-capture-result.json"
law = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🧰️direct-tool-spawn/🦀️.rs").resolve()
if not capture_path.exists():
    subprocess.run(["repo", "tools", "exec", "--light", "bun", "--",
                    ticket / "tool-spawns-capture.ts"], check=True)
capture = json.loads(capture_path.read_bytes())
fixture = json.loads((ticket / "tool-spawns-capture.json").read_bytes())
modes = json.loads((ticket / "tool-spawns-report-modes.json").read_bytes())
registry_path = Path("🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json")
registry = json.loads(registry_path.read_bytes())
tools = {row["id"]: row for row in registry["tools"]}

def matching(pattern, path):
    """🔍 Interpret the wildcard vocabulary in the authored registry's path policy."""
    cursor = 0
    pieces = []
    while cursor < len(pattern):
        if pattern.startswith("**/", cursor):
            pieces.append("(?:[^\\n\\r\\u2028\\u2029]*/)?")
            cursor += 3
        elif pattern.startswith("**", cursor):
            pieces.append("[^\\n\\r\\u2028\\u2029]*")
            cursor += 2
        elif pattern[cursor] == "*":
            pieces.append("[^/]*")
            cursor += 1
        else:
            pieces.append(re.escape(pattern[cursor]))
            cursor += 1
    return re.fullmatch("".join(pieces), path) is not None

registered = capture["registered"]
lookup = {}
for observation in registered["scan"]["sites"] + registered["scan"]["calls"]:
    tool, path = observation["tool"], observation["path"]
    entry = tools.get(tool)
    if entry is None:
        continue
    allowed = [*entry["allowedCallers"], *registry.get("testCallers", [])]
    raw_paths = [*entry["adapterScope"], "🧰️framework/🔨️modules/🏃️process/🧰️tools/**"]
    lookup[tool + "\0" + path] = [
        path in [entry["adapter"], entry["provision"].get("installer")]
        or any(matching(pattern, path) for pattern in raw_paths),
        any(matching(pattern, path) for pattern in allowed),
    ]
db = sqlite3.connect(":memory:")
for row in modes:
    args = set(row["args"])
    actual = db.execute(
        "select case when ? and not ? then 0 when ? or ? or (? and ?) then 1 else 0 end",
        ("--report" in args, "--json" in args, row["directFinding"], row["rawProblem"],
         "--strict" in args, row["stale"]),
    ).fetchone()[0]
    assert actual == row["status"], row["id"]

raw = capture["raw"]["laws"][0]
expected = {
    "scanned": registered["scan"]["scanned"], "offenders": registered["summary"],
    "findings": registered["verdict"]["findings"], "stale": registered["verdict"]["stale"],
    "rawProcessSpawn": {"scanned": 5, "sites": len(raw["rows"]),
        "dispositions": dict(collections.Counter(row["disposition"] for row in raw["rows"])),
        "findings": raw["findings"], "problems": [], "stale": raw["stale"]},
}
ecma = json.loads((ticket / "tool-spawns-ecma.json").read_bytes())
shell = json.loads((ticket / "tool-spawns-shell.json").read_bytes())
rust = json.loads((ticket / "tool-spawns-rust.json").read_bytes())
python = json.loads((ticket / "tool-spawns-python.json").read_bytes())
go = json.loads((ticket / "tool-spawns-go.json").read_bytes())
command_owners = {command: row["id"] for row in registry["tools"] for command in row["commands"]}
parsed_lines = 0
for row, expected_shell in zip(shell, capture["shell"], strict=True):
    assert row["id"] == expected_shell["id"]
    for number in row.get("shellOracleLines", []):
        parser = shlex.shlex(row["text"].splitlines()[number - 1], posix=True, punctuation_chars=";&|")
        parser.whitespace_split = True
        words = list(parser)
        first = 0
        actual = []
        for end, token in enumerate([*words, ";"]):
            if token not in {";", "&&", "||", "|"}:
                continue
            command = words[first:end]
            first = end + 1
            if command and command[0] == "env":
                command = command[1:]
                while command and re.fullmatch(r"[a-zA-Z_][a-zA-Z_0-9]*=.*", command[0]):
                    command = command[1:]
            elif command[:2] == ["nice", "-n"]:
                command = command[3:]
            if command:
                tool = command_owners.get(Path(command[0]).name)
                if tool is not None:
                    actual.append(tool)
        expected_tools = [site["tool"] for site in expected_shell["sites"] if site["line"] == number]
        assert actual == expected_tools, (row["id"], number, actual, expected_tools)
        parsed_lines += 1
print(f"{parsed_lines} shell fixture lines matched the independent Python shlex parser", flush=True)
def qualified(node):
    """🔗 Read the syntactic name of a Python call without executing it."""
    if isinstance(node, ast.Name):
        return node.id
    if isinstance(node, ast.Attribute):
        return qualified(node.value) + "." + node.attr
    return ""

def authored_python_argument(node):
    """🧩 Locate a positional command expression of one supported syntax shape."""
    if not node.args:
        return None
    argument = node.args[0]
    if isinstance(argument, ast.Dict):
        return next((value for key, value in zip(argument.keys, argument.values, strict=True)
                     if isinstance(key, ast.Name) and key.id == "cmd" and isinstance(value, ast.List)), None)
    return argument

checked_python_sites = 0
for row, expected_python in zip(python, capture["python"], strict=True):
    assert row["id"] == expected_python["id"]
    tree = ast.parse(row["text"], filename=row["path"])
    calls = {}
    for node in ast.walk(tree):
        if isinstance(node, ast.Call):
            name = ".".join(qualified(node.func).split(".")[-2:])
            calls[(node.lineno, name)] = authored_python_argument(node)
    for site in expected_python["sites"]:
        argument = calls[(site["line"], site["callee"])]
        if isinstance(argument, ast.Constant):
            assert isinstance(argument.value, str) and site["form"] == "shell", site
        else:
            assert isinstance(argument, ast.List) and argument.elts and isinstance(argument.elts[0], ast.Constant), site
            command = argument.elts[0].value
            assert isinstance(command, str), site
            name = command.replace(chr(92), "/").rsplit("/", 1)[-1]
            if name.rsplit(".", 1)[-1].lower() in {"exe", "cmd", "bat"}:
                name = name.rsplit(".", 1)[0]
            if name in registry["scan"]["shellWrappers"]:
                assert site["form"] == "shell", site
            else:
                assert site["form"] == "spawn", site
                wanted = command_owners[name]
                if name in {"bun", "node", "deno"} and len(argument.elts) > 1 and isinstance(argument.elts[1], ast.Constant) and argument.elts[1].value == "repo":
                    source_of_array = ast.get_source_segment(row["text"], argument)
                    if source_of_array[1:2] in {"'", '"'}:
                        wanted = "repo"
                assert site["tool"] == wanted, (site, wanted)
        checked_python_sites += 1
print(f"{checked_python_sites} Python subprocess sites matched the independent AST oracle", flush=True)

manifests = json.loads((ticket / "tool-spawns-manifests.json").read_bytes())

def manifest_oracle(row):
    name = row["path"].split("/")[-1]
    if name not in ("package.json", "📋️project.json"):
        return []
    def ordered(pairs):
        values = dict(pairs)
        indexes = sorted(int(key) for key in values
                         if key.isascii() and key.isdecimal() and str(int(key)) == key
                         and int(key) < 2**32 - 1)
        return {key: values[key] for key in [*(str(index) for index in indexes),
                 *(key for key in values if key not in {str(index) for index in indexes})]}
    try:
        root = json.loads(row["text"], object_pairs_hook=ordered)
    except json.JSONDecodeError:
        return []
    def visit(value, key="", scripts=False):
        if isinstance(value, dict):
            for member, child in value.items():
                yield from visit(child, member, scripts or member == "scripts")
        elif isinstance(value, list):
            for child in value:
                yield from visit(child, key, scripts)
        elif isinstance(value, str) and (scripts if name == "package.json" else key in ("command", "commands")):
            lexer = shlex.shlex(value, posix=True, punctuation_chars="|&")
            lexer.whitespace_split = True
            groups = [[]]
            for token in lexer:
                if token in {"|", "||", "&&"}:
                    groups.append([])
                else:
                    groups[-1].append(token)
            for group in groups:
                if group and group[0] == "env":
                    group = [part for part in group[1:] if "=" not in part]
                command = group[0] if group else ""
                if command not in {"bun", "cargo", "git", "node", "python"}:
                    continue
                words = value.split()
                tool = ("repo" if command in {"bun", "node"} and words[1:2] == ["repo"]
                        else command)
                yield dict(path=row["path"], line=0, callee=key, form="declared", tool=tool,
                           argument=value.encode("utf-16-le")[:160].decode("utf-16-le"),
                           scope="test" if "/tests/" in row["path"] else "prod")
    return list(visit(root))

for row, expected_manifest in zip(manifests, capture["manifests"], strict=True):
    assert manifest_oracle(row) == expected_manifest["sites"], row["id"]
print(f"{len(manifests)} manifest documents matched the independent JSON and shlex parsers", flush=True)

raw_policy_fixture = json.loads((law.parent.parent / "🚷️raw-process-spawn" / "🧪️tests" / "🧫️fixtures" / "🔣️.json").read_bytes())
raw_rust = [
    dict(case, sites=row["sites"]) for case, row in zip(raw_policy_fixture["scanCases"], capture["raw"]["scans"], strict=True)
    if case["path"].endswith(".rs")
]
raw_rust.extend(dict(case, sites=row["sites"]) for case, row in zip(
    json.loads((ticket / "tool-spawns-raw-rust.json").read_bytes()), capture["raw"]["rust"], strict=True))
raw_go = [
    dict(case, sites=row["sites"]) for case, row in zip(raw_policy_fixture["scanCases"], capture["raw"]["scans"], strict=True)
    if case["path"].endswith(".go")
]
raw_go.extend(dict(case, sites=row["sites"]) for case, row in zip(
    json.loads((ticket / "tool-spawns-raw-go.json").read_bytes()), capture["raw"]["go"], strict=True))
raw_python = [
    dict(case, sites=row["sites"]) for case, row in zip(raw_policy_fixture["scanCases"], capture["raw"]["scans"], strict=True)
    if case["path"].endswith(".py")
]
raw_python.extend(dict(case, sites=row["sites"]) for case, row in zip(
    json.loads((ticket / "tool-spawns-raw-python.json").read_bytes()), capture["raw"]["python"], strict=True))
raw_ecma = [
    dict(case, sites=row["sites"]) for case, row in zip(raw_policy_fixture["scanCases"], capture["raw"]["scans"], strict=True)
    if case["path"].endswith(".ts")
]
raw_ecma.extend(dict(case, sites=row["sites"]) for case, row in zip(
    json.loads((ticket / "tool-spawns-raw-ecma.json").read_bytes()), capture["raw"]["ecma"], strict=True))
raw_cases = []
for case, captured in zip(raw_policy_fixture["lawCases"], capture["raw"]["laws"], strict=True):
    config = raw_policy_fixture["law"] | {key: case[key] for key in ("roots", "interfaces", "exceptions") if key in case}
    config.setdefault("exceptions", [])
    raw_cases.append(dict(config=config, capture=captured, files=case["files"]))

data = dict(scan=registered["scan"], ledger=fixture["testLedger"], access=lookup, raw=raw, modes=modes,
             raw_registry=raw_policy_fixture["registry"], raw_cases=raw_cases, raw_rust=raw_rust, raw_go=raw_go, raw_python=raw_python, raw_ecma=raw_ecma,
             raw_config=raw_policy_fixture["law"] | {"exceptions": []},
             registry_evidence=json.loads((ticket / "tool-spawns-registry-evidence.json").read_bytes()),
             registry_expected=capture["registryEvidence"], combined_readonly=capture["combinedReadOnly"],
            ecma=ecma, ecma_expected=capture["ecma"],
            shell=shell, shell_expected=capture["shell"],
            rust=rust, rust_expected=capture["rust"],
            python=python, python_expected=capture["python"],
            go=go, go_expected=capture["go"],
             manifests=manifests, manifest_expected=capture["manifests"],
             mixed=fixture["sourceFiles"],
             ecma_extra=json.loads((ticket / "tool-spawns-ecma-extra.json").read_bytes()),
             ecma_extra_expected=capture["ecmaExtras"],
            registry_paths=capture["registry"], expected=json.dumps(expected, ensure_ascii=False, indent=1) + "\n")
tokenizer = Path("🧰️framework/🔨️modules/📚️compiler/📖️syntax/🟨️ecma/🌳️program/🦀️.rs").resolve()
rust_tokens = Path("🧰️framework/🔨️modules/📚️compiler/📖️syntax/🦀️rust/🧬️tokens/🦀️.rs").resolve()
framework = Path("🧰️framework/🔨️modules")
pin = (framework / "🏃️process/🧰️tools/📌️pin/🦀️.rs").resolve()
entry = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🚪️entrypoint/tool_spawns.rs").resolve()
harness = (
    'mod entrypoint { #[path = ' + json.dumps(str(entry), ensure_ascii=False) + ']\nmod tool_spawns;\n'
    'pub fn consult(root: &std::path::Path) -> Option<i32> { tool_spawns::run(tool_spawns::Options::read_only(&["--report".to_owned()])?, Some(root), "en", &[]) } }\n'

    '#[path = ' + json.dumps(str(pin), ensure_ascii=False) + ']\nmod pin;\n'

    '#[path = ' + json.dumps(str(rust_tokens), ensure_ascii=False) + ']\npub mod tokens;\n'
    'extern crate self as semio_framework_rust_syntax;\n'
    '#[path = ' + json.dumps(str(tokenizer), ensure_ascii=False) + ']\npub mod program;\n'
    'extern crate self as semio_framework_ecma_syntax;\n'
    '#[path = ' + json.dumps(str(law), ensure_ascii=False) + ']\nmod law;\n'
) + r'''
use law::{Registry, Report};
use law::command::{raw_law, Options, RawFinding, RawReport, RawSite};
use serde_json::Value;

extern crate self as semio_framework_tool_registry;
extern crate self as semio_framework_repo_tool_process;
extern crate self as semio_framework_repo_profile;
extern crate self as semio_framework_schema_validator;
pub const SOURCE: &str = include_str!(''' + json.dumps(str(registry_path.resolve()), ensure_ascii=False) + r''');
pub mod tools {
    pub fn prepare_light_probe(_: &std::path::Path, _: &std::path::Path, tool: &str, args: &[String], _: &[String])
        -> Option<std::process::Command>
    {
        assert_eq!(tool,"git");
        let mut command=std::process::Command::new(tool);
        command.args(args);
        Some(command)
    }
}
pub mod version {
    pub fn observe_cancellation()->Option<impl Fn()->bool+Send+Sync> { Some(||false) }
}
static CAPTURE_MODE:std::sync::atomic::AtomicU8=std::sync::atomic::AtomicU8::new(0);
pub struct Captured {
    pub exit:Option<i32>,pub interruption:Option<i32>,pub overflow:bool,pub timed_out:bool,pub stdout:Vec<u8>,
}
pub fn capture_output_scoped(command:std::process::Command,_:std::time::Duration,_:usize,
    cancelled:Option<&(dyn Fn()->bool+Sync)>,mut progress:impl FnMut()+Send)->std::io::Result<Captured>
{
    assert!(!cancelled.unwrap()()); progress();
    let args:Vec<_>=command.get_args().map(|arg|arg.to_str().unwrap()).collect();
    assert_eq!(&args[..4],["ls-files","-co","--exclude-standard","-z"]);
    if args.len()>4 { assert_eq!(&args[4..],["--","🧰️framework"]); }
    let mode=CAPTURE_MODE.load(std::sync::atomic::Ordering::Relaxed);
    Ok(Captured{exit:Some(0),interruption:(mode==2).then_some(2),overflow:mode==3,timed_out:mode==1,stdout:"🧰️framework/🔨️modules/🏃️process/🧰️tools/🔍️scan/🟦️.ts\0".as_bytes().to_vec()})
}
pub struct OwnedJsonSchemaValidator;
pub struct ValidationControl;
impl ValidationControl { pub fn new(_:usize)->Self { Self } }
impl OwnedJsonSchemaValidator {
    pub fn compile(schema:&str)->Result<Self,()> { serde_json::from_str::<Value>(schema).map(|_|Self).map_err(|_|()) }
    pub fn validate_document_observing(&self,document:&str,_:&ValidationControl,cancelled:&dyn Fn()->bool)->Result<(),()> {
        if cancelled() { return Err(()); }
        serde_json::from_str::<Value>(document).map(|_|()).map_err(|_|())
    }
}
pub fn mark(label:&str,_:Option<usize>) { assert_eq!(label,"verify.tool-spawns.native"); }

fn rows(value:&Value)->&[Value] { value.as_array().map(Vec::as_slice).unwrap_or_default() }

pub fn authored() -> &'static Value {
    static DATA: std::sync::LazyLock<Value> = std::sync::LazyLock::new(||
        serde_json::from_str(include_str!(''' + json.dumps(str(registry_path.resolve()), ensure_ascii=False) + r''')).unwrap());
    &DATA
}
fn text<'a>(value:&'a Value, key:&str)->&'a str { value[key].as_str().unwrap() }
fn list(value:&Value)->&[Value]{value.as_array().unwrap()}
fn rust_syntax_calls(stream:proc_macro2::TokenStream)->usize {
    use proc_macro2::{Delimiter,TokenTree};
    let tokens:Vec<_>=stream.into_iter().collect();
    let local=tokens.windows(5).filter(|window| matches!(
        window,
        [TokenTree::Ident(owner),TokenTree::Punct(left),TokenTree::Punct(right),TokenTree::Ident(method),TokenTree::Group(arguments)]
        if owner == "Command" && left.as_char() == ':' && right.as_char() == ':' && method == "new" && arguments.delimiter() == Delimiter::Parenthesis
    )).count();
    local + tokens.into_iter().filter_map(|token| match token {
        TokenTree::Group(group)=>Some(rust_syntax_calls(group.stream())),
        _=>None,
    }).sum::<usize>()
}
struct FixtureEvidence<'a> {
    source: &'a Value,
    complete: bool,
}
impl law::evidence::Evidence for FixtureEvidence<'_> {
    fn exists(&self,path:&str)->bool { self.source[path].is_string() }
    fn pin(&mut self, rule:&Value)->(bool,bool) {
        let document = |part:&Value| part["file"].as_str().and_then(|path| self.source[path].as_str())
            .and_then(|text|serde_json::from_str::<Value>(text).ok());
        let version = document(&rule["version"]).and_then(|json|
            json.pointer(rule["version"]["pointer"].as_str()?).and_then(Value::as_str).map(str::to_owned));
        let digests = document(&rule["digests"]).is_some_and(|json|
            json.pointer(rule["digests"]["pointer"].as_str().unwrap()).and_then(Value::as_array).is_some_and(|rows|
                rows.iter().any(|row| rule["digests"]["where"].as_object().unwrap().iter().all(|(key,value)|row[key]==*value))));
        (version.is_some(),digests)
    }
    fn source(&self,path:&str)->Option<String> { self.source[path].as_str().map(str::to_owned) }
    fn complete(&self)->bool { self.complete }
}
fn main(){
    let data:Value=serde_json::from_slice(&std::fs::read(std::env::args_os().nth(1).unwrap()).unwrap()).unwrap();
    let source=data["scan"]["sites"].to_string();
    let calls=data["scan"]["calls"].to_string();
    let ledger=data["ledger"].to_string();
    let sites:Vec<law::Site>=serde_json::from_str(&source).unwrap();
    let calls:Vec<law::Call>=serde_json::from_str(&calls).unwrap();
    let ledger:Vec<law::LedgerEntry>=serde_json::from_str(&ledger).unwrap();
    let policy=law::registry::RegistryRules::from_document(authored());
    for (key,expected) in data["access"].as_object().unwrap(){
        let (tool,path)=key.split_once('\0').unwrap();
        let actual=policy.access(tool,path).map(|access| [access.raw_spawn,access.caller]);
        assert_eq!(serde_json::to_value(actual).unwrap(),*expected,"{key}");
    }
    for row in list(&data["registry_paths"]["globs"]) {
        let pattern=row[0].as_str().unwrap();
        let path=row[1].as_str().unwrap();
        assert_eq!(law::registry::matches_path(pattern,path),row[2].as_bool().unwrap(),"{row}");
    }
    for row in list(&data["registry_paths"]["access"]) {
        let actual=policy.access(row[0].as_str().unwrap(),row[1].as_str().unwrap());
        assert_eq!(serde_json::to_value(actual.map(|access| [access.raw_spawn,access.caller])).unwrap(),row[2],"{row}");
    }
    let runtime=||law::Runtime{executable:"bun",commands:&["bun","node","deno"]};
    for (row,expected) in list(&data["ecma"]).iter().zip(list(&data["ecma_expected"])){
        let actual=law::ecma::scan(text(row,"path"),text(row,"text"),&policy,runtime(),&||false).unwrap();
        assert_eq!(serde_json::to_value(&actual.sites).unwrap(),expected["sites"],"sites {}",row["id"]);
        assert_eq!(serde_json::to_value(&actual.calls).unwrap(),expected["calls"],"calls {}",row["id"]);
        assert_eq!(actual.sites.iter().map(|site|site.site()).count(),actual.sites.len());
        assert_eq!(actual.calls.iter().map(|call|call.call()).count(),actual.calls.len());
    }
    assert!(law::ecma::scan("a.ts","", &policy,runtime(),&||true).is_err());
    println!("{} ECMAScript fixtures matched every selected spawn and tool-interface call",list(&data["ecma"]).len());
    for (row,expected) in list(&data["shell"]).iter().zip(list(&data["shell_expected"])){
        let actual=law::shell::scan(text(row,"path"),text(row,"text"),&policy,runtime(),&||false).unwrap();
        assert_eq!(serde_json::to_value(&actual).unwrap(),expected["sites"],"shell {}",row["id"]);
        assert_eq!(actual.iter().map(|site|site.site()).count(),actual.len());
    }
    assert!(law::shell::scan("a.sh","", &policy,runtime(),&||true).is_err());
    println!("{} shell fixtures matched every registered spawn",list(&data["shell"]).len());
    for (row,expected) in list(&data["rust"]).iter().zip(list(&data["rust_expected"])){
        let source=text(row,"text");
        let syntax=source.parse::<proc_macro2::TokenStream>().unwrap_or_else(|error| panic!("{}: {error}", row["id"]));
        assert_eq!(rust_syntax_calls(syntax), row["syntaxCalls"].as_u64().unwrap() as usize, "syntax {}", row["id"]);
        let actual=law::rust::scan(text(row,"path"),source,&policy,runtime(),&||false).unwrap();
        assert_eq!(serde_json::to_value(&actual).unwrap(),expected["sites"],"rust {}",row["id"]);
    }
    assert!(law::rust::scan("a.rs","", &policy,runtime(),&||true).is_err());
    println!("{} Rust fixtures matched every registered spawn and the independent proc-macro2 syntax counts",list(&data["rust"]).len());
    for (row,expected) in list(&data["python"]).iter().zip(list(&data["python_expected"])){
        let actual=law::python::scan(text(row,"path"),text(row,"text"),&policy,runtime(),&||false).unwrap();
        assert_eq!(serde_json::to_value(&actual).unwrap(),expected["sites"],"python {}",row["id"]);
    }
    assert!(law::python::scan("a.py","", &policy,runtime(),&||true).is_err());
    println!("{} Python fixtures matched every registered subprocess site",list(&data["python"]).len());
    for (row,expected) in list(&data["go"]).iter().zip(list(&data["go_expected"])){
        let actual=law::go::scan(text(row,"path"),text(row,"text"),&policy,runtime(),&||false).unwrap();
        assert_eq!(serde_json::to_value(&actual).unwrap(),expected["sites"],"go {}",row["id"]);
    }
    assert!(law::go::scan("a.go","", &policy,runtime(),&||true).is_err());
    println!("{} Go fixtures matched every registered exec site",list(&data["go"]).len());
    for (row,expected) in list(&data["manifests"]).iter().zip(list(&data["manifest_expected"])){
        let actual=law::manifest::scan(text(row,"path"),text(row,"text"),&policy,runtime(),&||false).unwrap();
        assert_eq!(serde_json::to_value(&actual).unwrap(),expected["sites"],"manifest {}",row["id"]);
        assert!(actual.iter().all(|site|site.form==law::Form::Declared));
    }
    let edits=std::cell::Cell::new(0);
    assert!(law::manifest::scan("package.json",r#"{"scripts":{"check":"cargo check"}}"#,&policy,runtime(),&||{
        edits.set(edits.get()+1);
        edits.get()>3
    }).is_err());
    println!("{} JSON declaration fixtures matched all reported-only site objects",list(&data["manifests"]).len());
    for (row,expected) in list(&data["ecma_extra"]).iter().zip(list(&data["ecma_extra_expected"])){
        let result=law::ecma::scan(text(row,"path"),text(row,"text"),&policy,runtime(),&||false).unwrap();
        let actual:Vec<_>=result.sites.into_iter().filter(|site|
            matches!(site.callee.as_ref(),"Bun.spawn"|"Bun.spawnSync"|"fork"|"exec"|"execSync"|"$")
        ).collect();
        assert_eq!(serde_json::to_value(&actual).unwrap(),expected["sites"],"ECMAScript {}",row["id"]);
    }
    let input=list(&data["mixed"]);
    let mut reads=Vec::new();
    let paths=input.iter().map(|row|text(row,"path")).chain(["example/.hidden.ts","example/missing.ts","example/large.ts","example/project.json"]);
    let actual=law::scan::repository(paths,|path|{
        reads.push(path.to_owned());
        if path=="example/large.ts" { return Some("😀".repeat(2_000_001)); }
        input.iter().find(|row|text(row,"path")==path).map(|row|text(row,"text").to_owned())
    },&policy,runtime(),&||false).unwrap();
    assert_eq!(serde_json::to_value(&actual).unwrap(),data["scan"],"mixed registered observations");
    assert_eq!(&reads[reads.len()-2..], ["example/missing.ts","example/large.ts"]);
    assert!(!reads.iter().any(|path|path.contains("node_modules")||path.ends_with(".hidden.ts")||path.ends_with("project.json")));
    assert!(law::scan::repository(["example/source.sh"], |_|panic!("cancelled read"),&policy,runtime(),&||true).is_err());
    let read_cancelled=std::cell::Cell::new(false);
    assert!(law::scan::repository(["example/source.sh"],|_| {
        read_cancelled.set(true);
        Some("git status".to_owned())
    },&policy,runtime(),&||read_cancelled.get()).is_err());
    read_cancelled.set(false);
    assert!(law::scan::repository(["example/source.sh"],|_| {
        read_cancelled.set(true);
        None
    },&policy,runtime(),&||read_cancelled.get()).is_err());
    let scanned_report=actual.consult(&ledger,vec![],&policy,&||false).unwrap();
    assert!(scanned_report.findings.iter().all(|finding| !finding.path.ends_with("/package.json")));
    assert_eq!(scanned_report.offenders.declared.len(),1);


    let direct=law::consult(data["scan"]["scanned"].as_u64().unwrap() as usize,&sites,&calls,&ledger,vec![],&policy,&||false).unwrap();
    let mut budget=0;
    assert!(law::consult(0,&sites,&calls,&ledger,vec![],&policy,&||true).is_err());
    let rows: Vec<_> = list(&data["raw"]["rows"]).iter().map(|row|RawSite {
        disposition:text(row,"disposition"),path:text(row,"path"),line:row["line"].as_u64().unwrap() as usize,
        callee:text(row,"callee"),form:text(row,"form"),program:text(row,"program"),
    }).collect();
    let findings: Vec<_> = list(&data["raw"]["findings"]).iter().map(|row|RawFinding {
        rule:text(row,"rule"),path:text(row,"path"),line:row["line"].as_u64().unwrap() as usize,
        program:text(row,"program"),detail:text(row,"detail"),
    }).collect();
    let stale:Vec<String>=serde_json::from_value(data["raw"]["stale"].clone()).unwrap();
    for case in list(&data["raw_cases"]) {
        let config:raw_law::Allowlist=serde_json::from_value(case["config"].clone()).unwrap();
        let authority=raw_law::Registry::new(&data["raw_registry"]);
        let captured=&case["capture"];
        let source=captured["sites"].to_string();
        let sites:Vec<raw_law::Site>=serde_json::from_str(&source).unwrap();
        let actual=serde_json::to_value(raw_law::judge(&sites,&authority,&config,&||false).unwrap()).unwrap();
        for field in ["rows","findings","stale"] {
            assert_eq!(actual[field],captured[field],"raw verdict {field} {}",captured["name"]);
        }
        assert!(raw_law::judge(&sites,&authority,&config,&||true).is_err());
        assert!(raw_law::allowlist_problems(&std::collections::HashSet::new(),&config,&||false).unwrap().is_empty());
        let files=list(&case["files"]);
        let paths=files.iter().map(|row| text(row,"path")).chain(["src/.hidden.ts","src/node_modules/skip.ts","src/missing.ts","src/huge.ts","src/package.json"]);
        let mut read_paths=Vec::new();
        let scanned=raw_law::scan::repository(paths,|path|{
            read_paths.push(path.to_owned());
            if path=="src/huge.ts" { return Some("😀".repeat(2_000_001)); }
            files.iter().find(|row|text(row,"path")==path).map(|row|text(row,"text").to_owned())
        },&authority,&config,&||false).unwrap();
        assert_eq!(scanned.scanned,captured["scanned"].as_u64().unwrap() as usize);
        assert_eq!(serde_json::to_value(&scanned.sites).unwrap(),captured["sites"]);
        assert_eq!(serde_json::to_value(scanned.judge(&authority,&config,&||false).unwrap()).unwrap(),actual);
        assert_eq!(&read_paths[read_paths.len()-2..], ["src/missing.ts","src/huge.ts"]);
        let cancelled=std::cell::Cell::new(false);
        assert!(raw_law::scan::repository(["src/source.py"],|_| {
            cancelled.set(true);
            None
        },&authority,&config,&||cancelled.get()).is_err());


    }
    let raw_config:raw_law::Allowlist=serde_json::from_value(data["raw_config"].clone()).unwrap();
    assert!(!raw_config.roots().is_empty());
    let raw_authority=raw_law::Registry::new(&data["raw_registry"]);
    for row in list(&data["raw_rust"]) {
        let actual=raw_law::rust::scan(text(row,"path"),text(row,"text"),&raw_authority,&raw_config,&||false).unwrap();
        assert_eq!(serde_json::to_value(&actual).unwrap(), row["sites"], "raw Rust {row}");
        let borrowed:Vec<_>=actual.iter().map(raw_law::Observation::site).collect();
        assert_eq!(serde_json::to_value(&borrowed).unwrap(), row["sites"]);
    }
    assert!(raw_law::rust::scan("src/raw.rs","",&raw_authority,&raw_config,&||true).is_err());
    println!("{} raw-law verdict cases and {} Rust raw observation files matched",list(&data["raw_cases"]).len(),list(&data["raw_rust"]).len());
    for row in list(&data["raw_go"]) {
        let actual=raw_law::go::scan(text(row,"path"),text(row,"text"),&raw_authority,&raw_config,&||false).unwrap();
        assert_eq!(serde_json::to_value(&actual).unwrap(), row["sites"], "raw Go {row}");
    }
    assert!(raw_law::go::scan("src/raw.go","",&raw_authority,&raw_config,&||true).is_err());
    println!("{} Go raw observation files matched",list(&data["raw_go"]).len());
    for row in list(&data["raw_python"]) {
        let actual=raw_law::python::scan(text(row,"path"),text(row,"text"),&raw_authority,&raw_config,&||false).unwrap();
        assert_eq!(serde_json::to_value(&actual).unwrap(), row["sites"], "raw Python {row}");
    }
    assert!(raw_law::python::scan("src/raw.py","",&raw_authority,&raw_config,&||true).is_err());
    println!("{} Python raw observation files matched",list(&data["raw_python"]).len());
    for row in list(&data["raw_ecma"]) {
        let actual=raw_law::ecma::scan(text(row,"path"),text(row,"text"),&raw_authority,&raw_config,&||false).unwrap();
        assert_eq!(serde_json::to_value(&actual).unwrap(), row["sites"], "raw ECMAScript {row}");
    }
    assert!(raw_law::ecma::scan("src/raw.ts","",&raw_authority,&raw_config,&||true).is_err());
    println!("{} ECMAScript raw observation files matched",list(&data["raw_ecma"]).len());
    let input=&data["registry_evidence"];
    let mut evidence=FixtureEvidence{source:&input["source"],complete:true};
    let files=list(&input["files"]).iter().map(|value|value.as_str().unwrap()).collect();
    let actual=law::evidence::problems(input,&files,&mut evidence,&||false).unwrap();
    assert_eq!(serde_json::to_value(actual).unwrap(),data["registry_expected"]);
    assert!(law::evidence::problems(input,&files,&mut evidence,&||true).is_err());
    let integrated=&data["combined_readonly"];
    let combined_allowlist:raw_law::Allowlist=serde_json::from_value(integrated["allowlist"].clone()).unwrap();
    let listing=|name|{let mut result=list(&integrated[name]).iter().map(|value|value.as_str().unwrap()).collect::<Vec<_>>().join("\0");result.push('\0');result};
    let direct_listing=listing("directPaths");
    let raw_listing=listing("rawPaths");
    let spec=||law::command::Request{
       direct_listing:direct_listing.as_bytes(),raw_listing:raw_listing.as_bytes(),
       registry:&integrated["registry"],ledger:&ledger,allowlist:&combined_allowlist,runtime:runtime(),
       options:Options::read_only(&["--json".to_owned(),"--report".to_owned(),"--json".to_owned()]).unwrap(),
    };
    for flag in ["--prune","--accept-new","--help","--unknown"] {
        assert!(Options::read_only(&[flag.to_owned()]).is_none());
    }
    let mut payload=Vec::new();
    let mut notes=Vec::new();
    let mut evidence=FixtureEvidence{source:&integrated["source"],complete:true};
    let result=law::command::consult(spec(),&mut evidence,&mut payload,&mut notes,&||false).unwrap();
    assert_eq!(result,Some(1));
    assert!(notes.is_empty());
    assert_eq!(String::from_utf8(std::mem::take(&mut payload)).unwrap(),text(integrated,"expected"));
    evidence.complete=false;
    assert_eq!(law::command::consult(spec(),&mut evidence,&mut payload,&mut notes,&||false).unwrap(),None);
    assert!(payload.is_empty()&&notes.is_empty());
    assert!(law::command::consult(spec(),&mut evidence,&mut payload,&mut notes,&||true).is_err());
    println!("physical registry policy, read-only guard, and nested combined JSON matched");
    let physical_path=std::env::args_os().nth(2).unwrap();
    let mut physical=law::command::checkout::Checkout::open(std::path::Path::new(&physical_path),&||false,&||{}).unwrap();
    let actual=law::evidence::problems(input,&files,&mut physical,&||false).unwrap();
    assert_eq!(serde_json::to_value(actual).unwrap(),data["registry_expected"]);
    assert_eq!(law::command::consult(spec(),&mut physical,&mut payload,&mut notes,&||false).unwrap(),Some(1));
    assert_eq!(String::from_utf8(payload).unwrap(),text(integrated,"expected"));
    use law::evidence::Evidence;
    assert!(physical.complete());
    assert_eq!(physical.source("invalid-encoding.txt").as_deref(),Some("x�y"));
    #[cfg(unix)]
    {
        assert_eq!(physical.source("inside.ts"),physical.source("example/driver.ts"));
        assert!(physical.complete());
        assert_eq!(physical.source("outside.ts"),None);
        assert!(!physical.complete());
    }
    println!("real filesystem and native pin reader reproduced the combined fixture");
    let entry_root=std::env::args_os().nth(3).unwrap();
    assert_eq!(entrypoint::consult(std::path::Path::new(&entry_root)),Some(0));
    assert_eq!(entrypoint::consult(std::path::Path::new(&physical_path)),None);
    for (mode,expected) in [(1,None),(2,Some(130)),(3,None)] {
        CAPTURE_MODE.store(mode,std::sync::atomic::Ordering::Relaxed);
        assert_eq!(entrypoint::consult(std::path::Path::new(&entry_root)),expected);
    }

    println!("native entrypoint captured the precise Git pathspec and declined missing checkout policy");


    let raw=RawReport{scanned:5,rows:&rows,findings:&findings,problems:&[],stale:&stale};
    assert_eq!(serde_json::to_value(&scanned_report).unwrap(),serde_json::to_value(&direct).unwrap());

    let (mut output,mut diagnostics)=(Vec::new(),Vec::new());
    let result=law::command::write(&direct,&raw,Options{json:true,..Options::default()},&mut output,&mut diagnostics,&||false).unwrap();
    assert_eq!(result,1);
    assert_eq!(String::from_utf8(output).unwrap(),text(&data,"expected"));
    assert!(diagnostics.is_empty());
    let stale=vec!["sample.rs stale 0/1".to_owned()];
    let problem=RawFinding{rule:"allowlist",path:"example",line:0,program:"",detail:"synthetic"};
    let raw_site=RawSite{disposition:"funnel",path:"sample.ts",line:3,callee:"run",form:"funnel",program:"git"};
    for mode in list(&data["modes"]) {
        let flags=|arg:&str| list(&mode["args"]).iter().any(|value|value.as_str()==Some(arg));
        let options=Options{report:flags("--report"),json:flags("--json"),strict:flags("--strict"),sites:flags("--sites")};
        let stale=if mode["stale"]==true { stale.as_slice() } else { &[] };
        let problems=if mode["rawProblem"]==true { std::slice::from_ref(&problem) } else { &[] };
        let direct=Report {
            findings: if mode["directFinding"]==true { vec![law::Finding { rule:law::Rule::Registry,path:"example",tool:"git",detail:"synthetic".into() }] } else { vec![] },
            ..Report::default()
        };
        let (mut output,mut diagnostics)=(Vec::new(),Vec::new());
        let raw=RawReport{rows:std::slice::from_ref(&raw_site),problems,stale,..RawReport::default()};
        let result=law::command::write(&direct,&raw,options,&mut output,&mut diagnostics,&||false).unwrap();
        assert_eq!(result,mode["status"].as_i64().unwrap() as i32,"{}", mode["id"]);
        let text=String::from_utf8(output).unwrap();
        if options.json {
            assert!(serde_json::from_str::<Value>(&text).is_ok());
            assert!(diagnostics.is_empty());
        } else {
            assert_eq!(text.contains("funnel\tsample.ts\t3\trun\tfunnel\tgit"),options.sites);
            assert_eq!(diagnostics.is_empty(),options.report || (direct.findings.is_empty() && problems.is_empty()));
            assert_eq!(text.contains("stale allowlist row sample.rs"),!options.report && !stale.is_empty());
        }
        budget+=1;
    }
    assert!(law::command::write(&direct,&raw,Options::default(),std::io::sink(),std::io::sink(),&||true).is_err());
    println!("byte-identical combined report, ordered registered verdict, {budget} status vectors, and native registry paths matched");
}
'''
with tempfile.TemporaryDirectory(prefix="tool-spawns-rust-", dir=generated) as scratch:
    scratch = Path(scratch)
    data_file = scratch / "report-input.json"
    data_file.write_text(json.dumps(data, ensure_ascii=False), encoding="utf-8")
    cache = Path(".cache/b/r/m/b/p/prototype/build")
    names = ("serde_core", "serde_derive", "serde", "serde_json", "itoa", "memchr", "zmij", "proc-macro2", "unicode-ident")
    found = {name: list((cache / name).glob("*/out/lib*")) for name in names}
    search = [flag for rows in found.values() for parent in {path.parent for path in rows}
              for flag in ("-L", f"dependency={parent}")]
    externs = [flag for name in ("serde", "serde_json", "proc-macro2") for path in found[name]
               if path.suffix in (".rlib", ".rmeta") for flag in ("--extern", f"{name.replace(chr(45),chr(95))}={path}")]
    executable = scratch / ("probe.exe" if os.name == "nt" else "probe")
    physical = scratch / "physical"
    physical.mkdir()
    for path, text in data["combined_readonly"]["source"].items():
        target = physical / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")
    (physical / "invalid-encoding.txt").write_bytes(b"x\xffy")
    if os.name != "nt":
        outside = scratch / "outside.ts"
        outside.write_text("test boundary", encoding="utf-8")
        (physical / "inside.ts").symlink_to("example/driver.ts")
        (physical / "outside.ts").symlink_to(outside)
    entry_root = Path.cwd()
    compile_rust = ["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2021"]
    for name, source in (
            ("semio_framework_hash", "🔏️hash/🦀️.rs"),
            ("semio_framework_filesystem_workspace", "📁️filesystem/📝️workspace/🦀️.rs"),
            ("semio_framework_toml_syntax", "📚️compiler/📖️syntax/📋️toml/🦀️.rs")):
        library = scratch / f"lib{name}.rlib"
        subprocess.run([*compile_rust, "--crate-name", name, "--crate-type", "rlib",
                        "--cap-lints", "allow", framework / source, *externs, "-L",
                        f"dependency={scratch}", "-o", library], check=True)
        externs.extend(["--extern", f"{name}={library}"])
    search.extend(["-L", f"dependency={scratch}"])

    subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2021", "-",
                    *search, *externs, "-o", executable], input=harness, text=True, check=True)
    subprocess.run([executable, data_file, physical, entry_root], check=True)
