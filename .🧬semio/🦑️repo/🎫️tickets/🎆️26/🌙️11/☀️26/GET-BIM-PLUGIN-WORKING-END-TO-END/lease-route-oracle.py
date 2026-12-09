import json
from pathlib import Path

rows = json.loads(Path(__file__).with_name("lease-route.json").read_text())["cases"]

def route(args):
    if args[0] == "cargo-unit-hashes-lease":
        pairs = [word.split("=", 1) for word in args[1:]]
        if len(pairs) == 2 and all(len(pair) == 2 for pair in pairs):
            flags = dict(pairs)
            if set(flags) == {"--store", "--language"} and flags["--store"] and flags["--language"] in ("en", "de"):
                return "lease"
        return "refuse"
    if args[0] == "gc":
        return "refuse" if any(word == "--lease" or word.startswith("--lease=") for word in args) else "collect"
    return "unclaimed"

for row in rows:
    assert route(row["args"]) == row["route"], row
print(f"{len(rows)} route vectors passed")
