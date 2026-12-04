"""⏱️ Verify the consumed source cut and time its compiled public entry points."""
from pathlib import Path
import json
import os
import subprocess
import time
import hashlib

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
evidence = generated / os.environ.get("SEMIO_CHECKPOINT_NAME","")
assert evidence == generated or evidence.parent == generated and evidence.name.isidentifier()
source = json.loads((evidence / "current-source-capture.json").read_text())
root = Path(source["root"])
stage = Path("/Volumes/semio-input-proof/n/rp-2q83bvls")
module = stage / source["sourceModule"]
assert module.read_bytes() == (root / source["sourceModule"]).read_bytes()
bun = next((Path.home() / "Library/Caches/semio/runtimes/bun").glob("*/bun"))
receipt = evidence / "compile-captured-cli.json"
for _ in range(600):
    if receipt.exists():
        break
    time.sleep(2)
compiled = json.loads(receipt.read_text())
assert compiled["source"] == source["digest"]
binary = Path(compiled["binary"])
assert hashlib.sha256(binary.read_bytes()).hexdigest() == compiled["sha256"]
started = time.monotonic()
verify = subprocess.run([bun,"-e","const [m,root]=process.argv.slice(1);const api=await import(m);console.log(JSON.stringify(await api.verifyCheckoutSnapshotV1(root,{strictLinks:true,signal:AbortSignal.timeout(240000)})));",str(module),str(root)],cwd=stage,timeout=250,capture_output=True,check=True)
proof = json.loads(verify.stdout)
assert proof["ok"] and not proof["changed"] and not proof["extra"] and proof["digest"] == source["digest"]
proof["seconds"] = round(time.monotonic() - started,2)
(evidence / "optimized-source-postbuild.json").write_text(json.dumps(proof))
env = dict(os.environ, SEMIO_REPO_BINARY=str(binary))
result = subprocess.run([binary,"--lang=en","bench","latency","--commands=help,version","--runs=7","--json","--strict"],cwd=source["origin"],env=env,timeout=90,capture_output=True)
(evidence / "optimized-latency.json").write_bytes(result.stdout)
(evidence / "optimized-latency.stderr").write_bytes(result.stderr)
print(json.dumps(proof),result.returncode,result.stderr[:300],flush=True)
result.check_returncode()
assert all(row["verdict"]["status"]=="ok" for row in json.loads(result.stdout)["results"])
