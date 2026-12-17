"""🧪 Exercise the Rust declaration classifier against the authored policy and Python oracle."""

import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

law = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🧰️direct-tool-declarations").resolve()
ticket = Path(__file__).resolve().parent
policy_path = law / "🔣️.json"
fixture_path = law / "🧪️tests/🧫️fixtures/🔣️.json"
policy = json.loads(policy_path.read_text(encoding="utf-8"))
fixture = json.loads(fixture_path.read_text(encoding="utf-8"))
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("declaration_oracle", law / "🧪️tests/🐍️.py")
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)
reference = oracle.Law(oracle.load_patterns(str(policy_path)))
assert not oracle.run_cases(reference, fixture)

def literal(value):
    """🔤 Escape a policy value for the Rust fixture harness."""
    return json.dumps(value, ensure_ascii=False)

def items(values, render=literal):
    """📚 Render a borrowed Rust slice."""
    return "&[" + ",".join(map(render, values)) + "]"

commands = "\n".join(
    f'check_command(&policy,{literal(row["id"])},{literal(row["command"])},{items(row["tools"])},'
    + items(reference.commands(row["command"]),
            lambda command: f"({literal(command[0])},{str(command[1]=='enforced').lower()},{literal(command[2])})")
    + ");"
    for row in fixture["cases"]
)
paths = "\n".join(
    f'assert_eq!(policy.{key}({literal(row["path"])}{","+literal(row.get("tool","node"))+","+literal(row.get("context","line")) if key=="allowed" else ""}),'
    + ("None" if value is None else f"Some({literal(value)})") + f',{literal(row["id"])});'
    for row in fixture["paths"] for key, value in row["expect"].items()
)
files = "\n".join(
    f'check_file(&policy,{literal(row["id"])},{literal(row["path"])},'
    + items(reference.extract(reference.kind_of(row["path"]), row["path"], row["text"]),
            lambda command: f"({command[0]},{literal(command[1])},{literal(command[2])})")
    + "," + items(row["findings"], lambda finding: f"({literal(finding[0])},{finding[1]})") + ");"
    for row in fixture["files"]
)
native_cases = list(fixture["files"])
native_cases += json.loads((fixture_path.parent / "native-extractors.json").read_text(encoding="utf-8"))
assert not oracle.run_cases(reference, {"cases": [], "files": native_cases})
native = "\n".join(
    f'check_native(&rules,{literal(row["id"])},{literal(row["path"])},{literal(row["text"])},'
    + items(reference.extract(reference.kind_of(row["path"]), row["path"], row["text"]),
            lambda command: f"({command[0]},{literal(command[1])},{literal(command[2])})")
    + "," + items(row["findings"], lambda finding: f"({literal(finding[0])},{finding[1]})") + ");"
    for row in native_cases
)
scan_case = json.loads((fixture_path.parent / "native-scan.json").read_text(encoding="utf-8"))
scan_sources = {row["path"]: row["text"] for row in scan_case["files"]}
scan_report = {"scanned": 0, "findings": [], "allowed": 0}
for path in scan_case["listing"]:
    if path not in scan_sources or reference.excluded(path) or not reference.kind_of(path):
        continue
    scan_report["scanned"] += 1
    text = scan_sources[path].removeprefix(chr(0xfeff)).replace("\r\n", "\n")
    for result in reference.scan_text(path, text):
        result["allowed"] = reference.verdict(result)
        if result["allowed"] is None:
            scan_report["findings"].append(result)
        else:
            scan_report["allowed"] += 1
assert scan_case["expected"] == scan_report, scan_report

