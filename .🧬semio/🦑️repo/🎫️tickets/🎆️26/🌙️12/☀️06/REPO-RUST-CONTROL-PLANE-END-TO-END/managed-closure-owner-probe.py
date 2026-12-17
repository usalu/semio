"""🧪 Run the managed closure laws from live Rust source with the frozen linked dependencies."""
from pathlib import Path
import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile

lane = Path(sys.argv[1]).resolve(strict=True)
source = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/selected_source.rs").resolve(strict=True)
rustc = Path(os.environ["SEMIO_SCOPED_INPUTS_RUSTC"]).resolve(strict=True)
sdk = os.environ.get("SEMIO_SCOPED_INPUTS_MACOS_SDK")
directories = sorted(folder for folder in lane.glob("*/*/out") if folder.is_dir())
link = []
if sdk:
    located = subprocess.run([rustc, "--print", "target-libdir"], capture_output=True, text=True, check=True)
    linker = Path(located.stdout.splitlines()[-1]).parent / "bin/rust-lld"
    link = ["-Zunstable-options", "-Clinker-flavor=darwin-lld", "-Clinker=" + str(linker)]
requirements = {
    "semio_framework_filesystem_workspace",
    "semio_framework_hash",
    "semio_framework_repo_graph_producer",
    "semio_framework_repo_library_build_graph",
    "serde_json",
}
def archive(crate, suffix=None):
    rows = [path for path in lane.glob(f"*/*/out/lib{crate}-*.rlib") if path.stem.endswith("-" + (suffix or path.parent.parent.name))]
    assert len(rows) == 1, f"Expected exactly one {crate} archive, got {rows}"
    return rows[0]

def dependencies(path):
    result = subprocess.run([rustc, "-Zls=root", path.with_suffix(".rmeta")], capture_output=True, text=True, check=True)
    return dict(re.findall(r"^\d+ (\w+)-([a-f0-9]+) hash ", result.stdout + "\n" + result.stderr, re.MULTILINE))

producer = "semio_framework_repo_graph_producer"
graph = "semio_framework_repo_library_build_graph"
artifacts = {graph: archive(graph)}
held = dependencies(artifacts[graph])
for crate in requirements - artifacts.keys() - {producer}:
    assert crate in held, f"Missing {crate} from graph metadata"
    artifacts[crate] = archive(crate, held[crate])
producer_archives = [path for path in lane.glob(f"*/*/out/lib{producer}-*.rlib") if path.stem.endswith("-" + path.parent.parent.name)]
if producer_archives:
    artifacts[producer] = archive(producer)
    producer_deps = dependencies(artifacts[producer])
    assert producer_deps["serde_json"] == held["serde_json"], "Producer and graph require the same serde JSON types"

def heads():
    observed = {}
    for branch in ("m", "native"):
        path = Path(".cache/b/g") / branch / "generations/current.json"
        if path.is_file():
            info = path.stat()
            observed[branch] = (info.st_dev, info.st_ino, info.st_mtime_ns, hashlib.sha256(path.read_bytes()).hexdigest())
    return observed

generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
try:
    with tempfile.TemporaryDirectory(prefix="managed-plan-", dir=generated) as work:
        scratch = Path(work).resolve()
        harness = scratch / "lib.rs"
        args = scratch / "args"
        exe = scratch / ("probe.exe" if os.name == "nt" else "probe")
        harness.write_text(f'#[path = "{source.as_posix()}"]\nmod selected_source;\n', encoding="utf-8")
        env = {**os.environ, "CARGO_PKG_VERSION": "0.1.0", "TMPDIR": str(scratch), "TMP": str(scratch), "TEMP": str(scratch)}
        if sdk:
            env["SDKROOT"] = str(Path(sdk).resolve(strict=True))
        search = ["-Ldependency=" + str(folder) for folder in directories]
        if producer not in artifacts:
            source_root = Path(json.loads((lane.parents[1] / "semio-snapshot-root.json").read_text())["root"])
            producer_source = source_root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🏭️native-producer/🦀️.rs"
            producer_deps = {key: archive(key, held[key]) for key in ("semio_framework_toml_syntax", "semio_framework_hash", "serde_json")}
            flags = ["--crate-type=rlib", "--emit=link,metadata", "--edition=2021", "--crate-name=" + producer,
                     "--out-dir", str(scratch), str(producer_source), *search]
            flags += [f"--extern={key}={item}" for key, path in producer_deps.items() for item in (path, path.with_suffix(".rmeta"))]
            args.write_text("\n".join(flags) + "\n", encoding="utf-8")
            subprocess.run([rustc, "@" + str(args)], check=True, env=env)
            artifacts[producer] = scratch / f"lib{producer}.rlib"
        flags = ["--test", "--edition=2021", "--crate-name=managed_overlay", "-o", str(exe), str(harness), *link]
        flags += search
        flags += [f"--extern={crate}={item}" for crate, artifact in sorted(artifacts.items()) for item in (artifact, artifact.with_suffix(".rmeta"))]
        args.write_text("\n".join(flags) + "\n", encoding="utf-8")
        subprocess.run([rustc, "@" + str(args)], check=True, env=env)
        before = heads()
        assert len(before) == 2, "Both physical public heads are required"
        status = subprocess.run([exe, "selected_source::tests::", "--include-ignored", "--nocapture"], check=False, env=env)
        assert heads() == before, "A public graph head moved"
        raise SystemExit(status.returncode)
finally:
    try:
        generated.rmdir()
    except OSError:
        pass
