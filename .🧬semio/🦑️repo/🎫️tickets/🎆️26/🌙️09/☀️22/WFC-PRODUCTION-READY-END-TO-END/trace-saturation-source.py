from pathlib import Path
import json
import os
import re
import sqlite3
import subprocess
import tomllib

ticket = Path(__file__).parent
case = json.loads((ticket / "trace-saturation.json").read_text())
grid_root = Path("✏️s/🔌️plugins/🀄️wfc/🗿️artifacts")
out = ticket / "🗑️generated"
repo = os.environ.get("SEMIO_REPO_BIN", "repo")
rustup = os.environ.get("SEMIO_RUSTUP", "rustup")
channel = tomllib.loads(Path("rust-toolchain.toml").read_text())["toolchain"]["channel"]

db = sqlite3.connect(":memory:")
flips = json.dumps(case["flips"])
sql = """
WITH RECURSIVE initial(node) AS (SELECT 0 UNION ALL SELECT node + 1 FROM initial WHERE node + 1 < :before),
events(seq,node,discarded) AS (
  SELECT node,node,0 FROM initial
  UNION ALL
  SELECT :before + CAST(key AS INTEGER),json_extract(value,'$.node'),json_extract(value,'$.discarded')
  FROM json_each(:flips) WHERE json_extract(value,'$.pattern') = 0
)
SELECT COUNT(*) FILTER(WHERE seq >= :before), json_group_array(json_array(node,discarded)) FROM
  (SELECT * FROM (SELECT * FROM events ORDER BY seq DESC LIMIT :limit) ORDER BY seq)
"""
fresh, retained = db.execute(sql, {"before":case["before"], "flips":flips, "limit":case["limit"]}).fetchone()
retained = json.loads(retained)
assert (fresh, len(retained), retained[-2:]) == (case["fresh"], case["limit"], case["last"])

failures = 0
for dimensions, directory in ((2, "🔲️grid2d"), (3, "🧱️grid3d")):
    production = next((grid_root / directory).glob("**/🛠️tools/🪣*fill/🦀️.rs")).read_text()
    methods = production[production.index("    fn remember("):production.index("    fn drain_child(")]
    accounting = production[production.index("            for flip in flips.drain(..)"):production.index("            let (observations, _, backtracks)")]
    event_type = f"Grid{dimensions}dFillTraceEvent"
    geometry = "z:u32," if dimensions == 3 else ""
    coordinates = "z:0," if dimensions == 3 else ""
    trace_type = re.search(r"    trace: (Vec(?:Deque)?<Grid" + str(dimensions) + r"dFillTraceEvent>),", production)[1]
    constructor = trace_type.split("<",1)[0] + "::new()"
    flip_values = ", ".join("Flip { node:%d, pattern:%d, discarded:%s }" % (x["node"],x["pattern"],str(x["discarded"]).lower()) for x in case["flips"])
    source = f"""
#![allow(dead_code,unused_imports)]
use std::collections::VecDeque;
struct Snapshot {{ width:u32, height:u32, depth:u32 }}
struct {event_type} {{ x:u32,y:u32,{geometry}tile_id:String,discarded:bool }}
struct Driver {{ trace:{trace_type}, snapshot:Snapshot,tile_ids:Vec<String> }}
struct Flip {{ node:u32,pattern:u32,discarded:bool }}
impl Driver {{
    fn xyz(_: &Snapshot,index:usize) -> (u32,u32,u32) {{ (index as u32,0,0) }}
    fn is_masked(&self,_x:u32,_y:u32{',_z:u32' if dimensions==3 else ''}) -> bool {{ false }}
{methods}
    fn count(&mut self,mut flips: Vec<Flip>) -> usize {{
        let cells = 1024;
        let mut fresh = 0;
{accounting}
        fresh
    }}
}}
fn main() {{
    let mut driver = Driver {{ trace:{constructor}, snapshot:Snapshot {{ width:1024,height:1,depth:1 }}, tile_ids:vec!["only".into()] }};
    for x in 0..{case["before"]} {{
        driver.remember({event_type} {{ x,y:0,{coordinates}tile_id:"only".into(),discarded:false }});
    }}
    let fresh=driver.count(vec![{flip_values}]);
    assert_eq!(fresh,{case["fresh"]});
    assert_eq!(driver.trace.len(),{case["limit"]});
    assert_eq!(driver.trace.iter().skip(driver.trace.len()-2).map(|event|(event.x,event.discarded)).collect::<Vec<_>>(),vec![(512,false),(512,true)]);
}}
"""
    if "TRACE_LIMIT" in methods:
        source = f'const TRACE_LIMIT: usize = {case["limit"]};\n' + source.replace('#![allow(dead_code,unused_imports)]','')
    target = out / f"trace-saturation-{dimensions}.rs"
    exe = out / (f"trace-saturation-{dimensions}" + (".exe" if os.name == "nt" else ""))
    target.write_text(source)
    env = {**os.environ, "SEMIO_REPO_SELF_REINSTALL":"off"}
    subprocess.run([repo,"capacity","run","--memory=256","--",rustup,"run",channel,"rustc","--edition=2021",target,"-o",exe], env=env,check=True)
    failed = subprocess.run([repo,"capacity","run","--memory=128","--",exe],env=env).returncode
    failures += bool(failed)
    print(f"Grid {dimensions}D exact event counting and SQLite retention: {'FAIL' if failed else 'PASS'}", flush=True)
assert failures == 0
