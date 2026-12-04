"""🧩️ Verify the composition admission source against its neutral fixture with a warm serde_json dependency."""

import hashlib
import os
import re
from pathlib import Path
import subprocess
import tomllib

workspace = Path.cwd()
schema = workspace / "🧰️framework/🔨️modules/🧬️schema"
admission = schema / "🧩️composition/📥️admission"
rust_package = "📦️packages/🦀️rust/Cargo.toml"
manifests = [
    schema / "🗿️artifact-reference/🔗️borrow" / rust_package,
    schema / "🧩️composition" / rust_package,
    admission / rust_package,
]
label = os.environ.get("CAD_COMPOSITION_RUN_LABEL", "composition-cursor")
if not re.fullmatch(r"[a-z0-9-]+", label):
    raise SystemExit("use a lowercase alphanumeric log label")
output = Path(__file__).parent / "🗑️generated" / label
output.mkdir(parents=True, exist_ok=True)
cached = Path(os.environ["CAD_NATIVE_CARGO_BUILD"]) / "debug/build"
toolchain = os.environ.get("CAD_NATIVE_RUST_TOOLCHAIN", "nightly-2026-07-20")
rustc = ["rustup", "run", toolchain, "rustc", "--edition=2021", "-C", "debuginfo=0", "-Z", "threads=1"]
externs = {}

with (output / "native.log").open("w", buffering=1) as log:
    def run(arguments):
        result = subprocess.run(arguments, cwd=workspace, stdout=log, stderr=subprocess.STDOUT)
        if result.returncode:
            raise SystemExit(result.returncode)

    def inputs():
        paths = {p for folder in (schema / "🧩️composition", schema / "🗿️artifact-reference/🔗️borrow") for p in folder.rglob("*.rs")}
        paths.update(manifests)
        paths.update((admission / "🧪️tests").glob("*.json"))
        return {p: hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(paths)}

    before = inputs()
    run([*rustc, "--version"])
    for manifest in manifests:
        data = tomllib.loads(manifest.read_text())
        name = data["package"]["name"].replace("-", "_")
        current_lib = output / f"lib{name}.rlib"
        flags = [flag for item in externs.items() for flag in ("--extern", f"{item[0]}={item[1]}")]
        run([*rustc, "--crate-name", name, "--crate-type", "rlib", "-L", f"dependency={output}", *flags, str(manifest.parent / data["lib"]["path"]), "-o", str(current_lib)])
        externs[name] = current_lib

    serde = max((cached / "serde_json").glob("*/out/libserde_json-*.rlib"), key=lambda path: path.stat().st_mtime)
    externs["serde_json"] = serde.with_suffix(".rmeta")
    assert externs["serde_json"].is_file(), "serde_json metadata companion is missing"
    deps = [directory for dep in ("itoa", "memchr", "serde_core", "zmij") for directory in (cached / dep).glob("*/out")]
    print(f"Third-party codec {serde}", file=log)
    library_paths = [flag for path in [output, serde.parent, *deps] for flag in ("-L", f"dependency={path}")]
    flags = [flag for item in externs.items() for flag in ("--extern", f"{item[0]}={item[1]}")]
    flags.extend(("--extern", f"serde_json={serde}"))
    test = output / ("composition-cursor.exe" if os.name == "nt" else "composition-cursor")
    run([*rustc, "--test", "--crate-name", "composition_admission_neutral", *library_paths, *flags, str(admission / "🧪️tests/🦀️.rs"), "-o", str(test)])
    assert before == inputs(), "composition-test sources changed while compiling"
    run([str(test), "--test-threads=1"])
    print("Composition cursor native verification finished", file=log)
