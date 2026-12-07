"""🏡 Verify the exact graph request dependency and its physical admission law."""
import json
import os
from pathlib import Path
import subprocess
import tomllib

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
out = generated / "cap-paid-label"
out.mkdir(exist_ok=True)
scratch = out / "scratch"
scratch.mkdir(exist_ok=True)
root = next(parent for parent in ticket.parents if (parent / "Cargo.toml").is_file())
module = root / "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity"
deps = generated / "af79-proof-deps"
deps.mkdir(exist_ok=True)
gate = generated / "accepted/072b7210fab003e7-5842054afa6d2efa/repo"
lane = root / ".cache/b/r/m/u/l/q5997d2"
log = generated / "routes" / "sealed-runs-corrected-release.log"
native_search = set()
for line in log.open():
    if line.startswith('{"reason":"build-script-executed"'):
        for entry in json.loads(line).get("linked_paths", []):
            kind, _, path = entry.partition("=")
            if kind == "native" and Path(path).is_relative_to(lane):
                native_search.add(entry)
    if not line.startswith('{"reason":"compiler-artifact"'):
        continue
    for name in json.loads(line).get("filenames", []):
        artifact = Path(name)
        if artifact.suffix not in (".rlib", ".rmeta", ".dylib") or not artifact.is_relative_to(lane):
            continue
        if not artifact.is_file():
            raise FileNotFoundError(artifact)
        link = deps / artifact.name
        try:
            link.symlink_to(artifact)
        except FileExistsError:
            if link.readlink() != artifact:
                raise
assert (deps / "libserde_json-4996d5e773674368.rlib").is_file()
choices = {
    "serde_json": "4996d5e773674368",
    "semio_framework_schema_validator": "ec4480a70864d4cd",
}
built = {}
sdk = Path("/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk")
env = {**os.environ, "SEMIO_TEST_ARTIFACT_DIR": str(scratch), "SDKROOT": str(sdk)}
rust = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
lld = rust / "lib/rustlib/aarch64-apple-darwin/bin/gcc-ld/ld64.lld"
assert lld.is_file() and (sdk / "usr/lib/libSystem.tbd").is_file()

def selected(name):
    if name in built:
        return built[name]
    if name in choices:
        path = deps / ("lib" + name + "-" + choices[name] + ".rlib")
        assert path.is_file(), path
        return path
    choices_for_name = [path for path in deps.glob("lib" + name + "-*") if path.suffix in (".rlib", ".dylib")]
    assert len(choices_for_name) == 1, (name, choices_for_name)
    return choices_for_name[0]

def compile_package(owner, output, test=False, features=()):
    manifest = owner / "📦️packages/🦀️rust/Cargo.toml"
    contents = tomllib.loads(manifest.read_text())
    crate = contents["package"]["name"].replace("-", "_")
    externs = []
    declarations = dict(contents.get("dependencies", {}))
    if test:
        declarations.update(contents.get("dev-dependencies", {}))
    for alias, declaration in declarations.items():
        name = declaration.get("package", alias).replace("-", "_")
        artifact=selected(name)
        spelling=alias.replace("-", "_")
        externs.extend(["--extern", f"{spelling}={artifact}"])
        metadata=artifact.with_suffix(".rmeta")
        if artifact.parent == deps and metadata.is_file():
            externs.extend(["--extern", f"{spelling}={metadata}"])
    cfg = [word for feature in features for word in ("--cfg", f'feature="{feature}"')]
    lookup = [word for folder in dict.fromkeys([deps, out, output.parent, *(path.parent for path in built.values())])
              for word in ("-L", f"dependency={folder}")]
    lookup.extend(word for entry in sorted(native_search) for word in ("-L", entry))
    command = [str(gate), "tools", "exec", "--light", "rustup", "--", "run", "nightly-2026-07-20", "rustc",
        "--edition", "2021", "--crate-name", crate, *lookup, *cfg,
        "-C", "debuginfo=0", "-C", f"link-arg=-fuse-ld={lld}", "-C", "link-arg=-Wl,--threads=1",
        "-C", "link-arg=-isysroot", "-C", f"link-arg={sdk}", *externs,
        "--test" if test else "--crate-type=rlib", str(owner / "🦀️.rs"), "-o", str(output)]
    print(crate, "test" if test else "library", flush=True)
    version = contents["package"]["version"]
    if isinstance(version, dict):
        version = tomllib.loads((root / "Cargo.toml").read_text())["workspace"]["package"]["version"]
    package_env = {**env, "CARGO_MANIFEST_DIR": str(manifest.parent), "CARGO_PKG_VERSION": version}
    subprocess.run(command, env=package_env, check=True)
    if not test:
        built[crate] = output

def library(owner, crate):
    compile_package(owner, out / ("lib" + crate + ".rlib"))

if __name__ == "__main__":
    request = module / "📏️decision/🧭️run"
    ledger = module / "🎫️gate"
    library(request, "semio_framework_capacity_run_request")
    library(ledger, "semio_framework_capacity_ledger")
    request_test = out / "request"
    compile_package(request, request_test, test=True)
    subprocess.run([request_test, "--test-threads=1"], env=env, check=True)
    selection_test = out / "admission"
    compile_package(ledger / "🚪️selection", selection_test, test=True)
    subprocess.run([selection_test, "--test-threads=1"], env=env, check=True)
