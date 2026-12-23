"""🛰️ Independent model of the offloaded cargo grant: reads {"cases": [...], "rule": {...}} on stdin and answers, per case, the grant or null."""
import json
import sys

data = json.load(sys.stdin)
rule = data["rule"]
FLAGS = {"-j", "--jobs"}
GLOBAL_VALUE = set(data["globalValueFlags"])


def head(words):
    return words[: words.index("--")] if "--" in words else words


def subcommand(words):
    position = 0
    words = head(words)
    while position < len(words):
        word = words[position]
        if word.startswith("-"):
            if word.split("=", 1)[0] in GLOBAL_VALUE and "=" not in word:
                position += 1
        elif not word.startswith("+"):
            return word
        position += 1
    return None


def explicit(words):
    value = None
    words = head(words)
    position = 0
    while position < len(words):
        word = words[position]
        if word in FLAGS:
            value = words[position + 1] if position + 1 < len(words) else None
            position += 1
        elif word.startswith("--jobs="):
            value = word[7:]
        elif len(word) > 2 and word.startswith("-j") and word[2:].isdigit():
            value = word[2:]
        position += 1
    return int(value) if value is not None and value.isdigit() and int(value) > 0 else None


def grant(case):
    text = case["environment"].get(rule["fleetSlotsEnvironment"], "")
    if not text.isdigit() or int(text) <= 0 or subcommand(case["arguments"]) not in rule["subcommands"]:
        return None
    cores = max(1, case["cores"])
    carried = min(rule["jobsMaximum"], cores + int(text))
    asked = explicit(case["arguments"])
    jobs = carried if asked is None else min(asked, carried)
    return {"jobs": jobs, "fixedMegabytes": case["fixed"], "localUnitMegabytes": rule["unitMegabytes"].get(subcommand(case["arguments"]), rule["typicalUnitMegabytes"]), "perJobMegabytes": rule["wrapperMegabytes"], "localSlots": max(1, min(jobs, cores * rule["localSlotShareBasisPoints"] // 10000))}


def jobs(row):
    return max(1, min(max(1, row["asked"]), max(0, row["reserved"] - row["orchestration"] - row.get("localUnit", 0)) // max(1, row["wrapper"])))


def booking(row):
    held = row["fixed"] + row.get("localUnit", 0)
    return {"whole": held + row["jobs"] * row["wrapper"], "least": held + min(row["jobs"], rule["minimumJobs"]) * row["wrapper"]}


json.dump({"grants": [grant(case) for case in data["cases"]], "jobs": [jobs(row) for row in data["reserved"]], "booking": [booking(row) for row in data["booking"]]}, sys.stdout)
