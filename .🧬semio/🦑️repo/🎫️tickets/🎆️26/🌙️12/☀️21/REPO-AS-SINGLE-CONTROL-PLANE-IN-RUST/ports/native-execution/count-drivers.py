"""🧪️ Counts in a sealed assembly how many wrapped targets list their driver files and their nextest configuration as inputs, and how large it is with every file list written out: python3 -I count-drivers.py <assembly file> <producer schema>"""
import collections, json, re, sys

assembly, schema = sys.argv[1:3]
text = open(schema, encoding="utf-8").read()
folders = {key: json.loads(re.search(rf'"{key}":\s*(\[[^\]]*\])', text)[1]) for key in ("cargoTestDrivers", "nativeCommandDrivers")}
marks = {}
count, samples = collections.Counter(), []


def judge(entries):
    paths = ["/" + entry.replace("{workspaceRoot}/", "", 1) for entry in entries if isinstance(entry, str)]
    found = {key for key, names in folders.items() if any(name in path for path in paths for name in names)}
    return found | ({"nextest"} if any(path.endswith("/.config/nextest.toml") for path in paths) else set())


def reach(inputs, groups, seen):
    found = judge(inputs)
    for entry in inputs:
        if isinstance(entry, dict) and "fileList" in entry: found |= marks[entry["fileList"]][0]
        elif isinstance(entry, str) and entry in groups and entry not in seen:
            seen.add(entry)
            found |= reach(groups[entry], groups, seen)
    return found


def written(value):
    if isinstance(value, dict):
        if "fileList" in value: return marks[value["fileList"]][1] - len(json.dumps(value, separators=(",", ":")).encode())
        return sum(map(written, value.values()))
    return sum(map(written, value)) if isinstance(value, list) else 0


import hashlib
with open(assembly, "rb") as rows:
    for line in rows:
        count["stored bytes"] += len(line)
        row = json.loads(line)
        if row["kind"] == "list":
            marks[hashlib.sha256(line).hexdigest()] = (judge(row["files"]), len(json.dumps(row["files"], ensure_ascii=False, separators=(",", ":")).encode()) - 2)
            continue
        count["written-out bytes"] += len(line) + written(row)
        if row["kind"] != "member": continue
        project = row["project"]
        for name, target in project["targets"].items():
            count["targets"] += 1
            if not target["execution"].get("nativeOwnerCommand"): continue
            count["wrapped"] += 1
            count["wrapped, cacheable"] += target.get("cache") is True
            found = reach(target.get("inputs", []), project["namedInputs"], set())
            for key in found: count[f"wrapped, lists {key}"] += 1
            if not found & set(folders): samples.append(f"{project['name']}:{name}")
count["file lists"] = len(marks)
print(json.dumps(count, indent=1))
print(len(samples), "wrapped targets without a driver file:", *samples[:10])
