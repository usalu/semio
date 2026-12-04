"""Drive the owned native typecheck workflow with actual TypeScript and private generated outputs."""

from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

repo = Path(sys.argv[1]).absolute()
directory = Path.cwd().resolve()
ticket = Path(__file__).absolute().parent
cache_root = ticket / "🗑️generated"
modules = directory / "🧰️framework/🛍️products/🦑️repo/🔨️modules"
local = modules / "📚️library/🏗️build/🔬️typecheck/🏃️local/🔣️.json"
port = json.loads(local.read_text(encoding="utf-8"))["definitions"]["Port"]["const"]
tools = json.loads(subprocess.check_output(["repo", "--lang=en", "tools", "list", "--json"]))
bun = next(row["command"] for row in tools if row["id"] == "bun")
typescript = directory / "node_modules/typescript/lib/tsc.js"


def start(root, mode):
    workspace = root if mode == "wasm" else directory
    linked = mode in ("wasm", "checkout")
    specifier = "@fixture/wasm" if mode == "wasm" else "@semio-tech/framework-editor-rs"
    project = "🧰️framework/producer" if mode == "wasm" else "🧰️framework/🔨️modules/✍️editor/📦️packages/🦀️rust"
    if mode == "checkout":
        data = json.loads((directory / project / "📋️project.json").read_text(encoding="utf-8"))
        record, output = next((name, row) for name, target in data["targets"].items()
                              for row in target.get("metadata", {}).get("semio", {}).get("wasmPackageSourceV1", {}).get("compileOutputs", [])
                              if row["specifier"] == specifier)
        declared = {"specifier":specifier,"target":data["name"] + ":" + record,"record":project+"/.🧾️store/"+record+".json",
                    "declarations":output["declarations"]}
    else:
        declared = {"specifier":specifier,"target":"@fixture/wasm:wasm",
                    "record":project+"/.🧾️store/wasm.json","declarations":project+"/index.d.ts"}

    if mode == "wasm":
        (root / "package.json").write_text('{"workspaces":[]}', encoding="utf-8")
        (root / "📋️project.json").write_text("{}", encoding="utf-8")
        shim = root / "node_modules/typescript/lib/tsc.js"
        shim.parent.mkdir(parents=True)
        shim.touch()
        metadata = root / "🧰️framework/producer/📋️project.json"
        metadata.parent.mkdir(parents=True)
        outputs = [{"specifier":"@fixture/wasm","declarations":"🧰️framework/producer/index.d.ts"}]
        target = {"metadata":{"semio":{"wasmPackageSourceV1":{"compileOutputs":outputs}}}}
        metadata.write_text(json.dumps({"name":"@fixture/wasm","targets":{"wasm":target}}), encoding="utf-8")
    source, output = root / "source.ts", root / "out/index.ts"
    output.parent.mkdir()
    source.write_text('import {value} from "./out/index"; export const good: boolean = value;\n', encoding="utf-8")
    if linked:
        source.write_text('import {value} from ' + json.dumps(specifier) + '; export const good: boolean = value;\n', encoding="utf-8")
    output.write_text('export const value = "old";\n', encoding="utf-8")
    os.utime(output, ns=(1_000_000_000, 1_000_000_000))
    os.utime(source, ns=(2_000_000_000, 2_000_000_000))
    source_name = source.relative_to(workspace).as_posix()
    output_directory = output.parent.relative_to(workspace).as_posix()
    physical_cache = root / "cache" / sha256(str(workspace).encode()).hexdigest()[:12]
    env = {**os.environ, "SEMIO_TYPECHECK_CACHE": str(root / "cache")}
    targets = ["fixture:build"]
    requests, compiles = [], []
    notices = []
    cached_result = {}
    projected_at = None

    def compile_source():
        result = subprocess.run([bun, typescript, "--noEmit", "--pretty", "false", "--strict", "--skipLibCheck",
                                 "--types", "node", source], cwd=workspace, capture_output=True, text=True, timeout=30)
        compiles.append(result.returncode)
        return {"version":1,"error":None,"status":result.returncode,"output":result.stdout+result.stderr}

    with subprocess.Popen([repo, port["argument"]], cwd=workspace, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          stderr=subprocess.PIPE, text=True, encoding="utf-8") as child:
        try:
            assert child.stdout.readline().strip() == port["ready"], child.stderr.read()
            def send(payload):
                child.stdin.write(json.dumps(payload) + "\n")
                child.stdin.flush()

            send({"version":1,"cache":str(physical_cache),"language":"en","noImporters":True,"allErrors":False,
                  "declarations":False,"live":str(workspace),"directory":str(workspace),"paths":[str(source)]})
            for _ in range(40):
                frame = json.loads(child.stdout.readline())
                kind = frame["kind"]
                if kind == "notice":
                    notices.append(frame["line"])
                    continue
                requests.append(kind)
                answer = {"version":1,"error":None}
                match kind:
                    case "record":
                        assert frame["files"] == [source_name]
                    case "prepare":
                        answer["discoverWasm"] = True
                        answer["candidates"] = [{
                            "roots":[output_directory], "patterns":[], "sources":[source_name],
                            "asked":0,"target":targets[0],
                        }] if mode == "stale" else []
                    case "produce-stale":
                        assert frame["rows"] == [{"target":targets[0],"newestInput":2000}]
                        output.write_text('export const value = true;\n', encoding="utf-8")
                    case "compile":
                        answer = compile_source()
                        projected_at = time.monotonic()
                    case "missing":
                        assert frame["wasm"] == ([declared] if linked else []), frame
                        if linked and projected_at is not None:
                            print(mode, "WASM index plus protocol", round((time.monotonic() - projected_at) * 1000, 2), "ms", flush=True)
                        answer.update(retry=False, paths={})
                    case "imported":
                        assert frame["diagnostics"][0]["code"] == ("TS2307" if linked else "TS2322")
                        if linked:
                            answer.update(targets=[], roots=[])
                        else:
                            answer.update(targets=targets, roots=[output_directory])
                    case "produce-imported":
                        assert frame["targets"] == targets
                        if mode == "changed":
                            output.write_text('export const value = true;\n', encoding="utf-8")
                    case "result":
                        cached_result = frame["result"]
                        break
                    case "refusal":
                        raise RuntimeError(frame["line"])
                    case _:
                        raise RuntimeError(frame)
                send(answer)
            assert cached_result["status"] == ("failed" if mode in ("unchanged", "wasm", "checkout") else "passed"), cached_result
            assert compiles == {"stale":[0],"changed":[2,0],"unchanged":[2],"wasm":[2],"checkout":[2]}[mode], compiles
            assert any("WASM" in notice for notice in notices) == linked, notices
            assert child.wait(timeout=5) == 0, child.stderr.read()
            return requests
        finally:
            if child.poll() is None:
                child.kill()

for mode, expected in {
    "stale":["record","prepare","produce-stale","compile","missing","result"],
    "changed":["record","prepare","compile","missing","imported","produce-imported","compile","result"],
    "unchanged":["record","prepare","compile","missing","imported","produce-imported","result"],
    "wasm":["record","prepare","compile","missing","imported","result"],
    "checkout":["record","prepare","compile","missing","imported","result"],
}.items():
    with tempfile.TemporaryDirectory(prefix="o", dir=cache_root) as area:
        actual = start(Path(area), mode)
        assert actual == expected, actual
        print(mode, " → ".join(actual))
