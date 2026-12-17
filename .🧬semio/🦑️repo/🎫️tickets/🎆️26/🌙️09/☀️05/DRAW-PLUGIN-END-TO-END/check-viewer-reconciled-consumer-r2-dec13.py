"""🖼️ Type-check staged surface owners with the available matching native ABI."""

import hashlib
import json
import os
import re
import subprocess
import sys
import tomllib
import zipfile
from pathlib import Path


ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
checkout = Path.cwd()
lane = checkout / ".cache/b/r/m/u/l/p43afb/debug/build"
rustc = ["repo", "tools", "exec", "--light", "rustc", "--"]
drawing = checkout / "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any"
role = "viewer"
assert role in ("editor", "viewer", "editor-canvas", "editor-visual")
location = drawing / ("👁️viewer" if role == "viewer" else "✏️editor")
manifest = location / "📦️packages/🦀️rust/Cargo.toml"
if role == "editor-canvas":
    editor = tomllib.loads(manifest.read_text())
    workspace = (manifest.parent / editor["package"]["workspace"]).resolve()
    dependencies = tomllib.loads((workspace / "Cargo.toml").read_text())["workspace"]["dependencies"]
    package = dependencies["semio-s-artifact-draw-drawing-editor-tool"]
    manifest = workspace / package["path"] / "Cargo.toml"
cargo = tomllib.loads(manifest.read_text())
workspace = (manifest.parent / cargo["package"]["workspace"]).resolve()
workspace_dependencies = tomllib.loads((workspace / "Cargo.toml").read_text())["workspace"]["dependencies"]
entry_live = (manifest.parent / cargo["lib"]["path"]).resolve()
name = cargo["package"]["name"].replace("-", "_")
out = generated / "vfconsumer"
out.mkdir(exist_ok=True)
baseline, = (lane / name.replace("_", "-")).glob(f"*/out/lib{name}-*.rmeta")
prefixes = subprocess.check_output([*rustc, "-Zls=all", str(baseline)], text=True)
artifacts = {}
for crate, code in re.findall(r"^\d+ (\w+)-([0-9a-f]+) hash ", prefixes, re.M):
    root_path = lane / crate.replace("_", "-") / code / "out"
    for suffix in (".rmeta", ".dylib", ".dll", ".so"):
        artifact = root_path / f"lib{crate}-{code}{suffix}"
        if artifact.is_file():
            artifacts[crate] = artifact
            break
search = (generated / "draw-worker-real.rsp").read_text().splitlines()
args = [token for i, current in enumerate(search[:-1]) if current == "-L" for token in ("-L", search[i+1])]
scene_abi = generated / os.environ.get("DRAW_PAIR_ABI", "vpair")
if scene_abi:
    scene_abi = Path(scene_abi).resolve()
    assert scene_abi.is_relative_to(generated)
    args.extend(("-L", "dependency=" + str(scene_abi)))
    args.extend(("-L", "dependency=" + str(generated / "vpr2")))

missing = []
for raw_alias, original in cargo["dependencies"].items():
    if original.get("optional", False) or original.get("target"):
        continue
    in_workspace = original.get("workspace", False)
    item = workspace_dependencies.get(raw_alias, original) if in_workspace else original
    alias = raw_alias.replace("-", "_")
    package = item.get("package", raw_alias).replace("-", "_")
    crate = package
    if "path" in item:
        dependency = (workspace if in_workspace else manifest.parent) / item["path"] / "Cargo.toml"
        if dependency.is_file():
            crate = tomllib.loads(dependency.read_text()).get("lib", {}).get("name", package)
    if "package" not in item:
        alias = crate
    if scene_abi and (scene_abi / f"lib{crate}.rmeta").is_file():
        artifact = scene_abi / f"lib{crate}.rmeta"
        assert artifact.is_file(), artifact
    else:
        artifact = artifacts.get(crate)
    if artifact is None:
        candidates = sorted((lane / package.replace("_", "-")).glob(f"*/out/lib{crate}-*.rmeta"))
        if len(candidates) != 1:
            missing.append(alias)
            continue
        artifact = candidates[0]
    args.extend(("--extern", f"{alias}={artifact}"))
