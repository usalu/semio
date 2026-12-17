from pathlib import Path
import os, subprocess, sys

ticket = Path(__file__).resolve().parent
output = ticket / "🗑️generated/native-snapshot-scope"
store = Path(sys.argv[1]).resolve()
artifacts = {}
for name in ["serde_json", "semio_framework_hash"]:
    listed = sorted(store.glob(f"*/*/out/lib{name}-*.rlib"))
    if len(listed) != 1:
        raise RuntimeError(f"expected exactly one {name} artifact, found {len(listed)}: {listed}")
    artifacts[name] = listed[0]
dependencies = sorted({path.parent for path in store.glob("*/*/out/*.rlib")})
compiler = subprocess.check_output(["rustup", "which", "--toolchain", "nightly-2026-07-20", "rustc"], text=True).strip()
command = [compiler, "--test", "--edition=2021", str(ticket / "native-snapshot-scope-law.rs"), "-o", str(output / "test")]
for dependency in dependencies:
    command.extend(("-L", f"dependency={dependency}"))
for name, artifact in artifacts.items():
    command.extend(("--extern", f"{name}={artifact}"))
    metadata = artifact.with_suffix(".rmeta")
    if metadata.is_file():
        command.extend(("--extern", f"{name}={metadata}"))
compiled = subprocess.run(command, env={**os.environ, "DRAW_NATIVE_SCOPE_OUTPUT": str(output)})
if compiled.returncode:
    raise SystemExit(compiled.returncode)
subprocess.run([str(output / "test")], check=True)
