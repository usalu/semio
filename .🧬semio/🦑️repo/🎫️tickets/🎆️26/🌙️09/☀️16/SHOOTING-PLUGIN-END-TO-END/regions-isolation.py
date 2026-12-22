"""🧪️ Compiles only the region module and its tests with the cached serde_json, without cargo."""
from pathlib import Path
import subprocess
import sys

out = Path(__file__).resolve().parent / "🗑️generated" / "regions-build"
out.mkdir(parents=True, exist_ok=True)
root = next(parent for parent in out.parents if (parent / "AGENTS.md").is_file())
cache = root / ".cache/b/r/m/u/l/qda194f/prototype/build"
rustc = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
module = next(root.glob("🧰️framework/🛍️products/💻️os/🔨️modules/*renderer/*engine/*elements/*IconRenderHost/*projection/*regions/🦀️.rs"))
json = next(cache.glob("serde_json/*/out/libserde_json-fa07930f4a5b4cc5.rlib"))
links = [f"-Ldependency={path}" for path in cache.glob("*/*/out")]
binary = out / "regions-tests"
build = subprocess.run([rustc, "--edition=2021", "-O", "--test", "--crate-name=regions", *links, f"--extern=serde_json={json.with_suffix('.rmeta')}", f"--extern=serde_json={json}", module, "-o", binary], capture_output=True, text=True)
if build.returncode:
    sys.exit(build.stderr[:6000])
if build.stderr:
    print(build.stderr[:4000])
sys.exit(subprocess.run([binary, *sys.argv[1:]]).returncode)
