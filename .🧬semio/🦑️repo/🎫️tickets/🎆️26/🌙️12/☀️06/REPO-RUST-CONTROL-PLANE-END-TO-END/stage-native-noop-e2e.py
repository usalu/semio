"""Exercise the public native Stage no-op in both supported languages."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

candidate = Path(sys.argv[1]).resolve(strict=True)
messages = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/📖️texts/🔣️.json")
texts = json.loads(messages.read_bytes())["messages"]["none.lock"]
env = dict(os.environ, SEMIO_REPO_PROFILE="1")
for key in ("SEMIO_RUN_DIRECTORY", "SEMIO_RUN_ID"):
    env.pop(key, None)
with tempfile.TemporaryDirectory(dir=Path(__file__).parent / "🗑️generated", prefix="stage-noop-") as directory:
    stage = Path(directory).resolve()
    document = json.dumps(dict(version=1, id="noop", lane="probe", title="", bases={}, deletes=[])).encode()
    (stage / "stage.json").write_bytes(document)
    for language, text in texts.items():
        run = subprocess.run([candidate, "stage", "lock", stage, "--json", "--language=" + language],
                             capture_output=True, text=True, env=env, timeout=12)
        assert run.returncode == 0, (language, run.stdout, run.stderr)
        answer = json.loads(run.stdout)
        assert answer["status"] == "passed" and answer["overlay"] == "" and answer["lines"] == [text], answer
        rows = [line.split("\t") for line in run.stderr.splitlines()]
        markers = {row[2] for row in rows if len(row) == 7 and row[0].isdigit()}
        assert "stage.lock.native" in markers and not markers & {"spawn.bun", "stage.lock.cargo", "door.runtime"}, markers
        assert (stage / "stage.json").read_bytes() == document and {file.name for file in stage.iterdir()} == {"stage.json"}
    print("Public native Stage no-op passed in English and German")
