import os
import json
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile
import tomllib


root = Path.cwd()
held = Path(sys.argv[1])
lanes = [Path(path).resolve() for path in sys.argv[2:]]
ticket = Path(__file__).parent
source = Path("🧰️framework/🔨️modules/🧵️job")
channel = tomllib.loads((root / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
[toolchain] = sorted((Path.home() / ".rustup/toolchains").glob(f"{channel}-aarch64-apple-darwin"))
rustc = toolchain / "bin/rustc"
artifact_dirs = [p for lane in lanes for p in sorted((lane / "release/build").glob("*/*/out")) if p.is_dir()]
searches = [arg for path in artifact_dirs for arg in ("-L", f"dependency={path}")]


def typecheck(crate_root, scratch):
    manifest_path = crate_root / "Cargo.toml"
    manifest = tomllib.loads(manifest_path.read_text())
    name = manifest["lib"]["name"]
    arguments = [rustc, "--edition=2021", "--crate-name", name, "--crate-type=lib", "--emit=metadata",
                 str(crate_root / manifest["lib"]["path"]), "-o", str(scratch / f"lib{name}.rmeta"), *searches]
    root_receipts = [p for lane in lanes for p in (lane / "release/build/semio-framework-job-context-ledger").glob("*/*/*.rmeta.semio-deps")] if name == "semio_framework_job_context_step" else []
    root_deps = {entry.rsplit("-", 1)[0]: entry for entry, _ in json.loads(root_receipts[0].read_text())["dependencies"]} if root_receipts else {}
    for package in manifest["dependencies"]:
        crate = package.replace("-", "_")
        installed = [p for lane in lanes for p in sorted((lane / "release/build" / package).glob(f"*/out/lib{crate}-*")) if p.suffix in (".rmeta", ".dylib")]
        preferred = [p for p in installed if p.stem == "lib" + root_deps.get(crate, "")]
        if root_receipts:
            match = max(preferred or installed, key=lambda p:p.stat().st_mtime, default=None)
        else:
            match = installed[0] if installed else None
        assert match is not None and match.stat().st_size > 0, package
        arguments.extend(["--extern", f"{crate}={match}"])
    result = subprocess.run(arguments, text=True, capture_output=True, timeout=30,
                            env={**os.environ, "CARGO_MANIFEST_DIR": str(crate_root), "CARGO_PKG_VERSION": manifest["package"]["version"]})
    print("\n".join(line for line in result.stderr.splitlines() if line.startswith("error[") or "🛬️observed" in line)[:2500], flush=True)
    return result


generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="recv-", dir=generated) as scratch:
    scratch = Path(scratch).resolve()
    if os.environ.get("SEMIO_PROBE_CONTEXT_STEP") == "1":
        crate = source / "⏱️context/🧱️step/📦️packages/🦀️rust"
        original = typecheck(held / crate, scratch)
        assert original.returncode != 0 and all(f"error[{code}]" in original.stderr for code in ("E0311", "E0716", "E0597"))
    else:
        crate = source / "🛬️receiving/📦️packages/🦀️rust"
        original = typecheck(held / crate, scratch)
        assert original.returncode != 0 and "error[E0004]" in original.stderr and "ReceiveScoped" in original.stderr
    assert typecheck(root / crate, scratch).returncode == 0
    print(f"live {crate.parts[-3]} metadata passed", flush=True)

fixture = root / source / "⏱️context/🧪️tests/📊️native-progress/🧫️fixtures/typed-receiving.json"
with sqlite3.connect(":memory:") as db:
    vectors = json.loads(fixture.read_text())["cases"]
    for row in vectors:
        expected = row["observations"], row["keepsValue"], row["refused"]
        actual = db.execute("select not :callFails, not :callFails, :callFails or :observerFails", row).fetchone()
        assert actual == expected, row
    print(f"SQLite agreed on {len(vectors)} typed receiving cases")
