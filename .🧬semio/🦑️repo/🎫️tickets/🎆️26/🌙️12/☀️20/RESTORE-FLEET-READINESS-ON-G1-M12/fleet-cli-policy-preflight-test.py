"""🧪 Run managed Python and Node against the same finite synthetic capsule cases."""

import hashlib
import json
from pathlib import Path
import runpy
import subprocess
from tempfile import TemporaryDirectory

HERE = Path(__file__).parent
PRE = runpy.run_path(str(HERE / "fleet-cli-policy-preflight.py"))


def encode(body):
    """🧩 Keep the schema description prefix stable when a single limit changes."""
    return json.dumps(body, separators=(",", ":"), ensure_ascii=False).encode()


def main():
    """📦 Exercise valid, incomplete and inconsistent packaged policy pairs."""
    fixture = json.loads((HERE / "fleet-cli-policy-preflight.cases.json").read_text())
    roster = {"description": "roster " * 22, "policy": {"roster": {"deadlineMilliseconds": 15000}}}
    worker = {"description": "worker " * 22, "definitions": {"WorkerReadPolicy": {
        "const": {key: 12 for key in sorted(PRE["KEYS"])}}}}
    without_worker_limit = json.loads(encode(worker))
    del without_worker_limit["definitions"]["WorkerReadPolicy"]["const"]["originMilliseconds"]
    without_roster_limit = json.loads(encode(roster))
    del without_roster_limit["policy"]["roster"]["deadlineMilliseconds"]
    matching = {"roster": encode(roster), "workerRead": encode(worker)}
    with TemporaryDirectory(prefix="pair-", dir=HERE / "🗑️generated") as directory:
        root = Path(directory)
        manifest = []
        for n, case in enumerate(fixture["cases"]):
            mode = case["mode"]
            payload = [matching["roster"], matching["workerRead"]]
            if mode == "stale-roster":
                payload[0] = encode(without_roster_limit)
            if mode == "stale-worker":
                payload[1] = encode(without_worker_limit)
            if mode == "duplicate-worker":
                payload.append(encode(without_worker_limit))
            if mode == "no-worker":
                payload.pop()
            data = b"\0" * 4096 + b"\0".join(payload)
            claimed = "0" * 64 if mode == "wrong-digest" else hashlib.sha256(data).hexdigest()
            path = root / f"{n}.bin"
            path.write_bytes(data)
            try:
                result = PRE["read_candidate"](path, matching, claimed)
            except ValueError as error:
                if str(error) != "binary digest differs from its receipt":
                    raise
                decision = "binary-digest-mismatch"
            else:
                decision = "pass" if result["pass"] else next(iter(result["failures"].values()))
            assert decision == case["expected"], (case["name"], decision)
            manifest.append({"file": path.name, "binaryDigest": claimed})
        plan = root / "plan.json"
        plan.write_text(json.dumps({"records": manifest, "authors": [data.decode() for data in matching.values()]}))
        subprocess.run(["repo", "tools", "exec", "--light", "node", "--",
                        str(HERE / "fleet-cli-policy-preflight-oracle.cjs"), str(plan)],
                       check=True, timeout=16)
    print(f"Python capsule preflight passed {len(fixture['cases'])} cases", flush=True)


if __name__ == "__main__":
    main()
