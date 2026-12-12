import json
import os
import subprocess
import sys
import time
from pathlib import Path

PREDECESSOR = "20261210T045344139Z-38957-26wdbw"
PUBLISHER = "20261210T035120288Z-57795-flz44p"
HOLD = "20261210T055033209Z-23886-4x1e5d"
CUT = "5f47d07cc8c22f8015836e29c9339a5df1602e97f4651a768741796f7ce87e32"


def run_state(runs, run):
    state = json.loads((runs / run / "run.json").read_bytes())
    if state["id"] != run or state["pid"] != int(run.split("-")[1]):
        raise ValueError(f"{run}: managed identity mismatch")
    return state


def require_live(state):
    if state["state"] != "running":
        raise ValueError(f"{state['id']}: managed run stopped")
    os.kill(state["pid"], 0)


def retry_eligible(state, output):
    return (
        state["state"] == "failed"
        and state["exitCode"] == 3
        and bool(output)
        and set(output) <= {"awaiting-publication", "awaiting-server"}
    )


def main(binary):
    runs = Path.cwd() / ".cache/f/runs"
    deadline = time.monotonic() + 1200
    print(json.dumps({"state": "awaiting-predecessor", "run": PREDECESSOR}), flush=True)
    predecessor = run_state(runs, PREDECESSOR)
    while predecessor["state"] == "running":
        try:
            require_live(predecessor)
        except ProcessLookupError:
            predecessor = run_state(runs, PREDECESSOR)
            if predecessor["state"] != "running":
                break
            raise
        require_live(run_state(runs, PUBLISHER))
        if time.monotonic() >= deadline:
            return 3
        time.sleep(6)
        predecessor = run_state(runs, PREDECESSOR)
    output = (runs / PREDECESSOR / "output.log").read_text().splitlines()
    if not retry_eligible(predecessor, output):
        print(json.dumps({"state": "no-successor", "exitCode": predecessor["exitCode"]}))
        return 0
    require_live(run_state(runs, PUBLISHER))
    require_live(run_state(runs, HOLD))
    hold = json.loads((runs / HOLD / "output.log").read_text().splitlines()[0])
    if hold["status"] != "held" or hold["digest"] != CUT:
        raise ValueError("Source hold identity mismatch")
    os.kill(hold["pid"], 0)
    ticket = Path(__file__).resolve().parent
    print(json.dumps({"state": "starting-successor", "publisher": PUBLISHER}), flush=True)
    return subprocess.call([binary, "tools", "exec", "--light", "bun", "--",
                            str(ticket / "bim-5f47-one-shot.mjs"), "--run", PUBLISHER,
                            "--wait-seconds", "4800"])


if __name__ == "__main__":
    try:
        raise SystemExit(main(sys.argv[1]))
    except (OSError, ValueError, KeyError) as error:
        raise SystemExit(str(error)) from error
