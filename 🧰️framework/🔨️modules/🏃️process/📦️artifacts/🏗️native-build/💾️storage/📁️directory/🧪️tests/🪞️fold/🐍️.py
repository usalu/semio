"""🧮️ Independent oracle of the directory fold laws: reads only the language-agnostic rows and the directory schema, shares no code with the TypeScript implementation and prints one JSON object with the census groups, the allocation outcomes, the tree collisions and the name admissions."""
import json, sys, unicodedata

rows = json.load(open(sys.argv[1], encoding="utf8"))
protocol = json.load(open(sys.argv[2], encoding="utf8"))["definitions"]["Protocol"]["const"]


def fold(name, convert):
    return unicodedata.normalize("NFC", convert(unicodedata.normalize("NFC", name)))


def census(names):
    parent = {name: name for name in names}

    def find(name):
        while parent[name] != name:
            name = parent[name]
        return name

    for convert in (str.lower, str.upper):
        seen = {}
        for name in names:
            key = fold(name, convert)
            for other in seen.setdefault(key, []):
                parent[find(name)] = find(other)
            seen[key].append(name)
    groups = {}
    for name in names:
        group = groups.setdefault(find(name), [])
        if name not in group:
            group.append(name)
    return sorted((sorted(group) for group in groups.values() if len(group) > 1), key=lambda group: group[0])


def allocation(row):
    if row["sensitive"]:
        return "sensitive"
    refusal = "caseInsensitive" if row["kind"] == "exchange" else "caseUnverified"
    return "fold-safe" if refusal in protocol["foldSafeRefusals"] else "refused"


def tree(entries):
    directories = {"/virtual": []}
    for entry in entries:
        parts = entry.rstrip("/").split("/")
        parent = "/virtual" + ("/" + "/".join(parts[:-1]) if len(parts) > 1 else "")
        directories.setdefault(parent, []).append(parts[-1])
        if entry.endswith("/"):
            directories.setdefault("/virtual/" + "/".join(parts), [])
    return [{"directory": path, "groups": census(names)} for path, names in sorted(directories.items()) if census(names)]


print(json.dumps({
    "census": {row["id"]: census(row["names"]) for row in rows["census"]},
    "allocation": {row["id"]: allocation(row) for row in rows["allocation"]},
    "tree": {row["id"]: tree(row["entries"]) for row in rows["tree"]},
    "names": {row["id"]: row["mode"] == "sensitive" or not census(row["names"]) for row in rows["names"]},
    "refusalText": {"foldCollision": protocol["foldGuard"]["texts"]},
}, sort_keys=True))
