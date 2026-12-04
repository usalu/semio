"""🧪 Compare real public suite-helper refusals and path-declared Bun plans."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

root = Path.cwd()
ticket = Path(__file__).resolve().parent
domain = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file"
helper = json.loads((domain / "🧪️tests/native-table-ownership.json").read_text())["publicHelper"]["file"]
with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated", prefix="bun-") as work:
    plain = Path(work) / "probe.ts"
    plain.write_text('import { test } from "bun:test"; test("python oracle", () => {});')
    for lang in ("en", "de"):
        for output in ([], ["--json"]):
            for files, code in (([ticket / "verify-case-mcp.mjs", plain, plain], 0), ([helper], 2)):
                results = []
                for index, binary in enumerate(sys.argv[1:3]):
                    command = [binary, "--repo", root, "test-file", "--dry-run", "--lang="+lang, *output, *files]
                    run = subprocess.run(command, env={**os.environ, "SEMIO_REPO_PROFILE":"1"}, capture_output=True, timeout=90)
                    assert run.returncode == code, (run.returncode, run.stderr[-2500:])
                    stderr = run.stderr.decode().splitlines()
                    assert any("\tcli.native.served\t" in line and line.endswith("\ttest-file") for line in stderr) == (index == 0), stderr
                    results.append((run.stdout, [line for line in stderr if helper in line and "\t" not in line] if code else []))
                assert results[0] == results[1], results
                if code: assert len(results[0][1]) == 1
                if output and not code:
                    assert [(row["mode"],row["python"]) for row in json.loads(results[0][0])["files"]] == [("plain",False),("plain",True)]
                print(lang, output, code, "ok", flush=True)
