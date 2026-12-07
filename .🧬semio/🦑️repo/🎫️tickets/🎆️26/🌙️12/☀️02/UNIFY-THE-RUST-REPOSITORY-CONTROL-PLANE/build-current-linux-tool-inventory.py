"""🐧 Build one Linux CLI, freeze it, and run public inventory checks on that exact artifact."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
routes = generated / "routes"
root = Path.cwd()
inputs = json.loads((routes / "package-lookup-linux.json").read_text())["checkoutInputs"]
cargo = next(p for p in inputs if p.endswith("/bin/cargo"))
linker = next(p for p in inputs if p.endswith("/rust-lld"))
env = dict(os.environ, SEMIO_CROSS_CARGO=cargo, CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=linker, SEMIO_TICKET_CARGO_JOBS="2")
cc = generated / "linux-lease-cc"
ar = Path(cargo).parents[1] / "lib/rustlib/aarch64-apple-darwin/bin/llvm-ar"
assert cc.is_file() and ar.is_file()
env.update(CC_aarch64_unknown_linux_musl=str(cc), AR_aarch64_unknown_linux_musl=str(ar))
sources = [root / "Cargo.lock", root / "🧰️framework/🔨️modules/🏃️process/🧰️tools/🔎️resolve/🦀️.rs",
           root / "🧰️framework/🔨️modules/🏃️process/🧰️tools/🔎️resolve/package-roots.rs",
           root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🧰️tools/🦀️.rs"]
tools_source = sources[-1].parent
sources.extend([tools_source / "📋️list/🦀️.rs", next(root.glob("🧰*/🛍*/🦑*/🔨*/📚*library/🏗*build/🌡*host-capacity/⌨*command/🏃*run/🦀*.rs"))])
def digest(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()
before = {str(path):digest(path) for path in sources}
subprocess.run([sys.executable, ticket / "verify-native.py", "linux-inventory-current-cli", "build", "--locked", "--target=aarch64-unknown-linux-musl",
                "-p", "semio-framework-repo-cli", "--bin", "repo"], env=env, check=True)
binary = generated / "entry/aarch64-unknown-linux-musl/debug/repo"
sha = digest(binary)
frozen = generated / "cs" / ("linux-tool-inventory-"+sha[:12]) / "repo"
frozen.parent.mkdir(exist_ok=True)
if not frozen.exists():
    shutil.copy2(binary, frozen)
assert sha == digest(frozen)
after = {str(path):digest(path) for path in sources}
(routes / ("linux-inventory-build-"+sha[:12]+".json")).write_text(json.dumps(dict(binary=str(frozen), sha256=sha,
    target="aarch64-unknown-linux-musl", sourceBefore=before, sourceAfter=after), indent=2, ensure_ascii=False))
print("frozen", sha, "sources stable", before == after, flush=True)
subprocess.run([sys.executable, ticket / "run-linux-public-tool-inventory.py", frozen], env=env, check=True)
assert before == after, "Selected checkout materials changed during build"
