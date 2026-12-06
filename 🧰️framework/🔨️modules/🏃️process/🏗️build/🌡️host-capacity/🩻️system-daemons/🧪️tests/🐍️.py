"""🔭️ Independent Python oracle (standard library only) of the system daemon watch: reads `top -stats pid,mem,command` text into rows and selects the runaway daemons by the policy of the schema; prints `ok` when every fixture case agrees, else the first disagreement, exit 1."""
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SCHEMA = json.load(open(os.path.join(HERE, "..", "🧬️schema", "🔣️.json"), encoding="utf-8"))["definitions"]
FIXTURE = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf-8"))
POLICY = SCHEMA["Policy"]["const"]
FACTOR = {"B": 1 / 1048576, "K": 1 / 1024, "M": 1, "G": 1024, "T": 1048576}


def parse(text):
    rows, seen = [], False
    for line in re.split(r"\r?\n", text):
        line = line.strip()
        if not seen:
            seen = re.match(r"PID\s+MEM\s+COMMAND\b", line) is not None
            continue
        match = re.fullmatch(r"(\d+)\s+(\d+(?:\.\d+)?)([BKMGT])[+-]?\s+(\S.*?)", line)
        if match and int(match.group(1)) > 0:
            rows.append({"pid": int(match.group(1)), "megabytes": int(float(match.group(2)) * FACTOR[match.group(3)]), "name": match.group(4)})
    return rows


def runaway(rows):
    picked = [row for row in rows if row["name"] in POLICY["daemons"] and row["megabytes"] >= POLICY["runawayMegabytes"]]
    return sorted(picked, key=lambda row: (-row["megabytes"], row["pid"]))


def main():
    for case in FIXTURE["top"]:
        if parse(case["text"]) != case["rows"]:
            print("top:", case["name"], parse(case["text"]))
            return 1
    for case in FIXTURE["runaway"]:
        if runaway(case["rows"]) != case["runaway"]:
            print("runaway:", case["name"], runaway(case["rows"]))
            return 1
    print(f"ok: {len(FIXTURE['top'])} top, {len(FIXTURE['runaway'])} runaway")
    return 0


if __name__ == "__main__":
    sys.exit(main())
