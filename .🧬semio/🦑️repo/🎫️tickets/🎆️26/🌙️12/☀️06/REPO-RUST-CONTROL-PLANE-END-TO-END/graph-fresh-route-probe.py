"""Verify the live Rust freshness selector and the independent SQLite route oracle."""
from pathlib import Path
import json
import os
import sqlite3
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
modules = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules").resolve()
runtime = modules / "⌨️cli/🧭️repo-cli/🏃️script-runtime"
catalogue = modules / "📚️library/🏗️build/🕸️graph/🕰️generations/📖️documents"
fixture = runtime / "🧪️tests/graph-fresh-route.json"
schema = catalogue / "📡️worker/🔣️.json"
cases = json.loads(fixture.read_bytes())
ingress = json.loads(schema.read_bytes())["definitions"]["Ingress"]["const"]
with sqlite3.connect(":memory:") as sql:
    for row in cases:
        projected, = sql.execute("""
            WITH argv AS (SELECT value AS word FROM json_each(:args)),
            context AS (SELECT key FROM json_each(:env)),
            blocked AS (SELECT value FROM json_each(:occupied)),
            freshness AS (SELECT substr(word,16) AS mode FROM argv WHERE word LIKE '--graph-policy=%')
            SELECT CASE WHEN :runtime OR :promotion OR :tail THEN NULL
                WHEN EXISTS (SELECT 1 FROM context JOIN blocked ON key=value) THEN NULL
                WHEN coalesce((SELECT mode FROM freshness),json_extract(:env,'$.SEMIO_BUILD_GRAPH_POLICY')) IS NOT 'fresh' THEN NULL
                WHEN EXISTS (SELECT 1 FROM argv WHERE word IN ('--file','-file') OR word LIKE '--file=%' OR word LIKE '-file=%') THEN NULL
                WHEN :owner='graph' THEN 'graph'
                WHEN :owner IN ('show','inputs') THEN 'query' END
            """, {**row, "args": json.dumps(row["args"]), "env": json.dumps(row["environment"]),
                  "occupied": json.dumps(ingress["decliningEnvironment"] + ingress["inheritedCapacity"])}).fetchone()
        assert projected == row["route"], (row["name"], projected, row["route"])
print(f"SQLite matched {len(cases)} route decisions", flush=True)

catalogue_text = (catalogue / "public_catalogue.rs").read_text()
rewrite_end = catalogue_text.index("\n}\n", catalogue_text.index("pub fn current_policy_arguments")) + 3
selector = catalogue_text[catalogue_text.index("pub enum CapacityContext"):rewrite_end]
output_text = (runtime / "native_graph_output.rs").read_text()
runtime_text = (runtime / "🦀️.rs").read_text()
route = output_text[output_text.index("/// 🚪 Admits"):output_text.index("struct Output")]
final = "enum FreshRoute" in output_text
if final:
    output = output_text.split("\n", 1)[1].replace("use semio_framework_repo_library_build_graph::", "use super::")
    for name in ("graph-output.json", "graph-fresh-route.json"):
        relative = f"🧪️tests/{name}"
        output = output.replace(json.dumps(relative, ensure_ascii=False), json.dumps(str(runtime / relative), ensure_ascii=False))
    route = "mod output {\n"+output+"\n}\nuse output::{fresh_route, FreshRoute};\n"
    assert "native_graph::fresh_route(" in runtime_text
    assert "Some(native_graph::FreshRoute::Graph)" in runtime_text
    assert "Some(native_graph::FreshRoute::Query)" in runtime_text
    assert "RuntimeArguments { options:args, ..input }" in runtime_text
    assert "prepare(kind, &continuation, root" in runtime_text
    invoke = """match fresh_route(Some(owner), &args, &env, runtime, || promotion, tail) {
        Some(FreshRoute::Graph)=>Some("graph"),Some(FreshRoute::Query)=>Some("query"),None=>None,
    }"""
