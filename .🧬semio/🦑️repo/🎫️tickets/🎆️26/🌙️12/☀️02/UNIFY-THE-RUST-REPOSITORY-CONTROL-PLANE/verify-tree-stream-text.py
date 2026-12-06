"""🌳 Check exact public Unicode tree output and a closed stdout pipe."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
fixture = json.loads((ticket / "tree-stream-text-cases.json").read_text(encoding="utf-8"))
binaries = [Path(arg).resolve(strict=True) for arg in sys.argv[1:]]
if not binaries:
    raise SystemExit("usage: verify-tree-stream-text.py BASELINE [CANDIDATE]")

def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

env = dict(os.environ)
for key in ("SEMIO_RUN_DIRECTORY", "SEMIO_RUN_ID"):
    env.pop(key, None)
results = []
with tempfile.TemporaryDirectory(prefix="tr-u-", dir=generated) as directory:
    root = Path(directory)
    (root / ".🧬semio/🦑️repo").mkdir(parents=True)
    (root / "package.json").write_text(json.dumps({"workspaces": []}), encoding="utf-8")
    (root / "📋️project.json").write_text("{}", encoding="utf-8")
    for name in fixture["files"]:
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("", encoding="utf-8")
    for binary in binaries:
        before = digest(binary)
        checks = []
        for language in ("en", "de"):
            for option, field in (("--text", "text"), ("--md", "markdown")):
                command = [str(binary), "--repo", str(root), "--lang=" + language, option, "tree", "monorepo", "--scope", fixture["scope"]]
                run = subprocess.run(command, cwd=root, env=env, capture_output=True, timeout=30)
                expected = fixture[field].encode("utf-8")
                assert (run.returncode, run.stdout, run.stderr) == (0, expected, b""), (binary, language, option, run.returncode, run.stdout, run.stderr)
                with subprocess.Popen(command, cwd=root, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as child:
                    child.stdout.close()
                    error = child.stderr.read()
                    code = child.wait(timeout=30)
                assert code == 0 and not error, (binary, language, option, code, error)
                checks.append({"language": language, "format": field, "bytes": len(expected), "sha256": hashlib.sha256(expected).hexdigest(), "closedPipeExit": code})
        assert digest(binary) == before, "subject changed during probe"
        results.append({"binary": str(binary), "sha256": before, "checks": checks})
print(json.dumps({"version": 1, "subjects": results}, ensure_ascii=False))
