"""🩺️ Independent oracle of the gaps of a live tree and of which a changeset closes: exits non-zero naming what differs from the fixture."""
import json, os, posixpath, re, sys

table = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🔣️.json"), encoding="utf-8"))
tree, rules = table["tree"], table["rules"]


def imports(text):
    return re.findall(r'''(?m)^\s*(?:import|export)\b[^;'"]*?(?:from\s*)?["'](\.{1,2}/[^"'\n]+)["']''', text) + re.findall(r'''import\(\s*["'](\.{1,2}/[^"'\n]+)["']''', text)


def references(manifest, text):
    paths = re.findall(r'\bpath\s*=\s*"([^"]+)"', text)
    members = re.search(r"(?m)^members\s*=\s*\[(.*?)\]", text)
    paths += re.findall(r'"([^"]+)"', members.group(1)) if members else []
    return [posixpath.normpath(posixpath.join(posixpath.dirname(manifest), path, "Cargo.toml")) for path in paths]


def gaps():
    found = []
    for file, text in tree.items():
        if not any(file.startswith(root + "/") for root in rules["roots"]) or set(file.split("/")) & set(rules["skipped"]) or not file.endswith(".ts"):
            continue
        for specifier in imports(text):
            target = posixpath.normpath(posixpath.join(posixpath.dirname(file), specifier))
            if not {target, target + ".ts", target + "/index.ts"} & set(tree):
                found.append(["import", file, target])
    seen, pending = set(), list(table["manifests"]["roots"])
    while pending:
        manifest = pending.pop()
        if manifest in seen:
            continue
        seen.add(manifest)
        for named in references(manifest, tree[manifest]):
            if "*" in named:
                pattern = re.escape(named).replace(r"\*", "[^/]*")
                pending += [path for path in tree if re.fullmatch(pattern, path)]
            elif named in tree:
                pending.append(named)
            else:
                found.append(["manifest", manifest, named])
    return [list(gap) for gap in sorted({tuple(gap) for gap in found})]


def closed(case, gap):
    kind, file, target = gap
    if file in case["delete"] or target in case["write"]:
        return True
    text = case["write"].get(file)
    if text is None:
        return False
    if kind == "import":
        return target not in [posixpath.normpath(posixpath.join(posixpath.dirname(file), s)) for s in imports(text)]
    return target not in references(file, text)


wrong = ["gaps"] if gaps() != sorted(table["gaps"]) else []
wrong += [case["name"] for case in table["cases"] if sorted(gap[2] for gap in table["gaps"] if closed(case, gap)) != sorted(case["closed"])]
if wrong:
    sys.exit("differs: " + ", ".join(wrong))
print(len(table["cases"]))
