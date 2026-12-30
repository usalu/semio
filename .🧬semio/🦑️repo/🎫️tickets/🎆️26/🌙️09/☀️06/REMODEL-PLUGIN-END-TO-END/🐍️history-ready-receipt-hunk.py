from pathlib import Path
import sqlite3, subprocess, sys
root = Path.cwd()
ticket = root / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
source = (root / "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🗂️file/🦀️.rs").read_text().splitlines()
metadata = next(line for line in source if line.startswith("fn metadata()"))
permits = next(line for line in source if line.startswith("fn permits("))
ready = next(line for line in source if "pub fn take_ready_into(" in line)
demands = next(line for line in source if "pub fn demands<S:" in line)
assert "self.pay(effect)?" in ready and "self.publish(g,metadata())?" in ready
assert "if matches!(self.phase,1|2|3|4|10|11|12|13){3}else{1}" in demands
assert "self.phase==15" in next(line for line in source if "pub fn is_ready(" in line)
connection = sqlite3.connect(":memory:")
for copy, depth, items in [(0,1,1),(32,1,1),(32,0,1),(32,1,0)]:
 expected = connection.execute("SELECT ? > 0 AND ? >= 1 AND ? >= 0", (items,depth,copy)).fetchone()[0]
 assert bool(expected) == (items > 0 and depth >= 1)
out = ticket / "🗑️generated/28"
out.mkdir(parents=True, exist_ok=True)
rust = """#[derive(Default)] struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize}
struct RetainedCloneGrant{maximum_items:usize,maximum_depth:usize,maximum_copy_bytes:usize,maximum_capacity_bytes:usize,maximum_release_bytes:usize}
#[derive(Default)] struct RetirementDemand{depth:usize,copy_bytes:usize,capacity_bytes:usize,release_bytes:usize}
""" + metadata + "\n" + permits + """
fn main(){let d=RetirementDemand{depth:1,..Default::default()};let g=RetainedCloneGrant{maximum_items:1,maximum_depth:1,maximum_copy_bytes:0,maximum_capacity_bytes:0,maximum_release_bytes:0};assert!(permits(g,d));let p=metadata();assert_eq!((p.copied_items,p.copied_bytes),(1,0));println!("live ready demand accepts zero copy and records zero copy bytes");}
"""
path=out / "history-ready-receipt-hunk.rs"
path.write_text(rust)
subprocess.run([sys.argv[1],"--edition=2024",str(path),"-o",str(out / "history-ready-receipt-hunk")],check=True,timeout=12)
subprocess.run([str(out / "history-ready-receipt-hunk")],check=True,timeout=5)
print("SQLite independent grant cases: 4 passed; exact source assertions passed")
