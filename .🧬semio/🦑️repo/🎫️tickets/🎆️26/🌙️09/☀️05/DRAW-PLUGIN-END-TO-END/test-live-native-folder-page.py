import json
import os
from pathlib import Path
import re
import subprocess

generated = Path(__file__).parent / "🗑️generated"
lane = generated / "n1/debug/build/a"
native = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native")
source = (native / "🧪️tests/💾️durability/🦀️.rs").read_text()
start = source.index("#[test]\nfn blob_page_cancellation_interrupts_chunked_append()")
end = source.index("\n}", start) + 2
test = "use semio_os_store_sync_native::FolderEventLogStorage;\n" + source[start:end]
fingerprint = next(lane.glob("*/fingerprint/lib-semio_os_store_sync_native.json"))
wanted = {name: mark for _, name, _, mark in json.loads(fingerprint.read_text())["deps"]
          if name in ("semio_framework_hash", "semio_framework_async")}
assert len(wanted) == 2
dirs = {p.parent for p in lane.glob("*/out/*") if p.suffix in (".rmeta", ".dylib", ".dll", ".so", ".rlib")}
externs = ["--extern", f"semio_os_store_sync_native={generated / 'libsemio_os_store_sync_native_live.rlib'}"]
for name, mark in wanted.items():
    markers = [p for p in lane.glob(f"*/fingerprint/lib-{name}") if re.fullmatch(r"[a-f0-9]{16}", p.read_text().strip())
               and int.from_bytes(bytes.fromhex(p.read_text().strip()), "little") == mark]
    found, = markers
    artifact, = (found.parents[1] / "out").glob(f"lib{name}-*.rlib")
    externs.extend(("--extern", f"{name}={artifact.with_suffix('.rmeta')}", "--extern", f"{name}={artifact}"))
rustc = subprocess.check_output(["rustup", "which", "--toolchain", "nightly-2026-07-20", "rustc"], text=True).strip()
out = generated / "performance-dec10/native-folder-page-test"
search = [arg for path in dirs for arg in ("-L", f"dependency={path}")]
built = subprocess.run([rustc, "--edition=2021", "--test", "-o", str(out), "-", *search, *externs], input=test, text=True)
if built.returncode: raise SystemExit(built.returncode)
env = dict(os.environ, SEMIO_TEST_ARTIFACT_DIR=str(out.parent.resolve()))
subprocess.run([str(out.resolve())], env=env, check=True)
