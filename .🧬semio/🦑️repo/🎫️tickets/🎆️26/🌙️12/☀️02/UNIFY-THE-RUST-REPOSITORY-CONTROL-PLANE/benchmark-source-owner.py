"""⏱️ Benchmark exact before/after source-owner functions and verify matched ownership."""
from pathlib import Path
import json
import shutil
import subprocess
import sys
import tomllib

ticket = Path(__file__).resolve().parent
workspace = next(p for p in ticket.parents if (p/"Cargo.toml").is_file())
generated = ticket/"🗑️generated"
relative = next(workspace.glob("🧰*/🛍*/🦑*/🔨*/🎛*dashboard/🎮*/🔎*/*.rs")).relative_to(workspace)
channel = tomllib.loads((workspace/"rust-toolchain.toml").read_text())["toolchain"]["channel"]
compiler = subprocess.check_output([shutil.which("rustup"),"which","--toolchain",channel,"rustc"],text=True).strip()
variant = sys.argv[1]
source_root = Path(sys.argv[2]) if len(sys.argv)>2 else workspace
source = (source_root/relative).read_text()
body = source[source.index("fn source_owner"):source.index("pub(super) fn source_path")]
setup = "" if variant=="original" else "let indexed = source_owner_index(&projects);"
lookup = "source_owner(&projects, path)" if variant=="original" else "source_owner(&indexed, path)"
code = """use std::{collections::HashMap,hint::black_box,time::Instant};
FUNCTION
fn main() {
    let count = 2048usize;
    let projects = (0..count).map(|id| (id.to_string(), format!("apps/{id}"))).collect::<Vec<_>>();
    let paths = (0..count*8).map(|id| format!("apps/{}/src/{id}.ts", id%count)).collect::<Vec<_>>();
    for _ in 0..3 {
        let start = Instant::now();
        SETUP
        let mut total = 0;
        for path in black_box(&paths) { total += LOOKUP.unwrap().parse::<usize>().unwrap(); }
        println!("{} {}",total,start.elapsed().as_micros());
    }
}""".replace("FUNCTION",body).replace("SETUP",setup).replace("LOOKUP",lookup)
driver = generated/("source-owner-"+variant+".rs")
binary = driver.with_suffix("")
driver.write_text(code)
subprocess.run([compiler,"--edition=2021","-O",str(driver),"-o",str(binary)],check=True)
results = [list(map(int,l.split())) for l in subprocess.check_output([binary],text=True).splitlines()]
assert all(total==8*2048*2047//2 for total,_ in results)
print(json.dumps({"variant":variant,"projects":2048,"files":16384,"microseconds":[us for _,us in results]}))
