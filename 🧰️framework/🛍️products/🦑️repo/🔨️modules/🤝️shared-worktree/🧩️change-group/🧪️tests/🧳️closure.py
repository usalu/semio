"""🧳️ An independent reading of `🧫️fixtures/🧳️closure.json`: its own reference reader, union of related edits, and order by repeated removal."""
import json, pathlib, posixpath, re, sys

fixture = json.loads((pathlib.Path(__file__).parent / "🧫️fixtures" / "🧳️closure.json").read_text(encoding="utf-8"))


def references(path, text, files):
    """🔗️ The files a source of the fixtures names."""
    base = posixpath.dirname(path)
    if path.endswith(".ts"):
        found = re.findall(r'(?:import|from)\s*\(?\s*"(\.[^"]+)"', text)
    elif path.endswith(".rs"):
        found = re.findall(r'include_str!\(\s*"([^"]+)"', text) + re.findall(r'#\[path\s*=\s*"([^"]+)"\]', text)
    elif path.endswith("Cargo.toml"):
        members = re.search(r"members\s*=\s*\[([^\]]*)\]", text)
        found = [m + "/Cargo.toml" for m in re.findall(r'"([^"]+)"', members.group(1))] if members else []
        found += re.findall(r'^path\s*=\s*"([^"]+)"', text, re.M)
        if "[package]" in text:
            found += [target for target in ("src/lib.rs", "src/main.rs") if posixpath.normpath(posixpath.join(base, target)) in files]
    else:
        found = []
    return [posixpath.normpath(posixpath.join(base, name)) for name in found]


def closed(case):
    files, maximum = case["files"], case.get("maximum", 256)
    edits = {edit["path"]: edit for edit in case["edits"]}
    needs, lacks = {path: set() for path in edits}, {path: [] for path in edits}
    for path, edit in edits.items():
        now = [] if edit.get("deleted") else references(path, files[path], files)
        old = references(path, edit["before"], files) if "before" in edit else None
        for target in now:
            if target not in files:
                lacks[path].append(target)
            other = edits.get(target)
            if other and target != path and (not path.endswith("Cargo.toml") or old is None or other.get("created") or target not in old):
                needs[path].add(target)
        needs[path].update(t for t in old or [] if edits.get(t, {}).get("deleted") and t != path)

    def reach(start):
        seen, todo = set(), [start]
        while todo:
            for target in needs[todo.pop()]:
                if target not in seen:
                    seen.add(target)
                    todo.append(target)
        return seen

    group = {path: {path} for path in edits}
    for left in edits:
        for right in edits:
            if right in needs[left] or set(lacks[left]) & set(lacks[right]):
                merged = group[left] | group[right]
                for member in merged:
                    group[member] = merged
    result = []
    for members in sorted({tuple(sorted(value)) for value in group.values()}):
        cycles = {tuple(sorted({m} | {t for t in reach(m) if m in reach(t)})) for m in members}
        done, order = set(), []
        while cycles:
            free = [c for c in cycles if all(needs[m] <= done | set(c) for m in c)]
            first = min(free, key=lambda c: (not any(edits[m].get("created") for m in c), c[0]))
            cycles.remove(first)
            done |= set(first)
            order.append(first)
        parts, part = [], []
        for cycle in order:
            if part and len(part) + len(cycle) > maximum:
                parts.append((part, False))
                part = []
            part = part + list(cycle)
            if len(cycle) > maximum:
                parts.append((part, True))
                part = []
        if part:
            parts.append((part, False))
        incomplete = set()
        for part, oversized in parts:
            missing = {t for m in part for t in lacks[m]} | {t for m in part for t in needs[m] if t in incomplete}
            if oversized:
                missing.add(part[0])
            if missing:
                incomplete |= set(part)
            result.append({"members": part, "missing": sorted(missing)})
    return result


wrong = [[case["name"], closed(case)] for case in fixture["cases"] if closed(case) != case["expected"]]
versions = json.loads((pathlib.Path(__file__).parent / "🧫️fixtures" / "🧳️versions.json").read_text(encoding="utf-8"))


def judged(case):
    """🖋️ The same judgement: the first publisher of a content is its author, the author with more published members is taken first."""
    first = {}
    for put in case["puts"]:
        first.setdefault((put["path"], put["sha256"]), put["origin"])
    authors = []
    for machine in case["machines"]:
        own = [e for e in machine["edits"] if first.get((e["path"], e["sha256"]), machine["origin"]) == machine["origin"]]
        published = sum((e["path"], e["sha256"]) in first for e in own)
        authors.append((-published, machine["origin"], machine, own))
    claimed, sets, rivals = {}, [], {}
    for _, origin, machine, own in sorted(authors, key=lambda a: a[:2]):
        for found in closed({"files": machine["files"], "edits": [{"path": e["path"]} for e in own]}):
            against = next((claimed[m] for m in found["members"] if m in claimed), None)
            if against is None:
                sets.append({"origin": origin, **found})
                claimed.update({m: origin for m in found["members"]})
            else:
                rivals.setdefault((origin, against), []).extend(found["members"])
    return {"sets": sets, "rivals": [{"origin": o, "against": a, "members": sorted(m)} for (o, a), m in rivals.items()]}


wrong += [[case["name"], judged(case)] for case in versions["cases"] if judged(case) != case["expected"]]
print(json.dumps({"cases": len(fixture["cases"]) + len(versions["cases"]), "wrong": wrong}, ensure_ascii=False))
sys.exit(1 if wrong else 0)
