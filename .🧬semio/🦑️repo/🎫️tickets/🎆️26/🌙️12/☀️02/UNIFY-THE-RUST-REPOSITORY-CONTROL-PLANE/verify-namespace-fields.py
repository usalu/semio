"""Exercise the actual generated namespace declarations against the shared test vectors and live sources."""
from pathlib import Path
import json
import os
import subprocess
import sys

t = Path(__file__).resolve().parent
g = t / "🗑️generated"
out = g / "namespace-fields"
out.mkdir(exist_ok=True)
m = next(Path.cwd().glob("🧰️framework/*products/*repo/*modules"))
ns = next(m.glob("*cli/*repo-cli/*script-runtime/*namespace"))
deps = g / "optimized/release/deps"
quote = lambda path: json.dumps(str(path), ensure_ascii=False)
meta = next(ns.glob("*metadata/*.rs"))
source = out/"generate.rs"
source.write_text("#[path="+quote(meta)+"] mod metadata; fn main(){ metadata::write_namespace_metadata(std::path::Path::new("+quote(Path.cwd())+"),std::path::Path::new("+quote(out)+"));}")
env = {**os.environ,"OUT_DIR":str(out)}
def compile(src,exe,extra):
    args=["rustc","--edition=2021",src,"--crate-name","verify_namespace","-L","dependency="+str(deps),"-o",exe]
    for name in extra:
        path=max(deps.glob("lib"+name+"-*.rlib"),key=lambda path:path.stat().st_mtime_ns)
        args.extend(["--extern",name+"="+str(path)])
    subprocess.run(args,env=env,check=True)
exe=out/"generate"
compile(source,exe,["serde_json", "semio_framework_schema_validator"])
subprocess.run([exe],check=True,stdout=subprocess.DEVNULL)
ambiguous_root = out / "ambiguous"
policy = next(m.glob("*launcher/*workspaces/*schema/*.json"))
private_policy = ambiguous_root / policy.relative_to(Path.cwd())
private_policy.parent.mkdir(parents=True, exist_ok=True)
original = policy.read_text()
private_policy.write_text(original.replace("{", '{"$defs":null,', 1))
generator = source.read_text().replace(quote(Path.cwd()), quote(ambiguous_root))
source.write_text(generator)
compile(source, exe, ["serde_json", "semio_framework_schema_validator"])
ambiguous = subprocess.run([exe], capture_output=True, text=True)
assert ambiguous.returncode and "ambiguous namespace declaration" in ambiguous.stderr, ambiguous.stderr
production=(ns/"🦀️.rs").read_text()
definition=production[production.index("struct Declaration {"):production.index("    fn accepts(")]+"}\n"
fixture=next(m.glob("*launcher/*workspaces/*fixtures/metadata.json"))
source=out/"check.rs"
old_sources = [path for path in (g / "optimized/release/build").glob("*/out/ns.rs")
               if path.read_text().startswith("const DOCUMENTS: &[(&str, &[u8])]")]
history = ""
historical_check = ""
if old_sources:
    historical = out / "prior.rs"
    historical.write_text(old_sources[0].read_text().replace("const DOCUMENTS:", "pub const DOCUMENTS:", 1))
    history = "mod prior { include!(" + quote(historical) + "); }"
    historical_check = """
    for (path, bytes) in prior::DOCUMENTS {
        let declaration = DOCUMENTS.iter().find(|doc| doc.path == *path).unwrap();
        assert!(declaration.matches(bytes), "prior declaration {}", path);
        if declaration.original != *bytes { println!("accepted changed historical declaration {}", path); }
    }
    """
source.write_text(definition + "include!(" + quote(out/"ns.rs") + ");" + history + """
fn main() {
    let cases: serde_json::Value = serde_json::from_str(include_str!(FIXTURE)).unwrap();
    for row in cases.as_array().unwrap() {
        let bytes = row["source"].as_str().unwrap().as_bytes();
        assert_eq!(DOCUMENTS.last().unwrap().matches(bytes), row["accepted"].as_bool().unwrap(), "{}", row["id"]);
    }
    let policy_cases: serde_json::Value = serde_json::from_str(include_str!(POLICY_CASES)).unwrap();
    for row in policy_cases.as_array().unwrap() {
        let policy = &DOCUMENTS[0];
        let mut changed: serde_json::Value = serde_json::from_slice(policy.original).unwrap();
        let mut field = &mut changed;
        for key in row["path"].as_array().unwrap() { field = &mut field[key.as_str().unwrap()]; }
        *field = serde_json::Value::Null;
        assert_eq!(policy.matches(&serde_json::to_vec(&changed).unwrap()), row["accepted"].as_bool().unwrap(),"{}",row["id"]);
    }
    for declaration in &DOCUMENTS {
        let live = std::fs::read(declaration.path).unwrap();
        assert!(declaration.matches(&live));
        let mut document: serde_json::Value = serde_json::from_slice(&live).unwrap();
        document["unrelatedFutureField"] = serde_json::json!(true);
        assert_eq!(declaration.matches(&serde_json::to_vec(&document).unwrap()), true, "{}", declaration.path);
        let schema: serde_json::Value = serde_json::from_str(declaration.schema).unwrap();
        for pin in schema["allOf"].as_array().unwrap() {
            let mut changed: serde_json::Value = serde_json::from_slice(&live).unwrap();
            let mut field = &mut changed;
            let mut spec = pin;
            while let Some(key) = spec["required"][0].as_str() {
                field = field.get_mut(key).unwrap();
                spec = &spec["properties"][key];
            }
            *field = serde_json::Value::Null;
            assert!(!declaration.matches(&serde_json::to_vec(&changed).unwrap()), "lost pin {}", declaration.path);
        }
    }
""".replace("FIXTURE", quote(fixture)).replace("POLICY_CASES",quote(fixture.with_name("policy.json"))) + historical_check + "}")
exe=out/"check"
compile(source,exe,["serde_json","semio_framework_schema_validator"])
subprocess.run([exe],check=True)
print("8 namespace metadata cases and 7 live documents passed")

if old_sources:
    protocol = (ns.parent / "🦀️.rs").read_text()
    clean = protocol[protocol.index("fn clean_path("):protocol.index("fn build_version(")]
    machine = next(Path.cwd().glob("🧰️framework/🔨️modules/*process/*build/*machine-state/*.rs"))
    integrated = out / "integrated"
    integrated.mkdir(exist_ok=True)
    env["OUT_DIR"] = str(integrated)
    current = (out / "ns.rs").read_text().splitlines(keepends=True)
    index = 0
    for line, value in enumerate(current):
        if value.startswith("Declaration {"):
            start = value.index("original:") + len("original:")
            end = value.index(", schema:", start)
            current[line] = value[:start] + f" crate::prior::DOCUMENTS[{index}].1" + value[end:]
            index += 1
    assert index == 7
    (integrated / "ns.rs").write_text("".join(current))
    source = integrated / "admit.rs"
    source.write_text(history + "#[path=" + quote(machine) + "] mod machine_state;"
        + "mod runtime {use std::path::{Path,PathBuf,Component};" + clean
        + "#[path=" + quote(ns/"🦀️.rs") + "] pub mod namespace; }"
        + """fn main() {
            let root = std::env::current_dir().unwrap();
            let kind = runtime::namespace::classify(&root,&root,&|key|std::env::var(key).ok());
            assert_eq!(kind,Some(runtime::namespace::Namespace::Managed));
            println!("Full historical declaration classifier admitted current live managed checkout");
        }""")
    exe = integrated / "admit"
    compile(source,exe,["serde_json","semio_framework_schema_validator"])
    subprocess.run([exe],check=True)
