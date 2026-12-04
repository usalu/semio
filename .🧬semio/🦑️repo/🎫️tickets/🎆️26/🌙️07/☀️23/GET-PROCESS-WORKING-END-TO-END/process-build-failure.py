"""🔎 Preserve the earliest Process compiler failure in a compact receipt."""
import argparse
from collections import deque
import json
from pathlib import Path
import re

ERROR = re.compile(r"^error(?:\[[A-Z0-9]+\])?:\s")


def extract(lines):
    fallback = deque(maxlen=12)
    numbered = enumerate(lines, start=1)
    for number, line in numbered:
        line = line.rstrip()
        if ERROR.match(line):
            context = []
            for _, nearby in numbered:
                nearby = nearby.rstrip()
                if not nearby or ERROR.match(nearby) or len(context) == 12:
                    break
                context.append(nearby[:500])
            return {"line": number, "diagnostic": line[:500], "context": context}
        if line:
            fallback.append(line[:500])
    return {"line": None, "diagnostic": None, "context": list(fallback)}


def scheduler_loss_only(lines):
    loss = "error: scheduler lost the job runner; resubmit"
    found = False
    for line in lines:
        line = line.rstrip()
        if line == loss:
            found = True
        elif ERROR.match(line):
            return False
    return found


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("log", type=Path)
    parser.add_argument("source")
    parser.add_argument("exit", type=int)
    parser.add_argument("--check-scheduler-loss", action="store_true")
    args = parser.parse_args()
    with args.log.open(encoding="utf-8", errors="replace") as log:
        if args.check_scheduler_loss:
            raise SystemExit(0 if args.exit != 0 and scheduler_loss_only(log) else 1)
        print(json.dumps({"log": args.log.name, "source": args.source, "exit": args.exit, **extract(log)}, ensure_ascii=False))
