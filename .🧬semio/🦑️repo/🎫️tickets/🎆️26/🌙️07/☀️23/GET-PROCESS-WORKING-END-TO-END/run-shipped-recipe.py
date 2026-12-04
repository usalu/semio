"""🧪 Run the shipped capability recipe law through managed scheduler and Cargo."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import time

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
OUT = TICKET / "🗑️generated"
TAG = "shipped-capability-recipe-kit-2"
BASE = ROOT / "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d"
EDITOR = BASE / "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor"
LAW = EDITOR / "🧰️kit/🧪️tests/🔧️capability-recipes/🧩️law/🦀️.rs"
SOURCES = [LAW, LAW.parent.parent / "🦀️.rs", EDITOR / "🧰️kit/📦️packages/🦀️rust/Cargo.toml", BASE / "Cargo.lock"]
SOURCES += [ROOT / f"✏️s/🔌️plugins/🏭️process/🧩️extensions/{name}/🧩️component/🔣️.json" for name in ("🪵️wood", "🔩️metal", "🧱️concrete", "🤖️robotic")]

def digest():
    return {str(path.relative_to(ROOT)): hashlib.sha256(path.read_bytes()).hexdigest() for path in SOURCES}

def main():
    OUT.mkdir(exist_ok=True)
    with (OUT / f"{TAG}.claim").open("x", encoding="utf-8") as claim:
        claim.write(f"{os.getpid()}\n")
    before = digest()
    command = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--",
               "test", "--locked", "-p", "semio-s-artifact-process-process3d-kit", "--test", "process3d_shipped_capability_replay", "--",
               "every_shipped_extension_capability_recipe_replays_in_the_declared_volume_direction", "--exact", "--nocapture", "--test-threads=1"]
    started = time.time()
    status = {"phase": "queued", "pid": os.getpid(), "started": started, "sources": before, "command": command}
    target = OUT / f"{TAG}.json"
    target.write_text(json.dumps(status, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    with (OUT / f"{TAG}.log").open("x", encoding="utf-8") as log:
        process = subprocess.run(command, cwd=BASE, env=os.environ | {"SEMIO_LANGUAGE": "en"}, stdout=log, stderr=subprocess.STDOUT)
    text = (OUT / f"{TAG}.log").read_text(encoding="utf-8", errors="replace")
    source = re.findall(r"(?:Source snapshot|Result is bound to source snapshot) (sha256:[0-9a-f]+)", text)
    expected = 0
    for path in SOURCES[4:]:
        data = json.loads(path.read_text(encoding="utf-8"))
        payload = data["manifest"]["topicContributions"][0]["payload"]
        expected += sum(len(machine["capabilities"]) for machine in json.loads(payload["machinesJson"]))
    rows = text.count("CAPROW|")
    matched = bool(re.search(r"test result: ok\. 1 passed; 0 failed", text))
    after = digest()
    coherent = "was taken while others kept editing" not in text
    ok = process.returncode == 0 and bool(source) and coherent and matched and rows == expected and before == after
    status.update(phase="complete" if ok else "failed", exit=process.returncode, sourceSnapshots=source, expectedCapabilities=expected, observedCapabilities=rows, testPassed=matched, sourceCoherent=coherent, sourcesUnchanged=before == after, finished=time.time())
    pending = target.with_suffix(".pending")
    pending.write_text(json.dumps(status, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    pending.replace(target)
    return 0 if ok else 1

if __name__ == "__main__":
    raise SystemExit(main())
