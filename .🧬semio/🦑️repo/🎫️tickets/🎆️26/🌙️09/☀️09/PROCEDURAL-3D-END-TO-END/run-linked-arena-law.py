"""🏟️ Compile the real topology arena against the dependency closure of its Cargo artifact."""
import json
import os
from pathlib import Path
import re
import subprocess

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
root = Path("🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation").resolve()
law = json.loads((root / "🕸️topology/🧪️tests/🧫️fixtures/🎟️reachability/🔣️.json").read_text())["arenaColdRelease"]
build = generated / "native-session/build/prototype/build"
binary = generated / ("arena-replay.exe" if os.name == "nt" else "arena-replay")
artifact = max(build.glob("*/**/out/libsemio_framework_3d_brep_representation-*.rmeta"), key=lambda p: p.stat().st_mtime)
metadata = subprocess.check_output(["rustc", "-Zls=root", artifact], text=True)
args = ["rustc", "--edition=2021", "--crate-name", "arena_cold_law", "-Awarnings", "-", "-o", binary]
for directory in build.glob("*/*/out"):
    args.extend(["-L", "dependency=" + str(directory)])
for name in ["semio_framework_value", "semio_framework_value_persistent", "semio_framework_value_derive", "serde"]:
    stem = re.search(r"\b(" + name + r"-[a-f0-9]+) hash ", metadata).group(1)
    candidates = [p for p in build.glob("*/*/out/*" + stem + ".*") if p.suffix in [".rlib",".dylib",".so",".dll"]]
    lib = candidates[0]
    alias = "value_derive" if name.endswith("_derive") else name
    if lib.suffix == ".rlib":
        args.extend(["--extern", f"{alias}={lib.with_suffix('.rmeta')}"])
    args.extend(["--extern", f"{alias}={lib}"])
source = '#[path=' + json.dumps(str(root / "🏟️arena/🦀️.rs"),ensure_ascii=False) + '] mod arena;\n' + """
use semio_framework_value::retirement::RetireOwned;
fn main() {
    let mut arena = arena::Store::<i64, arena::VertexId>::new();
    let value = std::env::args().nth(1).unwrap().parse().unwrap();
    let pristine = arena.retirement_cold_bytes();
    let key = arena.insert(value);
    let occupied = arena.retirement_cold_bytes();
    assert_eq!(arena.remove(key), Some(value));
    println!("{:?}", [pristine, occupied, arena.retirement_cold_bytes()].map(|quote| quote == Some(0)));
}
"""
subprocess.run(args, input=source, text=True, check=True)
states = json.loads(subprocess.check_output([binary, str(law["value"])], text=True))
assert states == law["unallocated"], states
print("Production arena matches independent Slab:", states)
