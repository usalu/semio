"""Wait for the exact q9 producer and archive custody before qualification."""
import hashlib
import importlib.util
import json
from pathlib import Path
import re
import subprocess
import sys
import time

TICKET = Path(__file__).resolve().parent
RUNS = Path.cwd().resolve() / ".cache/f/runs"
PRODUCER = "20261216T221909916Z-63413-4hgrlk"
SOURCE = "2ffbc2852ae30632c51bca5846627039ae000fe7d822233a58eb073f5b39068f"
SDK = "/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk"
spec = importlib.util.spec_from_file_location("held", TICKET / "held-public-qualification.py")
held = importlib.util.module_from_spec(spec)
spec.loader.exec_module(held)

def ready(name):
    state = json.loads((RUNS / name / "run.json").read_text())
    if state.get("id") != name:
        raise ValueError("run identity mismatch")
    if state.get("state") in {"finished", "failed", "cancelled", "abandoned"}:
        if state.get("state") != "finished" or state.get("exitCode") != 0:
            raise ValueError("unsuccessful terminal run: " + name)
        return True
    if state.get("state") != "running" or not held.producer_is_alive(int(state["pid"])):
        raise ValueError("producer is not live: " + name)
    return False

def receipt(name, kind):
    rows = []
    for line in (RUNS / name / "output.log").open(encoding="utf-8", errors="replace"):
        if line.startswith('{"kind":'):
            row = json.loads(line)
            if row.get("kind") == kind:
                rows.append(row)
    if len(rows) != 1:
        raise ValueError("one exact evidence record required: " + name)
    return rows[0]

def main():
    values = sys.argv[1:]
    check_refusal = values[:1] == ["--check-refusal"]
    values = values[1:] if check_refusal else values
    if len(values) != 1 or not re.fullmatch(r"[0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+", values[0]) or values[0] == PRODUCER:
        raise ValueError("one exact archive witness run required")
    witness_run = values[0]
    if check_refusal:
        try:
            receipt(witness_run, "not-a-real-custody-kind")
        except ValueError:
            print("missing custody refused")
            return
        raise RuntimeError("missing custody accepted")
    deadline = time.monotonic() + 21600
    while True:
        witness, producer = ready(witness_run), ready(PRODUCER)
        if witness and producer:
            break
        if time.monotonic() >= deadline:
            raise TimeoutError("q9 terminal evidence deadline")
        print("waiting for exact q9 producer and archive witness", flush=True)
        time.sleep(30)
    custody = receipt(witness_run, "private-install-archive-custody")
    if custody.get("source") != SOURCE or custody.get("producer") != PRODUCER:
        raise ValueError("archive custody identity mismatch")
    archive = Path(custody["root"]).resolve(strict=True)
    digest = hashlib.sha256((archive / "evidence.json").read_bytes()).hexdigest()
    if digest != custody["sha256"]:
        raise ValueError("archive digest mismatch")
    handoff = receipt(PRODUCER, "semio-private-frozen-release")
    release_receipt = Path(handoff["receipt"]["path"]).resolve(strict=True)
    expected = handoff["receipt"]["sha256"]
    if hashlib.sha256(release_receipt.read_bytes()).hexdigest() != expected or json.loads(release_receipt.read_text()).get("source") != SOURCE:
        raise ValueError("release receipt mismatch")
    candidate, _ = held.qualification(RUNS / PRODUCER / "output.log", frozen=True)
    args = ["repo", "capacity", "run", "--memory=768", "--language=en", "--", "repo", "tools", "exec", "--tool=semio", "--light", "--language=en", "python", "--", str(TICKET / "private-frozen-install-proof.py"), str(archive / "files"), "--prepare-driver", "--expected-source", SOURCE, "--producer-run", PRODUCER, "--expected-receipt", expected, "--archive-evidence-sha256", digest, "--link-sdk", SDK, "--language=en"]
    result = subprocess.run(args, text=True, capture_output=True, check=True)
    print(result.stdout, flush=True)
    drivers = [Path(line) for line in result.stdout.splitlines() if line.startswith(str(TICKET)) and Path(line).is_file()]
    if len(drivers) != 1:
        raise ValueError("one exact prepared driver required")
    subprocess.run(["repo", "tools", "exec", "--tool=semio", "--light", "--language=en", "bun", "--", str(TICKET / "private-frozen-install.ts"), "--bundle", str(candidate.parent), str(drivers[0]), "--trace", "--language=en"], check=True)
    print("q9 private installation qualification passed", flush=True)

if __name__ == "__main__":
    main()
