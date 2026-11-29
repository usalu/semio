"""🗂️ Compare the neutral empty-index fixture against the third-party IndexMap allocator contract."""
import json
import os
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
fixture = Path("🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition/🔁️fold/🗂️index/🧪️tests/🧫️fixtures/🧊️empty-retirement.json")
law = json.loads(fixture.read_text())
build = generated / "native-session/build/prototype/build"
binary = generated / ("empty-indexmap.exe" if os.name == "nt" else "empty-indexmap")
source = """
fn main() {
    let mut map = indexmap::IndexMap::<String, u64>::new();
    let empty = map.capacity();
    let key = std::env::args().nth(1).unwrap();
    let value = std::env::args().nth(2).unwrap().parse().unwrap();
    map.insert(key.clone(), value);
    assert_eq!(map.shift_remove(&key), Some(value));
    assert!(map.is_empty());
    println!("{} {}", empty, map.capacity() > 0);
}
"""
options = []
for directory in build.glob("*/*/out"):
    options.extend(["-L", "dependency=" + str(directory)])
for lib in build.glob("indexmap/*/out/libindexmap-*.rlib"):
    args = ["rustc", "--edition=2021", "--crate-name", "empty_indexmap_oracle", "-", "-o", binary, *options, "--extern", f"indexmap={lib.with_suffix('.rmeta')}", "--extern", f"indexmap={lib}"]
    if subprocess.run(args, input=source, text=True, capture_output=True).returncode == 0:
        break
else:
    raise RuntimeError("No complete native IndexMap library is available")
result = subprocess.check_output([binary, *map(str,law["entry"])], text=True).split()
assert (int(result[0]),result[1]=="true") == (law["emptyReleaseBytes"],law["retainsBackingAfterRemoval"])
print("IndexMap cold release and occupied-then-cleared backing verified")
