"""🔮 Compare public Python oracle ownership with the independent retained command."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

root = Path.cwd()
ticket = Path(__file__).resolve().parent
native, reference = sys.argv[1:3]
domain = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules")
feature = domain / "📝️todos/🧪️tests/🔍️todo-scanning/🥒️.feature"
with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated", prefix="oracle-") as work:
    owner = Path(work) / "runner.py"
    helper = owner.parent / "module" / owner.name
    orphan = owner.parent / "orphan.py"
    helper.parent.mkdir()
    owner.write_text('if __name__ == "__main__": pass\n', encoding="utf-8")
    helper.write_text('value = 31\n', encoding="utf-8")
    orphan.write_text('value = 7\n', encoding="utf-8")
    for lang in ("en", "de"):
        for output in ("json", "text"):
            for files, expected_exit in [([helper, feature, owner], 0), ([orphan], 2)]:
                outputs = []
                errors = []
                for binary in (native, reference):
                    cmd = [binary, "--repo", root, "test-file", "--dry-run", "--lang="+lang]
                    if output == "json":
                        cmd.append("--json")
                    run = subprocess.run([*cmd, *files], capture_output=True, timeout=60, check=False,
                                         env={**os.environ, "SEMIO_REPO_PROFILE":"1"})
                    assert run.returncode == expected_exit, (binary, run.returncode, run.stderr)
                    phases = run.stderr.decode().splitlines()
                    assert any("\tcli.native.served\t" in line and line.endswith("\ttest-file") for line in phases) == (binary == native), phases
                    outputs.append(run.stdout)
                    if expected_exit:
                        errors.append([line for line in phases if orphan.name in line and "\t" not in line])
                        assert len(errors[-1]) == 1, phases
                if errors:
                    assert errors[0] == errors[1], (lang, errors)
                assert outputs[0] == outputs[1], (files, lang, output, outputs)
                if output == "json" and expected_exit == 0:
                    rows = json.loads(outputs[0])["files"]
                    assert [(row["mode"], row["file"]) for row in rows] == [("oracle", owner.relative_to(root).as_posix()), ("case", feature.as_posix())]
                print(lang, output, expected_exit, "ok", flush=True)
