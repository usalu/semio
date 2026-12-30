"""🧭️ Merges the converted producer files into the four crates of the split and removes the empty leftovers in the copy: python3 -I moved.py <changes> <copy>"""
import pathlib, subprocess, sys
changes, copy = map(pathlib.Path, sys.argv[1:3])
G = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/"
OLD = G + "🏭️native-producer/"
def place(name):
    if name == "native.rs": return "🧱️native-stage/native.rs"
    if name == "inputs/precision.rs": return "🎯️input-precision/🦀️.rs"
    if name.startswith("inputs/precision/"): return "🎯️input-precision/" + name[17:]
    if name == "inputs/driver.rs": return "🚚️input-inference/🦀️.rs"
    if name.startswith("inputs/"): return "🚚️input-inference/" + name[7:]
for mine in sorted((changes / "mine" / OLD).rglob("*")):
    if not mine.is_file(): continue
    name = str(mine.relative_to(changes / "mine" / OLD)); to = place(name)
    if not to: continue
    live = copy / G / to
    if not live.is_file(): print("NO TARGET", name, to); continue
    done = subprocess.run(["git", "merge-file", "-p", "--diff3", "-L", "now", "-L", "base", "-L", "mine", live, changes / "base" / OLD / name, mine], capture_output=True)
    live.write_bytes(done.stdout); print(done.returncode, name, "->", to)
for path in (copy / OLD).rglob("*"):
    if path.is_file() and path.stat().st_size == 0: path.unlink()
