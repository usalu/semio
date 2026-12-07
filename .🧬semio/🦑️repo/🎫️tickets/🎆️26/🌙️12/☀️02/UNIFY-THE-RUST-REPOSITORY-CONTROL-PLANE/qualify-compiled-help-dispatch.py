"""📖 Compile the real CLI build script and compare its Rust flag dispatch with SQLite."""
from pathlib import Path
import json
import os
import sqlite3
import subprocess
import sys

root=Path.cwd()
g=Path(__file__).resolve().parent/"🗑️generated"
out=g/"current-native-root-build"
dep=g/"linux-release/verified-cargo/b7ef04a3aa14dc3c/release/deps"
rustc=Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
cli=next(root.glob("🧰*/🛍*/🦑*/🔨*/⌨️cli"))
build=next(cli.glob("📦*/🦀*/build.rs"))
help_source=next(cli.glob("🧭*/📖*/🏭*/*.rs"))
crate="semio_framework_repo_cli_help_catalogue"
host=g/"workspace-language-envelope/macos/host-libraries"
def compile(source, artifact, dependencies, *flags):
    command=[rustc,"--edition=2021","-L","dependency="+str(dep),"-L","dependency="+str(host),"-L","dependency="+str(out),*flags]
    for name in dependencies:
        path=out/("lib"+name+".rlib") if name in {crate,"semio_framework_tool_registry"} else next(iter(dep.glob("lib"+name+"-*.rlib")),host/("lib"+name+".rlib"))
        command+=["--extern",name+"="+str(path)]
    subprocess.run([*command,source,"-o",artifact],check=True)
compile(help_source,out/("lib"+crate+".rlib"),["serde_json"],"--crate-name",crate,"--crate-type=rlib")
units=json.loads((g/"workspace-language-envelope/linux-graph.json").read_bytes())["units"]
registry_name="semio_framework_tool_registry"
unit,=[u for u in units if u["target"]["name"]==registry_name and u["platform"] is None]
compile(Path(unit["target"]["src_path"]),out/("lib"+registry_name+".rlib"),[d["extern_crate_name"] for d in unit["dependencies"]],"--crate-type=rlib","--crate-name",registry_name)
compile(build,out/"generate",["serde","serde_json","semio_framework_tool_registry",crate],"--crate-name","generate")
subprocess.run([out/"generate"],cwd=build.parent,env=dict(os.environ,OUT_DIR=str(out)),check=True)
source=out/"dispatch_probe.rs"
source.write_text("""include!("build-help.rs");
fn main() {
    for spelling in std::env::args().skip(1) {
        match help_flag(&spelling) {
            Some((name, required, global)) => println!("{name} {required} {global}"),
            None => println!("absent"),
        }
    }
}
""")
compile(source,out/"dispatch_probe",[],"-A","dead_code")
catalogue=next(cli.parent.glob("📚*/🏗*/⚙*operations/🔣️catalog.json"))
db=sqlite3.connect(":memory:")
db.execute("CREATE TABLE flags(spelling TEXT, canonical TEXT, required INT, global_flag INT, ordinal INT)")
flags=json.loads(catalogue.read_bytes())["flags"]
for index,flag in enumerate(flags):
    for spelling in [flag["name"],*flag.get("aliases",[])]:
        db.execute("INSERT INTO flags VALUES(?,?,?,?,?)",(spelling,flag["name"],flag["value"]=="required","operations" not in flag,index))
observed=db.execute("SELECT spelling,canonical,required,global_flag FROM (SELECT *,row_number() OVER(PARTITION BY spelling ORDER BY required DESC,ordinal DESC) AS preference FROM flags) WHERE preference=1 ORDER BY spelling").fetchall()
values=[row[0] for row in observed]+["--missing-flag"]
expected=[f"{name} {str(bool(required)).lower()} {str(bool(global_flag)).lower()}" for _,name,required,global_flag in observed]+["absent"]
actual=subprocess.check_output([out/"dispatch_probe",*values],text=True).splitlines()
assert actual==expected
print(json.dumps({"flagRows":len(flags),"spellings":len(values)-1,"unknown":1,"indexBytes":(out/"build-help-index.json").stat().st_size,"generatedRustBytes":(out/"build-help.rs").stat().st_size}))

workspace_registry=next(cli.parent.glob("📚*/🎛*/🗂*/🔣️.json"))
command_tree=next(cli.glob("🧭*/*command-tree/root.json"))
fixture=json.loads(next(cli.glob("🧫*/🚪*/🔣️.json")).read_bytes())["workspaceCommands"]
query="""WITH workspace AS (SELECT key AS ordinal,json_extract(value,'$.id') AS word FROM json_each(?, '$.commands')),
verbs AS (SELECT json_extract(value,'$.name') FROM json_each(?,'$.operations')),
roots AS (SELECT json_extract(value,'$.usage') AS usage FROM json_each(?))
SELECT word FROM workspace WHERE word NOT IN (SELECT * FROM verbs) AND word NOT IN ('mcp','dashboard')
AND word NOT IN (SELECT substr(usage,1,instr(usage || ' ',' ')-1) FROM roots) ORDER BY ordinal"""
words=[word for word, in db.execute(query,[workspace_registry.read_text(),catalogue.read_text(),command_tree.read_text()])]
line=next(line for line in (out/"build-verbs.rs").read_text().splitlines() if line.startswith("const WORKSPACE_COMMANDS"))
assert fixture==words==json.loads(line.partition("= &")[2].removesuffix(";"))
print(json.dumps({"workspaceCommands":words}))
