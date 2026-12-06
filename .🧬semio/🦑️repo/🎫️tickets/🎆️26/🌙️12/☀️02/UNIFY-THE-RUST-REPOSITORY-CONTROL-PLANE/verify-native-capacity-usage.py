"""🗣️ Qualify both public languages and store states before scheduler or child effects."""
from pathlib import Path
import hashlib, json, os, subprocess, sys, tempfile, time

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
root = Path.cwd()
binary = Path(sys.argv[1]).resolve(strict=True)
actor = generated / "capacity-lock-actor"
build = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
cases = json.loads((build / "🌡️host-capacity/⌨️command/🏃️run/🧪️tests/usage.json").read_bytes())
contract = root / "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧭️run/🧬️schema/🔣️.json"
messages = json.loads(contract.read_bytes())["definitions"]["RunFaultMessages"]["const"]
digest = hashlib.sha256(binary.read_bytes()).hexdigest()
results = []
with tempfile.TemporaryDirectory(dir=generated) as temp:
    scope = Path(temp)
    for store in ("physical", "unmarked"):
        gate = scope / store
        if store == "physical":
            subprocess.run([actor, "--init", gate], check=True, capture_output=True, timeout=10)
        for language in ("en","de"):
            for case in cases:
                scheduler = scope / "scheduler"
                marker = scope / "unexpected-child"
                env = {k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in ("SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULED_JOB","SEMIO_AGENT_SESSION")}
                env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(gate), SEMIO_SCHEDULER_DIRECTORY=str(scheduler), SEMIO_REPO_PROFILE="1")
                argv = [binary,"--repo",root,"--lang="+language,"capacity","run",*case["flags"]]
                if case["tail"] != "absent":
                    argv.append("--")
                if case["tail"] == "child":
                    argv += [sys.executable,"-c","import pathlib,sys;pathlib.Path(sys.argv[1]).touch()",marker]
                start = time.monotonic()
                run = subprocess.run(argv, cwd=scope, env=env, text=True, capture_output=True, timeout=30)
                elapsed = (time.monotonic()-start)*1000
                expected = messages[case["fault"]][language].replace("{value}",case.get("value",""))
                assert (run.returncode,run.stdout)==(1,""),(case,run.returncode,run.stdout)
                assert expected in run.stderr.splitlines() and "capacity.native.usage" in run.stderr and "door.runtime" not in run.stderr, (case,run.stderr[-2500:])
                assert not scheduler.exists() and not marker.exists() and (gate.exists() == (store=="physical")),case
                results.append(dict(case=case["name"],language=language,store=store,elapsedMs=round(elapsed,1)))
assert hashlib.sha256(binary.read_bytes()).hexdigest()==digest
(generated/"routes"/("native-capacity-usage-"+digest[:12]+".json")).write_text(json.dumps(dict(sha256=digest,results=results),indent=2)+"\n")
print(digest,len(results))
