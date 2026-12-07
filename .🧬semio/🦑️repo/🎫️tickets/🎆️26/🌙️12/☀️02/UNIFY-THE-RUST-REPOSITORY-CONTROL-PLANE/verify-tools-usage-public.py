"""🧪 Compare public localized usage and verify native refusal before deferred runtime."""
import json
import os
import re
import subprocess
import sys
from pathlib import Path

root = Path.cwd()
candidate, retained = (Path(arg).resolve(strict=True) for arg in sys.argv[1:3])
modules = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules"
fixture = modules / "📚️library/🏗️build/🧰️tool-registry/⌨️command/🧪️tests/option-boundary.json"
cases = json.loads(fixture.read_bytes())
cases += [["--help=invalid", "cc"], ["--light", "--capture-tool-v1", "cc"],
          ["--expect-tool-probe=", "cc"], ["--cwd", "cc"], []]
env = {**os.environ, "SEMIO_REPO_PROFILE": "1"}
tail = ["--", "--help", "--workers=fake", "", "🎫️"]


def run(program, words):
    return subprocess.run([program, *words], cwd=root, env=env, capture_output=True, timeout=30)


def diagnostics(result):
    return [re.sub(rb" \(reference [0-9a-f]+\)$", b"", line) for line in result.stderr.splitlines()
            if not line.startswith(b"#") and b"\t" not in line]


for locale in ("en", "de"):
    prefix = ["--lang=" + locale, "tools", "exec"]
    for row in cases:
        for operands in (row, [*row, *tail]):
            newer, older = (run(actor, [*prefix, *operands]) for actor in (candidate, retained))
            assert newer.returncode == older.returncode == 2, (operands, newer.stderr, older.stderr)
            assert diagnostics(newer) == diagnostics(older) and not newer.stdout and not older.stdout, (operands, newer.stderr, older.stderr)
            assert b"tools.exec.native-usage" in newer.stderr and b"door.runtime" not in newer.stderr, newer.stderr
            assert b"door.runtime" in older.stderr, older.stderr
    echo = ["--light", "node", "--", "-e", "process.stdout.write(JSON.stringify(process.argv.slice(1)))", *tail]
    for extra, code in [(["--help", *tail], 0), (["--light", "--capture-tool-v1", "semio-unregistered-proof-tool"], 1), (echo, 0)]:
        newer, older = (run(actor, [*prefix, *extra]) for actor in (candidate, retained))
        assert newer.returncode == older.returncode == code, (extra, newer.stderr, older.stderr)
        assert newer.stdout == older.stdout and diagnostics(newer) == diagnostics(older), extra
        assert b"tools.exec.native-usage" not in newer.stderr, newer.stderr
        if extra == echo:
            assert json.loads(newer.stdout) == tail[1:]
    print(f"{locale}: {2 * len(cases)} exact localized refusals before runtime, plus help, unknown-tool and literal child parity")