scan_files = "\n".join(
    f'let path = root.join({literal(path)}); std::fs::create_dir_all(path.parent().unwrap()).unwrap(); '
    f'std::fs::write(path, {literal(text)}).unwrap();'
    for path, text in scan_sources.items()
)
listing = '"' + r"\0".join(scan_case["listing"]) + r'\0"'
harness = f"""
#[path = {literal(str(law / "🦀️.rs"))}]
mod law;
use law::{{CommandError, Policy}};
use law::document::{{Document, DocumentError, Rules}};
use std::collections::BTreeSet;

fn check_command(policy: &Policy, id: &str, text: &str, expected: &[&str], exact: &[(&str,bool,&str)]) {{
    let commands = policy.commands(text, &|| false).unwrap();
    let actual: BTreeSet<_> = commands.iter().filter(|command| command.enforced).map(|command| command.tool).collect();
    assert_eq!(actual, expected.iter().copied().collect(), "{{id}}");
    let actual: Vec<_> = commands.iter().map(|command| (command.tool,command.enforced,command.word.as_str())).collect();
    assert_eq!(actual, exact, "{{id}}");
}}
fn check_file(policy: &Policy, id: &str, path: &str, rows: &[(usize,&str,&str)], expected: &[(&str,usize)]) {{
    let mut actual = Vec::new();
    for &(line,text,context) in rows {{
        for command in policy.commands(text, &|| false).unwrap() {{
            if command.enforced && policy.allowed(path,command.tool,context).is_none() {{
                actual.push((command.tool,line));
            }}
        }}
    }}
    assert_eq!(actual,expected,"{{id}}");
}}
fn check_native(rules:&Rules,id:&str,path:&str,text:&str,rows:&[(usize,&str,&str)],expected:&[(&str,usize)]) {{
    let actual=rules.extract(path,text,&||false).unwrap();
    assert_eq!(actual.iter().map(|row|(row.line,row.command.as_str(),row.context)).collect::<Vec<_>>(),rows,"{{id}}");
    let actual=rules.scan(path,text,&||false).unwrap();
    assert_eq!(actual.iter().map(|row|(row.tool,row.line)).collect::<Vec<_>>(),expected,"{{id}}");
}}
#[test]
fn native_scan_contract() {{
    let root = std::path::PathBuf::from(std::env::var_os("SEMIO_DECLARATION_PROBE_ROOT").unwrap());
    {scan_files}
    let parsed = law::command::authored_document().unwrap();
    let rules = Rules::decode(&parsed).unwrap();
    let listing = {listing}.as_bytes();
    let report = law::command::scan(&root,listing,&rules,&||false,||{{}}).unwrap();
    let mut json = Vec::new();
    assert_eq!(report.write(&mut json,"en",true,true).unwrap(),1);
    let expected = {literal(json.dumps(scan_report, ensure_ascii=False, indent=1) + chr(10))};
    assert_eq!(String::from_utf8(json).unwrap(),expected);
    let mut text = Vec::new();
    assert_eq!(report.write(&mut text,"de",false,true).unwrap(),0);
    assert!(String::from_utf8(text).unwrap().ends_with("3 direkte(r) Werkzeugaufruf(e): rufe stattdessen \x60repo ...\x60 auf.\\n"));
    assert_eq!(report.write(std::io::sink(),"en",false,false).unwrap(),1);
    assert!(law::command::scan(&root,b"",&rules,&||false,||{{}}).is_err());
    assert!(law::command::scan(&root,listing,&rules,&||true,||{{}}).is_err());
}}
#[test]
fn native_declaration_law() {{
    let parsed = Document::parse({literal(policy_path.read_text(encoding="utf-8"))}).unwrap();
    let rules = Rules::decode(&parsed).unwrap();
    let policy = &rules.policy;
    {commands}
    {paths}
    {files}
    {native}
    assert!(matches!(Rules::decode(&Document::parse(r#"{{"version":2}}"#).unwrap()),Err(DocumentError::InvalidPolicy("version"))));
    assert!(rules.scan("invalid.json","{{ invalid",&||false).unwrap().is_empty());
    assert!(matches!(rules.extract("example.sh","",&||true),Err(DocumentError::Command(CommandError::Cancelled))));

    assert!(matches!(policy.commands("bun test",&|| true),Err(CommandError::Cancelled)));
    let nested = format!("{{}}bun test", "repo exec -- ".repeat(66));
    assert!(matches!(policy.commands(&nested,&|| false),Err(CommandError::NestingLimit)));
    println!("{len(fixture["cases"])} command cases, {len(fixture["paths"])} path cases {len(fixture["files"])} oracle-extracted files and {len(native_cases)} native-extracted files matched");
}}
"""

generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
cache = Path(".cache/b/r/m/b/p/prototype/build")
names = ("serde_core", "serde_derive", "serde", "serde_json", "itoa", "memchr", "zmij")
artifacts = {name: sorted((cache / name).glob("*/out/lib*")) for name in names}
required = ("serde", "serde_json")
if any(not any(path.suffix == ".rlib" for path in artifacts[name]) for name in required):
    raise RuntimeError("The declaration probe needs existing prototype serde and serde_json artifacts.")
directories = {path.parent for rows in artifacts.values() for path in rows}
search = [flag for parent in sorted(directories) for flag in ("-L", f"dependency={parent}")]
externs = [flag for name in required for path in artifacts[name] if path.suffix in (".rlib", ".rmeta")
           for flag in ("--extern", f"{name}={path}")]
with tempfile.TemporaryDirectory(prefix="declaration-check-", dir=generated) as scratch:
    directory = Path(scratch)
    probe = directory / ("probe.exe" if os.name == "nt" else "probe")
    subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2021", "--test",
                    *search, *externs, "-", "-o", probe], input=harness, text=True, check=True)
    subprocess.run([probe, "--nocapture"], check=True, env=dict(os.environ, SEMIO_DECLARATION_PROBE_ROOT=str(directory / "scan")))
