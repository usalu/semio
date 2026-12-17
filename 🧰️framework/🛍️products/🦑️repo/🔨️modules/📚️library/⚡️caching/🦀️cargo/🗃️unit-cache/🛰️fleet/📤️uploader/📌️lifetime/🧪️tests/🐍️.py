import json
from pathlib import Path
for row in json.loads(Path(__file__).with_name("🔣️.json").read_text()):
    obs = row["observation"]
    result = set(obs["digests"]) if obs["state"] == "complete" else set(row["before"]) | set(obs["digests"])
    assert sorted(result) == row["after"]
    assert (obs["state"] == "complete" and not result) == row["release"]
print("pin lifetime oracle passed")

import re
for row in json.loads(Path(__file__).with_name("handoff.json").read_text()):
    valid = lambda v: re.fullmatch(r"[A-Za-z0-9._-]{1,96}", v) is not None
    actual = valid(row["previous"]) and valid(row["successor"]) and row["previous"] != row["successor"] and row["state"] == "complete" and len(row["digests"]) > 0 and all(re.fullmatch(r"[a-f0-9]{64}", d) for d in row["digests"])
    assert bool(actual) == row["expected"]
print("handoff oracle passed")