if missing:
    print("Unavailable cached externs (a reference to one will fail):", ", ".join(missing), flush=True)

staged = {}
inputs = ("draw-viewer-paired-consumer-dec12.zip",)
assert hashlib.sha256((generated / inputs[0]).read_bytes()).hexdigest() == "f668a49dd6f0121a8927fb5214d80ba58b7cb922fc9409abdffc61cd531583af"
for required_abi in ("semio_plugin", "semio_s_artifact_draw_drawing_scene_mounted"):
    assert (scene_abi / f"lib{required_abi}.rmeta").is_file()
if role == "editor-visual":
    inputs = ("draw-mounted-surface-callers-dec12.zip",)
for archive in inputs:
    with zipfile.ZipFile(generated / archive) as source:
        for member in source.namelist():
            if member.startswith("tree/"):
                path = checkout / member.removeprefix("tree/")
                if path.is_relative_to(location):
                    staged[path] = source.read(member).decode()
if role == "editor-visual":
    caller = location / "🖥️play-app/🦀️.rs"
    captured = staged[caller]
    live = caller.read_text()
    for feature in (
        "DRAWING_PLAY_BODY_COMPOSITE => semio_s_artifact_draw_drawing_scene_mounted::with_visual",
        '"vector:out" => semio_s_artifact_draw_drawing_scene_mounted::with_visual',
        "semio_s_artifact_draw_drawing_scene_mounted::reconcile(Some(doc.render_operation())",
    ):
        line, = [line for line in captured.splitlines() if feature in line]
        assert live.splitlines().count(line) == 1, feature
    staged[caller] = live

path_syntax = re.compile(r'#\[path\s*=\s*"([^"]+)"\]')
source_names = {}
used = {}
def rewrite(path):
    if path in source_names:
        return source_names[path]
    original = staged.get(path)
    body = original if original is not None else path.read_text()
    if original is not None:
        used[path] = hashlib.sha256(body.encode()).hexdigest()
    filename = out / f"s{len(source_names):03d}.rs"
    source_names[path] = filename
    def absolute(match):
        child = (path.parent / match[1]).resolve()
        target = rewrite(child) if child in staged or child.suffix == ".rs" and child.is_file() else child
        return f"#[path = {json.dumps(str(target), ensure_ascii=False)}]"
    def include(match):
        child = (path.parent / match[2]).resolve()
        if match[1] == "include" and (child in staged or child.is_file()):
            child = rewrite(child)
        return f"{match[1]}!({json.dumps(str(child), ensure_ascii=False)})"
    body = path_syntax.sub(absolute, body)
    body = re.sub(r'(include|include_bytes|include_str)!\("([^"]+)"\)', include, body)
    filename.write_text(body)
    return filename

entry = rewrite(entry_live)
required = [location / "🖥️play-app/🦀️.rs"] if role in ("editor", "editor-visual") else [location / relative for relative in (
    "🦀️.rs", "🎭️modes/👁️view/🪟️windows/🖼️canvas/🦀️.rs",
)]
if role == "editor-canvas":
    required = [location / "🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs"]
assert all(path in used for path in required), required
artifact = out / f"lib{name}.rmeta"
command = [*rustc, "--edition=2024", "--crate-type=lib", "--crate-name", name, "-A", "warnings",
           "--emit=metadata", "-Zno-codegen", "-o", str(artifact), str(entry), *args]
environment = {**os.environ, "TMPDIR": str(out), "CARGO_MANIFEST_DIR": str(manifest.parent)}
configured = cargo.get("features", {})
if "default" in configured:
    for feature in ["default", *configured["default"]]:
        command.extend(("--cfg", f'feature="{feature}"'))
print(f"Checking {name} with {len(used)} staged inputs and {len(source_names)} scoped modules", flush=True)
response = out / "compile.rsp"
response.write_text("\n".join(command[len(rustc):]) + "\n")
subprocess.run([*rustc, "@" + str(response)], env=environment, check=True)
print(json.dumps({str(path.relative_to(checkout)): sha for path, sha in used.items()}, ensure_ascii=False))
print(artifact)
