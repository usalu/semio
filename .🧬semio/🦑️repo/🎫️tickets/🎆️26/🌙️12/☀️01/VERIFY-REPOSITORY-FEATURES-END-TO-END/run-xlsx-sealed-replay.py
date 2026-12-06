"""🎬 Replay all XLSX journeys against one previously verified Office publication."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("witness", type=Path)
parser.add_argument("--sealed-source-root", type=Path)
args, selection = parser.parse_known_args()
witness = json.loads(args.witness.read_text(encoding="utf-8"))
replay = ["repo", "tools", "exec", "--light", "python", "--", "-B", str(ticket / "xlsx-replay.py")]
pin = ["--sealed-source-tree", witness["source_tree_sha256"]]
if args.sealed_source_root is not None:
    pin.extend(("--sealed-source-root", str(args.sealed_source_root)))
run = Path(tempfile.mkdtemp(prefix="office-replay-", dir=generated))
print(f"Replay command output: {run}", flush=True)

def verify_publication():
    """🔗 Check the same named Office publication before and after the browser run."""
    command = [*replay, "--publication-check", *pin]
    current = json.loads(subprocess.check_output(command, text=True))
    fields = ("core_sha256", "component_sha256", "transpile_key_sha256", "descriptor_sha256", "source_tree_sha256")
    if any(current[field] != witness[field] for field in fields):
        raise SystemExit("Current Office publication differs from the requested sealed witness")


verify_publication()

command = ["repo", "capacity", "run", "--memory=2048", "--lang=en", "--", *replay, "--shared-capacity",
    "--core-sha256", witness["core_sha256"], *pin, "--all-cases", *selection]
with (run / "stdout.log").open("x", encoding="utf-8") as log:
    with subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, bufsize=1) as child:
        for line in child.stdout:
            print(line, end="", flush=True)
            log.write(line)
            log.flush()
        status = child.wait()
if status != 0:
    raise SystemExit(status)
verify_publication()
