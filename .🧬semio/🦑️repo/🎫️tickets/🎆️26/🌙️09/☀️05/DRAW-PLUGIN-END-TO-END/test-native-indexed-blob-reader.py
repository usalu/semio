import json
import os
from pathlib import Path
import re
import subprocess
import sys

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
lane = generated / "n1/debug/build/a"
staged = generated / "native-indexed-reader"
staged.mkdir(parents=True, exist_ok=True)
native = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native").resolve()
lifted = native / "📥️lifted/🔄️sync/🦀️.rs"
staged_module = staged / "indexed-sync.rs"
overlay = Path(sys.argv[1]) / "draw-native-raster.DRAFT.patch.overlay.json"
sources = json.loads(overlay.read_text())
restore, = (text for path, text in sources.items() if path.endswith("📎️local-folders/📥️restore.rs"))
(staged / "folder-restore.rs").write_text(restore.replace("use store_sync::sync::", "use semio_os_store_sync_native::"))


def relocate(source, base, replacements):
    def address(match):
        relative = match[1]
        name = replacements.get(relative, base / relative)
        return "#[path = " + json.dumps(str(name), ensure_ascii=False) + "]"
    return re.sub(r'#\[path\s*=\s*"([^"]+)"\]', address, source)

archive_source = lifted.parent / "📖️archive-source.rs"
materialized_archive = staged / archive_source.name
materialized_archive.write_text(sources[str(archive_source)])
staged_module.write_text(relocate(sources[str(lifted)], lifted.parent,
    {archive_source.name: materialized_archive}))
entry = relocate((native / "🦀️.rs").read_text(), native, {"📥️lifted/🔄️sync/🦀️.rs": staged_module})
fingerprint, = lane.glob("*/fingerprint/lib-semio_os_store_sync_native.json")
dependencies = {}
for _, name, _, mark in json.loads(fingerprint.read_text())["deps"]:
    marker = mark.to_bytes(8, "little").hex()
    f, = (f for f in lane.glob(f"*/fingerprint/lib-{name}") if f.read_text().strip() == marker)
    out = f.parents[1] / "out"
    artifact, = list(out.glob(f"lib{name}-*.rmeta")) or list(out.glob(f"lib{name}-*.dylib"))
    dependencies[name] = artifact
directories = sorted({p.parent for p in lane.glob("*/out/*") if p.suffix in (".rlib", ".rmeta", ".dylib")})
compiler = subprocess.check_output(["rustup", "which", "--toolchain", "nightly-2026-07-20", "rustc"], text=True).strip()
base = [compiler, "--edition=2021", "--cap-lints=allow"]
for directory in directories:
    base.extend(("-L", f"dependency={directory}"))

def externs(artifacts):
    options = []
    for name, artifact in sorted(artifacts.items()):
        options.extend(("--extern", f"{name}={artifact}"))
        library = artifact.with_suffix(".rlib")
        if artifact.suffix == ".rmeta" and library.is_file():
            options.extend(("--extern", f"{name}={library}"))
    return options

library = staged / "libsemio_os_store_sync_native.rlib"
linked = subprocess.run([*base, "--crate-name", "semio_os_store_sync_native", "--crate-type=rlib",
    "--emit=link", "-o", str(library), "-", *externs(dependencies)], input=entry, text=True)
if linked.returncode:
    raise SystemExit(linked.returncode)
test_dependencies = {name: dependencies[name] for name in ("semio_framework_async", "semio_framework_async_sync", "semio_framework_hash")}
serde_json = next(p for p in sorted(lane.glob("*/out/libserde_json-*.rmeta")) if p.with_suffix(".rlib").is_file())
framework, = lane.glob("*/out/libsemio_framework-*.rmeta")
kernel, = lane.glob("*/out/libsemio_os_kernel-*.rmeta")
framework_fingerprint = framework.parents[1] / "fingerprint/lib-semio_framework.json"
value_marker, = (mark.to_bytes(8, "little").hex() for _, name, _, mark in json.loads(framework_fingerprint.read_text())["deps"]
    if name == "semio_framework_value")
value_fp, = (f for f in lane.glob("*/fingerprint/lib-semio_framework_value") if f.read_text().strip() == value_marker)
value, = (value_fp.parents[1] / "out").glob("libsemio_framework_value-*.rmeta")
test_dependencies.update(semio_framework=framework, serde_json=serde_json, semio_os_store_sync_native=library,
    semio_os_kernel=kernel, semio_framework_value=value)
env = {**os.environ, "DRAW_NATIVE_SCOPE_OUTPUT": str(generated / "native-snapshot-scope")}
test = staged / "test"
built = subprocess.run([*base, "--test", "-o", str(test), str(ticket / "native-indexed-blob-reader-law.rs"),
    *externs(test_dependencies)], env=env)
if built.returncode:
    raise SystemExit(built.returncode)
arguments = ["large_raster_folder_reader_benchmark", "--ignored", "--nocapture"] if os.environ.get("DRAW_NATIVE_BENCH") == "1" else []
raise SystemExit(subprocess.run([str(test), *arguments], check=False).returncode)
