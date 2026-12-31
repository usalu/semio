#!/usr/bin/env python3
"""🧪 Evaluate the language-neutral active Fill lifecycle scenarios."""
import json
from pathlib import Path


def evaluate(events):
    state = "absent"
    held = False
    stale = False
    commits = 0
    admissions = 0
    for event in events:
        if event == "start":
            if state == "absent":
                state = "working"
                admissions += 1
        elif event == "hold":
            held = True
        elif event == "release":
            held = False
        elif event in ("source-change", "child-change", "run-replaced"):
            stale = True
        elif event == "ready" and state == "working":
            state = "ready"
        elif event in ("cancel", "abort-parent", "finalize-parent") and state in ("working", "ready", "waiting"):
            state = "cancelled"
        elif event == "publish" and state in ("ready", "waiting"):
            if stale:
                state = "conflict"
            elif held:
                state = "waiting"
            else:
                state = "committed"
                commits += 1
    return state, admissions, commits


def main():
    data = json.loads(Path(__file__).with_name("fill-lifecycle-cases.json").read_text())
    ids = set()
    dimensions = set()
    for case in data["cases"]:
        assert case["id"] not in ids, case["id"]
        ids.add(case["id"])
        dimensions.add(case["dimension"])
        state, admissions, commits = evaluate(case["events"])
        assert state == case["outcome"], (case["id"], state, case["outcome"])
        assert admissions == 1, case["id"]
        assert commits == int(state == "committed"), case["id"]
    assert dimensions == {"curve", "sheet", "volume"}
    print(f"{len(ids)} active Fill lifecycle scenarios passed")


if __name__ == "__main__":
    main()
