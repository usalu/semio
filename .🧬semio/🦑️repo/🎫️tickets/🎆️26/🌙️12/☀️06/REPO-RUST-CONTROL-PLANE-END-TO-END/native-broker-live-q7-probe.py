"""🛰️ Verify the exact frozen broker socket test against q7-emitted dependency identities."""
import json
import os
from pathlib import Path
import stat
import subprocess
import sys
import tempfile
import tomllib

ticket = Path(__file__).parent.resolve()
compiler, sdk, producer, lane = (Path(arg).resolve(strict=True) for arg in sys.argv[1:5])
workspace = Path.cwd()
rows = {}
profiles = {}
needle = '{"reason":"compiler-artifact"'
decoder = json.JSONDecoder()
with producer.open(encoding="utf-8", errors="replace") as log:
    for line in log:
        if needle not in line:
            continue
        row, _ = decoder.raw_decode(line[line.index(needle):])
        for rendered in row["filenames"]:
            path = Path(rendered)
            suffix = path.suffix
            if suffix not in (".rlib", ".rmeta", ".dylib", ".so", ".dll") or not path.is_relative_to(lane):
                continue
            assert path.stem.startswith("lib") or suffix == ".dll", path
            stem = path.stem.removeprefix("lib")
            entry = rows.setdefault(stem, {})
            profiles[stem] = row["profile"]["opt_level"]
            assert suffix not in entry or entry[suffix] == path, (stem, suffix)
            entry[suffix] = path

base = workspace / "🧰️framework/🛍️products/🦑️repo/🔨️modules/" / "📚️library"
custody = base / "⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🔒️custody"
status = base / "🏗️build/🧹️cache-gc/📋️status/🎬️tasks"
custody_name = "semio_framework_repo_cache_custody"
status_name = "semio_framework_repo_task_cache_status"
parts = {}

def registration(name, profile=None):
    choices = [(stem, mapping) for stem, mapping in rows.items()
               if stem.rpartition("-")[0] == name and ".rmeta" in mapping and ".rlib" in mapping
               and (profile is None or profiles.get(stem) == profile)]
    if len(choices) != 1:
        raise SystemExit(f"waiting for unique emitted {name}: {len(choices)}")
    stem, mapping = choices[0]
    return stem, mapping

def stamp(path):
    facts = path.lstat()
    assert stat.S_ISREG(facts.st_mode) and not path.is_symlink() and path.resolve(strict=True) == path, path
    return (facts.st_dev, facts.st_ino, facts.st_size, facts.st_mtime_ns, facts.st_ctime_ns)

def pinned(path):
    before = stamp(path)
    assert parts.setdefault(path, before) == before, path
    return path

target_lib = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
emitted = {}
macros = {}
for stem, mapping in rows.items():
    name = stem.rpartition("-")[0]
    if ".rmeta" in mapping:
        receipt = mapping[".rmeta"].with_suffix(".rmeta.semio-deps")
        if receipt.is_file():
            observed = json.loads(receipt.read_bytes())
            emitted.setdefault((name, observed["svh"]), []).append(mapping)
    else:
        macros.setdefault(name, []).append(mapping)

def closure(mapping):
    metadata = pinned(mapping[".rmeta"])
    sidecar = pinned(metadata.with_suffix(".rmeta.semio-deps"))
    data = json.loads(sidecar.read_bytes())
    assert data["version"] == 1
    selected = {}
    directories = set()
    for stem, svh in data["dependencies"]:
        name = stem.rpartition("-")[0]
        if any((target_lib / f"lib{stem}{kind}").is_file() for kind in (".rmeta", ".rlib", ".dylib")):
            continue
        matches = emitted.get((name, svh)) or macros.get(name, [])
        assert len(matches) == 1, (stem, svh, [list(m.values()) for m in matches])
        paths = matches[0]
        metadata = paths.get(".rmeta")
        if metadata:
            observed = json.loads(pinned(metadata.with_suffix(".rmeta.semio-deps")).read_bytes())
            assert observed["svh"] == svh, stem
        for path in paths.values():
            directories.add(pinned(path).parent)
        selected[stem] = paths
    return selected, directories

def dependencies(path):
    data = tomllib.loads((path / "📦️packages/🦀️rust/Cargo.toml").read_text())
    target = data.get("target", {}).get('cfg(target_os = "macos")', {})
    return tuple(name.replace("-", "_") for name in dict.fromkeys(data["dependencies"] | target.get("dependencies", {})))

def arguments(path, closed, overrides):
    links = []
    for name in dependencies(path):
        if name in overrides:
            links += [f"--extern={name}={entry}" for entry in overrides[name]]
            continue
        matches = {tuple(sorted(artifacts.items())) for stem, artifacts in closed.items() if stem.rpartition("-")[0] == name}
        assert len(matches) == 1, (name, len(matches))
        libraries = dict(next(iter(matches)))
        assert ".rmeta" in libraries and ".rlib" in libraries, name
        links += [f"--extern={name}={pinned(libraries[kind])}" for kind in (".rmeta", ".rlib")]
    return links

def paths(directories):
    return ["-Ldependency=" + str(directory) for directory in sorted(directories)]


broker = workspace / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker"
broker_name = "semio_framework_repo_cargo_broker"
stem, direct = registration(broker_name)
closed, search = closure(direct)
search.update(pinned(path).parent for path in direct.values())
if "--ready" in sys.argv[5:]:
    print(f"broker dependency closure ready with {len(parts)} emitted files")
    raise SystemExit(0)
test = "tests::socket::heartbeat_keeps_an_admitted_booking_and_malformed_heartbeat_releases_it"
if len(sys.argv) == 6 and sys.argv[5].startswith("--test="):
    test = sys.argv[5].removeprefix("--test=")
else:
    assert len(sys.argv) == 5
linker = target_lib.parent / "bin/rust-lld"
with tempfile.TemporaryDirectory(prefix="bh-", dir=ticket / "🗑️generated") as temporary:
    private = Path(temporary)
    aliases = private / "d"
    aliases.mkdir()
    for internal, artifacts in closed.items():
        for kind, path in artifacts.items():
            (aliases / f"lib{internal}{kind}").symlink_to(path)
    env = {**os.environ, "SDKROOT": str(sdk), "TMPDIR": temporary, "TMP": temporary, "TEMP": temporary,
           "CARGO_MANIFEST_DIR": str(broker / "📦️packages/🦀️rust")}
    executable = private / "broker-test"
    options = [compiler, "--edition=2021", "-Cdebuginfo=0", "-Copt-level=0", "-Cmetadata=brokerheartbeat",
               "--crate-name", broker_name, "--test", broker / "🦀️.rs", "-o", executable,
               "-Zunstable-options", "-Clinker-flavor=darwin-lld", "-Clinker=" + str(linker),
               *paths({aliases}), *arguments(broker, closed, {})]
    subprocess.run(options, check=True, env=env)
    listed = subprocess.check_output([executable, "--list"], text=True, env=env)
    assert test + ": test" in listed, listed
    result = subprocess.run([executable, test, "--exact", "--nocapture"], check=True, text=True, capture_output=True, env=env)
    print(result.stdout)
    assert "1 passed; 0 failed" in result.stdout, result.stdout
    assert all(stamp(path) == facts for path, facts in parts.items())