else:
    graph, = (line.strip() for line in runtime_text.splitlines() if 'if build_owner == Some("graph")' in line)
    query = "".join(line.strip() for line in runtime_text[runtime_text.index("let args = if kind == \"build\" && input.tail.is_empty() && !selected_runtime && matches!(build_owner"):].splitlines()[:2])
    graph = graph.removeprefix("if ").removesuffix(" {").replace("super::entrypoint::promotion_requested(&env)", "promotion").replace("native_graph::requests_fresh", "accepts")
    query = query.split("if ", 1)[1].removesuffix(" {").replace("input.tail.is_empty()", "!tail").replace("!selected_runtime", "!runtime").replace("native_graph::reports_to_file", "reports_to_file").replace("semio_framework_repo_library_build_graph::public_catalogue::", "public_catalogue::")
    invoke = f'if !runtime && !tail && {graph} {{ Some("graph") }} else if {query} {{ Some("query") }} else {{ None }}'
    invoke = invoke.replace("(args", "(&args").replace("semio_framework_repo_library_build_graph::registered_default_tool", "registered_default_tool")

foundation = """
use serde_json::Value;
fn registered_default_tool()-> &'static str { "semio" }
mod worker {
    pub fn wire()-> &'static serde_json::Value {
        static WIRE:std::sync::LazyLock<serde_json::Value>=std::sync::LazyLock::new(|| serde_json::from_str(include_str!(SCHEMA_PATH)).unwrap());
        &WIRE
    }
}
mod public_catalogue { SELECTOR }
fn main() {
    let rows: Value=serde_json::from_str(include_str!(FIXTURE_PATH)).unwrap();
    let mut failures=0;
    for row in rows.as_array().unwrap() {
        let args=serde_json::from_value::<Vec<String>>(row["args"].clone()).unwrap();
        let env=|name:&str|row["environment"][name].as_str().map(str::to_owned);
        let owner=row["owner"].as_str().unwrap();
        let build_owner=Some(owner);
        let (kind,runtime,promotion,tail)=("build",row["runtime"]==true,row["promotion"]==true,row["tail"]==true);
        let actual=INVOKE;
        if actual!=row["route"].as_str(){ eprintln!("{} wanted {}, got {:?}",row["name"],row["route"],actual); failures+=1; }
        if actual==Some("query"){
            let current=public_catalogue::current_policy_arguments(&args);
            assert!(!public_catalogue::seals_first(&current,&env,registered_default_tool()));
            assert_eq!(current.iter().filter(|arg|arg.starts_with("--graph-policy")).count(),1);
        }
    }
    assert_eq!(failures,0);
}
"""
probe = (route.replace("pub(super)", "pub(crate)")+foundation).replace("SCHEMA_PATH", json.dumps(str(schema), ensure_ascii=False))
probe = probe.replace("FIXTURE_PATH", json.dumps(str(fixture), ensure_ascii=False)).replace("SELECTOR", selector).replace("INVOKE", invoke)
if final:
    probe = probe.replace("fn main()", "#[test] fn the_production_route_matches_the_neutral_fixture()")
archive = ticket / "🗑️generated/ia-U7YPEZ/files"
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
linker = toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
env = {**os.environ, "SDKROOT": "/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk"}
with tempfile.TemporaryDirectory(prefix="graph-route-", dir=ticket / "🗑️generated") as scratch:
    binary = Path(scratch) / "probe"
    subprocess.run([str(toolchain / "bin/rustc"), "--edition=2021", *(["--test"] if final else []), "-Aunused", "-Zunstable-options",
                    "-Clinker-flavor=darwin-lld", f"-Clinker={linker}", f"-Ldependency={archive}",
                    *[f"--extern=serde_json={archive}/libserde_json-456b6909a53a04c5.{suffix}" for suffix in ("rlib","rmeta")],
                    "-o", str(binary), "-"], env=env, input=probe, text=True, check=True)
    subprocess.run([binary, *(["--nocapture"] if final else [])], check=True)
print(f"Rust matched {len(cases)} route decisions")
