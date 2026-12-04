"""Run ordinary typecheck through the exact native CLI with and without a bare missing import."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

binary = Path(sys.argv[1]).absolute()
ticket = Path(__file__).absolute().parent
checkout = Path.cwd()
with tempfile.TemporaryDirectory(prefix="wasm", dir=ticket / "🗑️generated") as directory:
    fixture = Path(directory)
    source = fixture / "fixture.ts"
    env = {**os.environ, "SEMIO_REPO_PROFILE":"1", "SEMIO_SOURCE_SNAPSHOT_MODE":"off",
           "SEMIO_TOOL_REPO":str(binary), "SEMIO_TYPECHECK_CACHE":str(fixture / "cache")}
    for label, script, code in (
        ("clean", "export const valid: boolean = true;\n", 0),
        ("relative", 'import {a} from "./absent"; export const imported = a;\n', 1),
        ("bare", 'import {a} from "@semio-generated-observations-fixture/absent"; export const imported = a;\n', 1),
    ):
        source.write_text(script, encoding="utf-8")
        start = time.monotonic()
        result = subprocess.run([binary, "--lang=en", "typecheck", "--local", "--no-importers", "--json", source],
                                env=env, cwd=checkout, capture_output=True, text=True, timeout=330)
        assert result.returncode == code, (result.returncode, result.stdout, result.stderr)
        output = json.loads(result.stdout)
        assert output["status"] == ("failed" if code else "passed"), output
        assert ("unresolved WASM imports" in result.stderr) == (label == "bare"), result.stderr
        assert "typecheck.native-local.served" in result.stderr, result.stderr
        if code:
            assert [row["code"] for row in output["diagnostics"]] == ["TS2307"], output
        print(label, round(time.monotonic() - start, 3), output["status"], flush=True)
