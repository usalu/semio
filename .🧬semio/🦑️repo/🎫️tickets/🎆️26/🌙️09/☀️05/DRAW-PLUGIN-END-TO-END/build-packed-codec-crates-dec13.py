"""🎞️ Build the actual packed binary-source, DEFLATE, and codec crate boundaries."""
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile
import json
import re
import subprocess
import sys
import tomllib

workspace = Path.cwd().resolve()
ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
scene_plane = "--scene-plane" in sys.argv
name, checksum = (
    ("wgpu-mounted-canvas-candidate-contract-dec13.zip", "839e012df6c129d239970ca3a512d4c6dae61c25f8b827d3923ad9dd1939b19a")
    if scene_plane else
    ("wgpu-mounted-canvas-preparation-packed-dec13.zip", "b3636f4a8f38c78e2ab29258b8e6f773d52abab0a181b5fa886aec5104f6e6ae")
)
archive = generated / name
assert sha256(archive.read_bytes()).hexdigest() == checksum
modules = workspace / "🧰️framework/🔨️modules"
package = "📦️packages/🦀️rust"
packages = [
    modules / "🚪️io/🔢️binary/📥️source" / package,
    modules / "🗜️deflate" / package,
    modules / "🔲️pixels/🎞️codecs" / package,
]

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
if scene_plane:
    cache = workspace / ".cache/b/r/m/u/l/p43afb/debug/build"
    known_serde = cache / "serde/a902e48b691d4d54/out/libserde-a902e48b691d4d54.rlib"
    externs["serde"] = known_serde
    externs["semio_framework_replication"] = cache / "semio-framework-replication/48ae8a3453b81084/out/libprotocol-48ae8a3453b81084.rlib"
    externs["serde_json"] = cache / "serde_json/f02f1cc8e28e2438/out/libserde_json-f02f1cc8e28e2438.rlib"
with TemporaryDirectory(prefix="pc-", dir=generated) as scratch, ZipFile(archive) as stage:
    scratch = Path(scratch)
    hashes = json.loads(stage.read("stage.json"))["outputs"]
    visited = {}

    def stage_module(origin):
        origin = origin.resolve()
        if origin in visited:
            return visited[origin]
        rel = origin.relative_to(workspace).as_posix()
        local = scratch / f"m{len(visited)}.rs"
        visited[origin] = local
        if rel in hashes:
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
    argument_file.write_text(f"-L\ndependency={scratch}\n" + "".join(f"-L\n{path}\n" for path in search))
    def compile_package(root):
        manifest = tomllib.loads((root / "Cargo.toml").read_text())
        name = manifest["package"]["name"].replace("-", "_")
        edition = manifest["package"]["edition"]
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
                        "--cap-lints=allow", f"--edition={edition}", "--crate-name", name,
                        "@" + str(argument_file), *dependencies, str(source), "-o", str(binary)], check=True)
        externs[name] = binary
        print(name, binary.stat().st_size, flush=True)
        return binary
    for root in packages:
        compile_package(root)
    print("compiled module roots", len(visited), flush=True)
    if "--scene-plane-test" in sys.argv:
        test = ticket / "check-packed-canvas-scene-plane-dec13.rs"
        binary = scratch / ("scene-overlay.exe" if sys.platform=="win32" else "scene-overlay")
        crates = ("semio_ui_scene_doc", "semio_ui_scene_plane")
        dependencies = [arg for crate in crates for arg in ("--extern", f"{crate}={externs[crate]}")]
        subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2024", "--test",
                        "@"+str(argument_file), *dependencies, str(test), "-o", str(binary)], check=True)
        subprocess.run([str(binary), "--nocapture"], check=True)
