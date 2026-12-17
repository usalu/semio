"""🔎️ Compare the installed frontend's embedded tool registry with the live registry."""

from copy import deepcopy
from hashlib import sha256
import json
import mmap
from pathlib import Path
import re
import sys

home = Path.home() / ".local/share/semio/repo"
generation = sys.argv[1]
assert re.fullmatch(r"[a-f0-9]{64}", generation)
installation = home / "g" / generation
assert installation.resolve(strict=True) == installation
frontend = installation / "repo"
assert frontend.resolve(strict=True) == frontend
live_file = Path("🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json")
live = json.loads(live_file.read_bytes())
header = ('{\n  "$schema": "' + live["$schema"] + '"').encode()
records = {}
with frontend.open("rb") as stream, mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ) as executable:
    offset = 0
    while (where := executable.find(header, offset)) >= 0:
        offset = where + len(header)
        sample = executable[where:where + 1024 * 1024].decode("utf-8", "surrogateescape")
        try:
            candidate, end = json.JSONDecoder().raw_decode(sample)
        except ValueError:
            continue
        if not isinstance(candidate, dict) or not {"tools", "environment", "partitions", "packageRoots"} <= candidate.keys():
            continue
        identity = sha256(sample[:end].encode()).hexdigest()
        records[identity] = candidate
assert len(records) == 1, list(records)
[(identity, compiled)] = records.items()
compiled_tools = {entry["id"]: entry for entry in compiled["tools"]}
live_tools = {entry["id"]: entry for entry in live["tools"]}
scoped_live = deepcopy(live)
scoped_live["messages"]["execUsage"] = compiled["messages"]["execUsage"]
for row, previous in zip(scoped_live["tools"], compiled["tools"]):
    row["summary"] = previous["summary"]
    if "rules" in previous["capacity"]:
        row["capacity"]["rules"] = previous["capacity"]["rules"]
    else:
        row["capacity"].pop("rules", None)
def differences(left, right, path=()):
    if type(left) is type(right) and isinstance(left, dict):
        for key in sorted(left.keys() | right.keys()):
            yield from differences(left.get(key), right.get(key), (*path, str(key)))
    elif type(left) is type(right) and isinstance(left, list) and len(left) == len(right):
        for index, (first, second) in enumerate(zip(left, right)):
            yield from differences(first, second, (*path, str(index)))
    elif left != right:
        yield "/".join(path)
native = {}
for name in ("cargo", "rustup"):
    a, b = compiled_tools[name], live_tools[name]
    native[name] = {"operationalDifferences": list(differences(a, b))[:20],
                    "compiledExactRules": sum(rule.get("exactArguments") is True for rule in a["capacity"].get("rules", []))}
pointer_text = (home / "current.json").read_text()
print(json.dumps({"generation": generation, "currentlySelected": generation in pointer_text,
                  "embeddedRegistrySha": identity, "activeOperationalEquality": scoped_live == compiled,
                  "registryDifferenceExamples": list(differences(compiled, scoped_live))[:25],
                  "compiledToolCount": len(compiled_tools), "liveToolCount": len(live_tools), "queriedTools": native}))
