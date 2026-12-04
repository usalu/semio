"""🧪 Run paired public typecheck requests with different selected files and one cache."""
import json
import os
from pathlib import Path
import subprocess
import sys
import time

binary, area = map(Path, sys.argv[1:3])
root = Path.cwd().resolve()
area.mkdir(parents=True, exist_ok=True)
environment = dict(os.environ, SEMIO_LANGUAGE="en", SEMIO_REPO_PROFILE="1",
                   SEMIO_SOURCE_SNAPSHOT_MODE="off", SEMIO_TOOL_REPO=str(binary),
                   SEMIO_TYPECHECK_CACHE=str(area / "cache"))
inputs = {"a": "export const a: number = 1;\n", "b": "export const b: number = false;\n"}
workers = {}
started = time.monotonic()
for name, text in inputs.items():
    source = area / (name + ".ts")
    source.write_text(text)
    with (area / (name + ".json")).open("wb") as out, (area / (name + ".log")).open("wb") as err:
        workers[name] = subprocess.Popen([binary, "typecheck", "--local", "--no-importers", "--json", source],
                                         env=environment, cwd=root, stdout=out, stderr=err)
try:
    outputs = {}
    for name, child in workers.items():
        status = child.wait(timeout=400)
        notes = (area / (name + ".log")).read_text()
        assert "typecheck.native-local.served" in notes, (name, status, notes[-3000:])
        assert "typecheck.native-compiler.served" in notes, (name, status, notes[-3000:])
        result = json.loads((area / (name + ".json")).read_text())
        assert status == (0 if name == "a" else 1), (name, status, result)
        assert result["status"] == ("passed" if name == "a" else "failed"), result
        assert result["files"] == 1, result
        assert [row["code"] for row in result["diagnostics"]] == ([] if name == "a" else ["TS2322"]), result
        outputs[name] = {"status": status, "diagnostics": [row["code"] for row in result["diagnostics"]]}
    configs = {Path(value).name for config in (area / "cache").glob("*/*.tsconfig.json")
               for value in json.loads(config.read_text())["files"]}
    assert configs == {"a.ts", "b.ts"}, configs
    assert not list((area / "cache").glob("*/.tc-*.tsbuildinfo"))
    print(json.dumps({"paired": outputs, "elapsedMilliseconds": round((time.monotonic() - started) * 1000)}))
finally:
    for child in workers.values():
        if child.poll() is None:
            child.terminate()
            try:
                child.wait(timeout=10)
            except subprocess.TimeoutExpired:
                child.kill()
                child.wait(timeout=5)
