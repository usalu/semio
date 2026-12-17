import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import re

root = Path.cwd()
scheduler = (root / sys.argv[1]).resolve()
ticket = (root / sys.argv[2]).resolve()
archive = root / ".cache/b/r/m/u/l/q606e72/release"
identity = archive / "build/semio-framework-repo-scheduler-command/eb0fc3b24a78acac/out/libsemio_framework_repo_scheduler_command-eb0fc3b24a78acac.rmeta.semio-deps"
manifest = scheduler / "⌨️command/📦️packages/🦀️rust/Cargo.toml"
dependencies = re.findall(r"^([a-z0-9_-]+) =", manifest.read_text().split("[dependencies]\n", 1)[1], re.M)
closure = dict(json.loads(identity.read_text())["dependencies"])
target = Path("/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin")
compiler = target / "bin/rustc"
sdk = "/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk"
linker = target / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"

target_lib = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
emitted = {}
macros = {}
producer = root / ".cache/f/runs/20261216T125239814Z-19071-sbxc0a/output.log"
decoder = json.JSONDecoder()
needle = '{"reason":"compiler-artifact"'
artifacts = {}
for line in producer.open(encoding="utf-8", errors="replace"):
    if needle not in line:
        continue
    row, _ = decoder.raw_decode(line[line.index(needle):])
    for filename in row["filenames"]:
        path = Path(filename)
        if path.suffix not in (".rlib", ".rmeta", ".dylib", ".so", ".dll") or not path.is_relative_to(archive):
            continue
        artifacts.setdefault(path.stem.removeprefix("lib"), {})[path.suffix] = path

for stem, paths in artifacts.items():
    name = stem.rpartition("-")[0]
    meta = paths.get(".rmeta")
    if meta is None:
        macros.setdefault(name, []).append(paths)
    else:
        sidecar = meta.with_suffix(".rmeta.semio-deps")
        if sidecar.is_file():
            observed = json.loads(sidecar.read_text())
            emitted.setdefault((name, observed["svh"]), []).append(paths)

selected = {}
for stem, svh in closure.items():
    name = stem.rpartition("-")[0]
    if any((target_lib / f"lib{stem}{kind}").is_file() for kind in (".rmeta", ".rlib", ".dylib")):
        continue
    matches = emitted.get((name, svh)) or macros.get(name, [])
    if len(matches) != 1:
        raise RuntimeError(f"No unique producer artifact for {stem} {svh}: {matches}")
    selected[stem] = {kind: path.resolve(strict=True) for kind, path in matches[0].items()}

direct = []
for dependency in dependencies:
    crate = dependency.replace("-", "_")
    matches = [paths for name, paths in selected.items() if name.rpartition("-")[0] == crate]
    if len(matches) != 1 or not {".rlib", ".rmeta"} <= matches[0].keys():
        raise RuntimeError(f"No unambiguous linked artifact for {crate}: {matches}")
    direct.extend(f"--extern={crate}={matches[0][kind]}" for kind in (".rmeta", ".rlib"))

print(f"{len(direct)//2} direct archives in {len(selected)} matching compiler identities", flush=True)
environment = dict(os.environ, SDKROOT=sdk, CARGO_MANIFEST_DIR=str(manifest.parent), CARGO_PKG_NAME="semio-framework-repo-scheduler-command")
library = scheduler / "⌨️command/🦀️.rs"
args = [str(compiler), "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}"]
for directory in sorted({path.parent for paths in selected.values() for path in paths.values()}):
    args.extend(["-L", f"dependency={directory}"])
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="scheduler-capacity-", dir=generated) as work:
    crate = "semio_framework_repo_scheduler_command"
    archive_path = Path(work) / f"lib{crate}.rlib"
    compile_command = [*args, "--crate-name", crate, "--edition=2024", "--crate-type=rlib",
                       "-Cmetadata=schedulermemory", *direct, str(library), "-o", str(archive_path)]
    status = subprocess.run(compile_command, env=environment).returncode
    if status:
        raise SystemExit(status)

    companion = scheduler / "🧪️tests/🧿️companion/🦀️.rs"
    companion_direct = [entry for entry in direct if entry.split("=", 2)[1] in ("serde_json", "semio_framework_warden_pause")]
    executable = Path(work) / "probe"
    test_command = [*args, "--crate-name", "scheduler_capacity_probe", "--edition=2021", "--test",
                    *companion_direct, f"--extern={crate}={archive_path}", str(companion), "-o", str(executable)]
    status = subprocess.run(test_command, env=environment).returncode
    if status:
        raise SystemExit(status)
    raise SystemExit(subprocess.run([str(executable), "tick::", "--test-threads=1"], env=environment).returncode)
