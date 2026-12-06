"""📊 Measure the authored fleet schema lookup and verify its values with Python."""
from pathlib import Path
import os
import json
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
g = ticket/"🗑️generated"
root = Path(sys.argv[1]).resolve()
model = next(root.glob("🧰*/🛍*/🦑*/🔨*/🎛*dashboard/📊*fleet/📐*model/🦀*.rs"))
schema = next(model.parents[2].glob("🧬*schema/📊*fleet/🔣*.json"))
definitions = json.loads(schema.read_bytes())["definitions"]
deps=g/"routes/dw/release/deps"
compiler=Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
source=model.read_text()
lookup=source[source.index("fn definition("):source.index("/// 🧮️ The numbers")]
tables=source[source.index("/// 🧱️"):]
with tempfile.TemporaryDirectory(dir=g) as directory:
    work=Path(directory)
    unit=work/"lookup.rs"
    unit.write_text("use serde::Deserialize;use std::sync::OnceLock;\nconst SCHEMA:&str=include_str!("+json.dumps(str(schema),ensure_ascii=False)+");\n"+lookup+tables+"""
fn main(){
 let start=std::time::Instant::now();
 for _ in 0..50000 {std::hint::black_box(overview_ids());}
 let elapsed=start.elapsed().as_micros();
 println!("{}",serde_json::json!({"overview":overview_ids(),"groups":group_table(),"iterations":50000,"microseconds":elapsed}));
}
""")
    if "pub struct MetricGroup" in tables:
        unit.write_text(unit.read_text().replace('"groups":group_table()', '"groups":group_table().iter().map(|g|(&g.id,&g.label,&g.metrics)).collect::<Vec<_>>()'))
    binary=work/"lookup"
    args=[compiler,unit,"--edition=2021","-Copt-level=2","-L","dependency="+str(deps),"-o",binary]
    lld=compiler.parent.parent/"lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
    args.extend(["-Zunstable-options","-C",f"linker={lld}","-C","linker-flavor=darwin-lld","-C","link-arg=--thinlto-jobs=1","-C","link-arg=--threads=1","-C","link-arg=--lto-O0"])
    for name in ("serde","serde_json"):
        found,=deps.glob("lib"+name+"-*.rlib")
        args.extend(["--extern",name+"="+str(found)])
        if found.with_suffix(".rmeta").is_file(): args.extend(["--extern",name+"="+str(found.with_suffix(".rmeta"))])
    subprocess.run(args,check=True,env=dict(os.environ,SDKROOT="/Library/Developer/CommandLineTools/SDKs/MacOSX26.sdk"))
    data=json.loads(subprocess.check_output([binary]))
    assert data["overview"]==definitions["Overview"]["const"]
    assert data["groups"]==[[r["id"],r["label"],r["metrics"]] for r in definitions["Groups"]["const"]]
    print(json.dumps({k:data[k] for k in ("iterations","microseconds")}))
