import hashlib
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import tomllib

PACKAGE = "semio-hub-stdio-pdf-1-7-editors-component"
ARTIFACT = PACKAGE.replace("-", "_") + ".wasm"
WASM_COMPONENT_MAGIC = b"\x00asm\x0d\x00\x01\x00"

def file_hash(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()

def stage_files(stage):
    tree = stage / "tree"
    files = {path.relative_to(tree).as_posix(): file_hash(path)
             for path in tree.rglob("*") if path.is_file() and not path.is_symlink()}
    if not files:
        raise ValueError("the isolated stage has no tracked source bytes")
    return files

def copy_component(source, destination):
    digest = hashlib.sha256()
    with source.open("rb") as original, destination.open("xb") as copy:
        before = os.fstat(original.fileno())
        header = original.read(8)
        if header != WASM_COMPONENT_MAGIC:
            raise ValueError("Cargo emitted a file without the Wasm component version")
        digest.update(header)
        copy.write(header)
        while chunk := original.read(1024 * 1024):
            digest.update(chunk)
            copy.write(chunk)
        after = os.fstat(original.fileno())
        fields = ("st_dev", "st_ino", "st_size", "st_mtime_ns")
        if any(getattr(before, field) != getattr(after, field) for field in fields) or copy.tell() != before.st_size:
            raise ValueError("compiler artifact changed while capturing its immutable bytes")
    value = digest.hexdigest()
    if file_hash(destination) != value:
        raise ValueError("retained bytes do not match the compiler artifact")
    return {"size": before.st_size, "sha256": value}

def select_artifact(message, overlay):
    if message.get("reason") != "compiler-artifact":
        return None
    target = message.get("target", {})
    if target.get("name") != PACKAGE.replace("-", "_") or "cdylib" not in target.get("crate_types", []):
        return None
    manifest = Path(message.get("manifest_path", "")).resolve()
    if not manifest.is_relative_to(overlay / "🌎️hub"):
        raise ValueError("editor artifact build had a foreign manifest")
    package = tomllib.loads(manifest.read_text())["package"]["name"]
    if package != PACKAGE:
        raise ValueError("compiler artifact package does not match the requested PDF editor")
    paths = [Path(name) for name in message.get("filenames", []) if Path(name).name == ARTIFACT]
    if len(paths) != 1 or not paths[0].is_absolute() or "wasm32-wasip2" not in paths[0].parts:
        raise ValueError("the editor compile did not identify one exact Wasm target artifact")
    return paths[0], manifest, bool(message.get("fresh"))

def require_short(path):
    if len(str(path.absolute()).encode("utf-16-le")) // 2 > 256:
        raise ValueError(f"capture path exceeds the workspace path budget: {path}")

def run(ticket, stage, output):
    output = output.resolve()
    generated = (ticket / "🗑️generated").resolve()
    if stage.parent.resolve() != generated or not output.is_relative_to(generated):
        raise ValueError("capture must use this ticket's generated stage and output")
    sources_before = stage_files(stage)
    manifest_before = file_hash(stage / "stage.json")
    require_short(output / "component.wasm")
    require_short(output / "build-proof.json")
    output.mkdir()
    command = [
        "repo", "stage", "cargo", str(stage), "--store=isolated", "--configuration=prototype", "--",
        "build", "--manifest-path", "🌎️hub/Cargo.toml", "-p", PACKAGE, "--lib",
        "--target", "wasm32-wasip2", "--profile", "prototype", "--message-format=json-render-diagnostics",
    ]
    overlay, observed, success = None, None, False
    proof = output / "build-proof.json"
    try:
        with subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, bufsize=1) as child:
            def cancel(signum, _):
                child.send_signal(signum)
            original = {key: signal.signal(key, cancel) for key in (signal.SIGINT, signal.SIGTERM)}
            try:
                for line in child.stdout:
                    if match := re.match(r"^\[stage\] overlay (.+?) \(", line):
                        overlay = Path(match.group(1)).resolve()
                    if not line.startswith("{"):
                        print(line, end="", flush=True)
                        continue
                    try:
                        message = json.loads(line)
                    except json.JSONDecodeError:
                        print(line, end="", flush=True)
                        continue
                    if message.get("reason") == "compiler-message":
                        rendered = message.get("message", {}).get("rendered")
                        if rendered:
                            print(rendered, end="", flush=True)
                    if message.get("reason") == "build-finished":
                        success = message.get("success") is True
                    if overlay is None:
                        continue
                    selected = select_artifact(message, overlay)
                    if selected:
                        if observed:
                            raise ValueError("the staged compile reported multiple editor artifacts")
                        source, manifest, fresh = selected
                        attributes = copy_component(source, output / "component.wasm")
                        observed = {**attributes, "compilerPath": str(source), "manifest": str(manifest), "fresh": fresh}
                status = child.wait()
            except Exception:
                child.terminate()
                raise
            finally:
                for key, handler in original.items():
                    signal.signal(key, handler)
        if status != 0 or not success or not observed or not overlay:
            raise ValueError(f"successful, observed staged editor artifact required (exit {status})")
        for relative, expected in sources_before.items():
            path = overlay / relative
            if not path.is_file() or file_hash(path) != expected:
                raise ValueError(f"built overlay source differs from staged bytes: {relative}")
        if stage_files(stage) != sources_before or file_hash(stage / "stage.json") != manifest_before:
            raise ValueError("stage changed during artifact capture")
        receipt = {"version": 1, "kind": "isolated-staged-pdf-editor",
                   "package": PACKAGE, "target": "wasm32-wasip2", "command": command,
                   "overlay": str(overlay), "stagedManifestSha256": manifest_before,
                   "stagedSources": sources_before, "artifact": observed}
        with proof.open("x", encoding="utf-8") as file:
            json.dump(receipt, file, ensure_ascii=False, indent=2)
            file.write("\n")
        print(proof)
    except Exception:
        if not proof.exists():
            (output / "component.wasm").unlink(missing_ok=True)
        raise

if __name__ == "__main__":
    run(*map(Path, sys.argv[1:]))
