"""🚪 Verify the installed dispatcher, bound native typecheck services and public graph reader in one grant."""
import json
import os
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
root = Path.cwd()
binary = Path(sys.argv[1]).absolute()
run = sys.argv[2]
assert run.isascii() and run.isalnum()
env = dict(os.environ, SEMIO_PROOF_NATIVE_REPO=str(binary), SEMIO_TEST_ARTIFACT_DIR=str(generated/"art"))
checks = [
    ("pair", [sys.executable,ticket/"verify-typecheck-public-concurrency.py",binary,generated/"cs"/run]),
    ("catalogue", [binary,"--repo",root,"tools","exec","--light","bun","--","test","./"+str((ticket/"verify-public-catalogue.ts").relative_to(root))])
]
build = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build")
graph = build/"🕸️graph"
files = [graph/"🔍️projection/📡️worker/🟦️.ts",graph/"🔍️projection/🧪️tests/🟦️.ts",
         graph/"🕰️generations/🌊️json-stream/🧪️tests/🟦️.ts",graph/"📥️inference/🧶️bun-lock/🧪️tests/🟦️.ts",
         build/"👁️observation/🟨️.d.mts"]
checks.append(("scope", [binary,"--repo",root,"typecheck","--local","--no-importers","--json",*files]))
def generation_record():
    if sys.platform == "win32":
        home = Path(os.environ["LOCALAPPDATA"]) / "semio/repo"
    else:
        home = Path.home() / ".local/share/semio/repo"
    return json.loads((home / "current.json").read_text())["generation"]

required_generation = generation_record()
statuses = {}
for label, command in checks:
    initial = generation_record()
    with (generated/f"{run}-{label}.log").open("wb") as out:
        statuses[label] = subprocess.run(command, env=dict(env, SEMIO_SOURCE_SNAPSHOT_MODE="off") if label=="scope" else env, stdout=out, stderr=subprocess.STDOUT).returncode
    final = generation_record()
    print(json.dumps({"check":label,"status":statuses[label],"initialGeneration":initial,"finalGeneration":final}),flush=True)
    if final != initial or initial != required_generation: statuses[label] = 2
sys.exit(int(any(statuses.values())))
