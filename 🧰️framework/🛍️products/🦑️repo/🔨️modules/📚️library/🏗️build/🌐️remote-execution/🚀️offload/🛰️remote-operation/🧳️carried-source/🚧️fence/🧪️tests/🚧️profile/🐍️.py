"""🚧️ Independent model of the fence of a carried test: from the two fence tables and the cases it states what may be written, the further profile lines, the environment of a test program and when a machine refuses, without any of the worker's code."""
import json, sys

table, carried, shared = (json.load(open(path, encoding="utf-8")) for path in sys.argv[1:4])
policy, base = carried["definitions"]["Policy"]["const"], shared["definitions"]["Policy"]["const"]


def real(path):
    for link, target in table["links"].items():
        if path == link or path.startswith(link + "/"):
            return target + path[len(link):]
    return path


def environment(given, temporary):
    def admitted(rule, name):
        return (name in rule["names"] or any(name.startswith(prefix) for prefix in rule["prefixes"])) and not any(word in name.lower() for word in base["environment"]["banned"])

    kept = {name: value for name, value in given.items() if admitted(policy["environment"], name) or admitted(base["environment"], name)}
    kept.update(base["environment"]["set"])
    kept.update({name: temporary for name in base["environment"]["temporary"]})
    kept.update(policy["environment"]["set"])
    return kept


def refusal(case):
    if case["platform"] != "darwin":
        return "platform"
    return None if case["answer"] == "confines" else "probe"


def scratch(case):
    named = next((case["environment"][name] for name in policy["scratch"]["directories"] if case["environment"].get(name)), None)
    if named is None:
        return []
    build, program, folder = real(named), real(case["program"]), policy["scratch"]["folder"]
    if not program.startswith(build + "/"):
        return []
    return [build + "/" + folder, build + "/" + program[len(build) + 1:].split("/")[0] + "/" + folder]


temporary = real(table["folders"]["temporary"])
added = {**base["environment"]["set"], **policy["environment"]["set"], **{name: temporary for name in base["environment"]["temporary"]}}
json.dump({
    "writable": [temporary],
    "lines": policy["profile"],
    "scratch": {row["id"]: scratch(row) for row in table["scratch"]},
    "environment": {row["id"]: {**environment(row["environment"], temporary), "added": added} for row in table["environment"]},
    "refusals": {row["id"]: refusal(row) for row in table["refusals"]},
}, sys.stdout, ensure_ascii=False)

