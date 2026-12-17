"""🎞️ Build the actual packed binary-source, DEFLATE, and codec crate boundaries."""
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile
import json
import re
import subprocess
import sys
import shutil
import tomllib

workspace = Path.cwd().resolve()
ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
scene_plane = "--scene-plane" in sys.argv
name, checksum = ("wgpu-canvas-native-maintenance-integrated-dec13.zip", "6dd4ecff0afa3836c2681e340d4845dbd81ac67748ed676149543564b927ea2c")
archive = generated / name
assert sha256(archive.read_bytes()).hexdigest() == checksum
modules = workspace / "🧰️framework/🔨️modules"
package = "📦️packages/🦀️rust"
packages = [modules / "🚪️io/🔢️binary/📥️source" / package]

if scene_plane:
    scenes = modules / "🖱️ui/🎬️scene/🎬️scenes"
    packages = [scenes / "📜️doc" / package, scenes / "🖼️plane" / package]
if "--prepared" in sys.argv or "--prepared-staging" in sys.argv:
    prepared = modules / "🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared"
    packages.append(prepared / "📤️staging" / package)
    if "--prepared" in sys.argv:
        packages.append(prepared / package)

options = (generated / "canvas-parked-frame-dispatch-test.rsp").read_text().splitlines()
search = [entry for entry in options if entry.startswith("dependency=")]
externs = {entry.split("=", 1)[0]: (workspace / entry.split("=", 1)[1]).absolute()
           for entry in options if entry.endswith(".rlib") and "=" in entry}
cache = workspace / ".cache/b/r/m/u/l/p43afb/debug/build"
externs["serde"] = cache / "serde/a902e48b691d4d54/out/libserde-a902e48b691d4d54.rlib"
externs["serde_json"] = cache / "serde_json/f02f1cc8e28e2438/out/libserde_json-f02f1cc8e28e2438.rlib"
externs["semio_framework_value_derive"] = cache / "semio-framework-value-derive/e2ef943e344050f6/out/libsemio_framework_value_derive-e2ef943e344050f6.dylib"
externs["bytemuck"] = generated / "canvas-bytemuck-boundary/libbytemuck.rlib"
for prior in (generated / "canvas-native-bin-boundary").glob("lib*.rlib"):
    externs.setdefault(prior.stem.removeprefix("lib"), prior)
externs["semio_framework_job_payload"] = cache / "semio-framework-job-payload/d7a2d4de2a341201/out/libsemio_framework_job_payload-d7a2d4de2a341201.rlib"
consumer = cache / "semio-ui-scene-pass/3b262b99252173af/out/libsemio_ui_scene_pass-3b262b99252173af.rmeta"
metadata = subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "-Zls=root", str(consumer)], text=True, capture_output=True, check=True).stdout
for dep, abi in re.findall(r"(?m)^\d+ ([A-Za-z0-9_]+)-([0-9a-f]{16}) hash ", metadata):
    matches = list(cache.glob(f"*/*/out/lib{dep}-{abi}.rlib")) + list(cache.glob(f"*/*/out/lib{dep}-{abi}.dylib"))
    if len(matches) == 1:
        externs[dep] = matches[0]
if scene_plane:
    cache = workspace / ".cache/b/r/m/u/l/p43afb/debug/build"
    known_serde = cache / "serde/a902e48b691d4d54/out/libserde-a902e48b691d4d54.rlib"
    externs["serde"] = known_serde
    externs["semio_framework_replication"] = cache / "semio-framework-replication/48ae8a3453b81084/out/libprotocol-48ae8a3453b81084.rlib"
    externs["serde_json"] = cache / "serde_json/f02f1cc8e28e2438/out/libserde_json-f02f1cc8e28e2438.rlib"
with TemporaryDirectory(prefix="pc-", dir=generated) as scratch, ZipFile(archive) as stage:
    scratch = Path(scratch)
    hashes = json.loads(stage.read("stage.json"))["outputs"]
    overrides = json.loads((generated / "prepared-real-ledger-overrides.json").read_text())
    visited = {}

    def stage_module(origin):
        origin = origin.resolve()
        if origin in visited:
            return visited[origin]
        rel = origin.relative_to(workspace).as_posix()
        local = scratch / f"m{len(visited)}.rs"
        visited[origin] = local
        if rel in overrides:
            data = (generated / overrides[rel]).read_bytes()
        elif rel in hashes:
            data = stage.read("tree/" + rel)
            assert sha256(data).hexdigest() == hashes[rel]
        else:
            data = origin.read_bytes()
        def absolute(match):
            path = (origin.parent / match[2]).resolve()
            if not path.is_file() and path.relative_to(workspace).as_posix() not in hashes:
                return match[0]
            target = stage_module(path) if match[1] == "path" or match[1] == "include!" else path
            return match[0].replace(match[2], target.as_posix(), 1)
        source = re.sub(r'(path|include!|include_str!|include_bytes!)\s*(?:=|\()\s*"([^"]+)"', absolute, data.decode())
        local.write_text(source)
        return local

    argument_file = scratch / "search.rsp"
    argument_file.write_text(f"-L\ndependency={scratch}\n-L\ndependency={generated / 'canvas-native-bin-boundary'}\n-L\ndependency={generated / 'canvas-bytemuck-boundary'}\n-L\ndependency={generated / 'canvas-native-ledger-boundary'}\n" + "".join(f"-L\n{path}\n" for path in search))
    def compile_package(root):
        print("resolve", root, flush=True)
        manifest = tomllib.loads((root / "Cargo.toml").read_text())
        name = manifest["package"]["name"].replace("-", "_")
        edition = manifest["package"]["edition"]
        if isinstance(edition, dict): edition = tomllib.loads((workspace / "Cargo.toml").read_text())["workspace"]["package"]["edition"]
        dependencies = []
        for dependency, detail in manifest.get("dependencies", {}).items():
            if isinstance(detail, dict) and detail.get("optional", False):
                continue
            crate = dependency.replace("-", "_")
            actual = detail.get("package", dependency).replace("-", "_") if isinstance(detail, dict) else crate
            path = externs.get(actual)
            if path is None:
                cached = {p for item in search for p in Path(item.split("=", 1)[1]).glob(f"lib{actual}-*.rlib")}
                if len(cached) == 1:
                    (path,) = cached
                elif isinstance(detail, dict) and "path" in detail:
                    path = compile_package((root / detail["path"]).resolve())
                else:
                    raise RuntimeError(f"No unique cached ABI for {dependency}: {sorted(cached)}")
                externs[actual] = path
            assert path.is_file(), path
            metadata = path.with_suffix(".rmeta")
            if metadata.is_file():
                dependencies.extend(("--extern", f"{crate}={metadata}"))
            dependencies.extend(("--extern", f"{crate}={path}"))
        source = stage_module(root / manifest["lib"]["path"])
        binary = scratch / f"lib{name}.rlib"
        subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--crate-type=rlib",
                        "--cap-lints=allow", "--emit=metadata,link", f"--edition={edition}", "--crate-name", name,
                        "@" + str(argument_file), *dependencies, str(source), "-o", str(binary)], check=True)
        externs[name] = binary
        destination = generated / "canvas-native-ledger-boundary"
        destination.mkdir(exist_ok=True)
        shutil.copy2(binary, destination / binary.name)
        metadata = binary.with_suffix(".rmeta")
        if metadata.exists(): shutil.copy2(metadata, destination / metadata.name)
        print(name, binary.stat().st_size, flush=True)
        return binary
    for root in packages:
        compile_package(root)
    print("compiled module roots", len(visited), flush=True)
