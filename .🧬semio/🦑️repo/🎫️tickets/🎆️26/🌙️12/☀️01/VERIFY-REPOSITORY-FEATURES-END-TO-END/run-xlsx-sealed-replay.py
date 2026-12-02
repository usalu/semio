"""🎬 Replay all XLSX journeys against one previously verified Office publication."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
witness = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
replay = ["repo", "tools", "exec", "--light", "python", "--", "-B", str(ticket / "xlsx-replay.py")]
pin = ["--sealed-source-tree", witness["source_tree_sha256"]]
run = Path(tempfile.mkdtemp(prefix="office-replay-", dir=generated))
print(f"Replay command output: {run}", flush=True)

current = json.loads(subprocess.check_output([*replay, "--publication-check", *pin], text=True))
immutable = ("core_sha256", "component_sha256", "transpile_key_sha256", "descriptor_sha256", "source_tree_sha256")
if any(current[field] != witness[field] for field in immutable):
    raise SystemExit("Current Office publication differs from the requested sealed witness")

command = ["repo", "capacity", "run", "--memory=2048", "--lang=en", "--", *replay, "--shared-capacity",
    "--core-sha256", witness["core_sha256"], *pin, "--strict-marketplace", "--escaped-text",
    "--phonetic", "--clear-shared-formula-master", "--array-formula", "--array-clipboard", *sys.argv[2:]]
with (run / "stdout.log").open("x", encoding="utf-8") as log:
    with subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, bufsize=1) as child:
        for line in child.stdout:
            print(line, end="", flush=True)
            log.write(line)
            log.flush()
        raise SystemExit(child.wait())
