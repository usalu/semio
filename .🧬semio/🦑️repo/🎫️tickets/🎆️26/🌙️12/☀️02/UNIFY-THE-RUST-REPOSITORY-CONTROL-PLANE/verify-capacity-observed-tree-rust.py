"""🧪 Compile the exact native capacity decision and run its owned neutral tests."""
import json
import os
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).parent
root = next(parent for parent in ticket.parents if (parent / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
source = root / "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🦀️.rs"
deps = generated / "entry/debug/deps"
serde = max(deps.glob("libserde_json-*.rlib"), key=lambda path: path.stat().st_mtime_ns)
directory = generated / "capacity-observed-tree"
directory.mkdir(exist_ok=True)
harness = directory / "decision.rs"
harness.write_text(f'#[path = "{source}"] mod decision;\n'+'''
use std::io::Read;
use serde_json::Value;
fn main() {
    let mut input=String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    let cases:Vec<Value>=serde_json::from_str(&input).unwrap();
    let result=cases.iter().map(|row|{
        let grants=row["ledger"].as_array().unwrap();
        let host=if row["measureUnmanaged"]==true { decision::with_unmanaged(&row["host"],grants) } else {row["host"].clone()};
        decision::evaluate(&row["policy"],&host,grants,row["waiters"].as_array().unwrap(),row["now"].as_f64().unwrap(),&||false).unwrap()
    }).collect::<Vec<_>>();
    println!("{}",serde_json::to_string(&result).unwrap());
}
''')
rustc = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
base = [str(rustc), "--edition=2021", "-Awarnings", "--extern", f"serde_json={serde}", "-L", f"dependency={deps}", str(harness)]
unit=directory/"unit"
subprocess.run([*base,"--test","-o",unit],check=True)
subprocess.run([unit],check=True)
native=directory/"native"
subprocess.run([*base,"-o",native],check=True)
print(native,flush=True)
