"""🏟️ Replay the native arena allocation fixture with the third-party Slab crate."""
import json
import os
from pathlib import Path
import subprocess

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
fixture = Path("🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧪️tests/🧫️fixtures/🎟️reachability/🔣️.json")
law = json.loads(fixture.read_text())["arenaColdRelease"]
build = generated / "native-session/build/prototype/build"
source = """
fn main() {
    let mut arena = slab::Slab::new();
    let pristine = arena.capacity() == 0;
    let value = std::env::args().nth(1).unwrap().parse::<i64>().unwrap();
    let key = arena.insert(value);
    let occupied = arena.capacity() == 0;
    assert_eq!(arena.remove(key), value);
    println!("[{pristine},{occupied},{}]", arena.capacity() == 0);
}
"""
for library in build.glob("slab/*/out/libslab-*.rlib"):
    binary = generated / ("slab-replay.exe" if os.name == "nt" else "slab-replay")
    result = subprocess.run(["rustc", "--edition=2021", "-", "-o", binary, "--extern", f"slab={library.with_suffix('.rmeta')}", "--extern", f"slab={library}"], input=source, text=True)
    if result.returncode == 0:
        break
else:
    raise RuntimeError("Missing a linked Slab library")
states = json.loads(subprocess.check_output([binary, str(law["value"])], text=True))
assert states == law["unallocated"], states
print("Slab allocation before insertion, after insertion, and after removal:", states)
