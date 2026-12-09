"""🐍️ Independent oracle of the stale target plan: reads a list of states from stdin, prints the removals of every state. It shares no code with the Rust planner."""
import json
import sys
from pathlib import Path

IDLE = json.loads(Path(sys.argv[1]).read_text(encoding="utf8"))["definitions"]["Policy"]["const"]["targets"]["idleMilliseconds"]


def plan(state):
    removed, freed = [], 0
    for target in sorted(state["targets"], key=lambda row: (row["lastUsedMs"], row["path"])):
        if freed >= state["needBytes"]:
            break
        if target["held"] or state["nowMs"] - target["lastUsedMs"] < IDLE:
            continue
        removed.append({"path": target["path"], "bytes": target["bytes"]})
        freed += target["bytes"]
    return removed


print(json.dumps([plan(state) for state in json.load(sys.stdin)]))
