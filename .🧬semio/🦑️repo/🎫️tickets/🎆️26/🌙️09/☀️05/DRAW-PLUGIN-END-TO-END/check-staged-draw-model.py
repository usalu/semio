import json
import os
from pathlib import Path
import re
import subprocess
import sys

ticket, model, generated, lane = map(Path, sys.argv[1:5])
lane = (lane / "debug/build").resolve()
crate = os.environ.get("DRAW_STAGE_RUST_CRATE", "semio_s_artifact_draw_drawing_model")

def apply_checked_patch(patch):
    result = {}
    chunks = re.split(r"(?m)(?=^--- a/)", patch)
    for record in filter(None, chunks):
        rows = record.splitlines(keepends=True)
        path = Path(rows[0][len("--- a/"):].strip()).resolve()
        source = path.read_text().splitlines(keepends=True) if path.exists() else []
        output = []
        cursor = 0
        for line in rows[2:]:
            if line.startswith("@@"):
                start = max(0, int(re.match(r"@@ -(\d+)", line)[1]) - 1)
                output.extend(source[cursor:start])
                cursor = start
            elif line.startswith((" ", "-")):
                if source[cursor] != line[1:]:
                    raise ValueError(f"{path}:{cursor + 1} changed")
                if line[0] == " ":
                    output.append(source[cursor])
                cursor += 1
            elif line.startswith("+"):
                output.append(line[1:])
            else:
                raise ValueError(f"Unrecognized patch row: {line!r}")
        result[path] = "".join(output + source[cursor:])
    return result

staged = apply_checked_patch((ticket / os.environ.get("DRAW_STAGE_RUST_PATCH", "drawing-asset-blob-model.DRAFT.patch")).read_text())
module_pattern = re.compile(r'#\[path\s*=\s*"([^"]+)"\]\s*((?:pub(?:\([^)]*\))?\s+)?mod\s+\w+);')
include_pattern = re.compile(r'(include_str|include_bytes|include)!\("([^"]+)"\)(;?)')
def rewrite(path):
    source = staged[path] if path in staged else path.read_text()
    def includes(match):
        atom, relative, semicolon = match.groups()
        target = (path.parent / relative).resolve()
        if target in staged and atom == "include_str":
            return json.dumps(staged[target], ensure_ascii=False)
        if target in staged and atom == "include":
            return rewrite(target)
        return atom + "!(" + json.dumps(str(target), ensure_ascii=False) + ")" + semicolon
    source = include_pattern.sub(includes, source)
    def modules(match):
        relative, declaration = match.groups()
        target = (path.parent / relative).resolve()
        if target in staged:
            return f"{declaration} {{\n{rewrite(target)}\n}}"
        return f"#[path = {json.dumps(str(target), ensure_ascii=False)}]\n{declaration};"
    return module_pattern.sub(modules, source)

capture = json.loads((generated / "draw-blob-model-native.json").read_text())
root = next(u for u in capture["graph"]["units"] if u["name"].replace("-", "_") == crate and u["kind"] == "library")
fingerprints = tuple(lane.glob("*/*/fingerprint/lib-*"))
root_fp = next(p for p in fingerprints if p.name == f"lib-{crate}.json")
marks = {}
for path in fingerprints:
    if path.suffix != ".json":
        text = path.read_text(errors="ignore").strip()
        if re.fullmatch(r"[a-f0-9]{16}", text):
            marks[(path.name.removeprefix("lib-"), int.from_bytes(bytes.fromhex(text), "little"))] = path

rustc = subprocess.check_output(["rustup", "which", "--toolchain", "nightly-2026-07-20", "rustc"], text=True).strip()
fixture = Path(sys.argv[5]) if len(sys.argv)>5 else None
output = generated / ("draw-staged-snapshot-test" if fixture else os.environ.get("DRAW_STAGE_RUST_OUTPUT", "draw-stage-model.rmeta"))
command = [rustc, "--edition=2021", "--crate-name", crate, "--crate-type=bin" if fixture else "--crate-type=lib",
           "--emit=link" if fixture else "--emit=metadata", "-Cpanic=unwind", "-o", str(output), "-"]
for out in lane.glob("*/*/out"):
    command.extend(("-L", f"dependency={out}"))
for _, name, _, mark in json.loads(root_fp.read_text())["deps"]:
    out = marks[name, mark].parents[1] / "out"
    artifacts = [p for p in out.glob(f"lib{name}-*") if p.suffix in (".rmeta", ".dylib", ".dll", ".so")]
    artifact, = artifacts
    command.extend(("--extern", f"{name}={artifact}"))
    if fixture and artifact.suffix==".rmeta": command.extend(("--extern", f"{name}={artifact.with_suffix('.rlib')}"))

env = dict(os.environ)
env.update({key:value for key,value in root["compilerEnvironment"].items() if value is not None and key.startswith("CARGO_")})
source = rewrite((model / "🦀️.rs").resolve())
if fixture:
    source += "\n" + fixture.read_text()
proc = subprocess.run(command, input=source, text=True, env=env)
if proc.returncode==0 and fixture:
    proc = subprocess.run([str(output.resolve())])
raise SystemExit(proc.returncode)
