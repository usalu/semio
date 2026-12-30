"""🕸️ An independent reading of `🧫️fixtures/🕸️groups.json`: what goes together and whether it may."""
import json, pathlib, posixpath, re, sys

fixture = json.loads((pathlib.Path(__file__).parent / "🧫️fixtures" / "🕸️groups.json").read_text(encoding="utf-8"))


def targets(path, text):
    """🔗️ The relative imports of a fixture source."""
    if not path.endswith(".ts"):
        return []
    return [posixpath.normpath(posixpath.join(posixpath.dirname(path), name)) for name in re.findall(r'import\s+"(\.[^"]+)"', text)]


def judge(case):
    """👥️ Follow the references, join what refers to each other, then the first reason."""
    live, files, links, external, missing, over = case["live"], dict(case["announced"]), {}, {}, {}, set()
    queue = sorted(files)
    while queue:
        path = queue.pop(0)
        for target in targets(path, files[path]):
            options = [target] if posixpath.splitext(target)[1] else [target + ".ts"]
            found = options[0]
            if found in live and found not in files:
                external.setdefault(path, []).append(found)
            elif found in files:
                links.setdefault(path, []).append(found)
            elif found in case["worker"]:
                if len(files) >= case["limit"]:
                    over.add(path)
                    continue
                files[found] = case["worker"][found]
                queue.append(found)
                links.setdefault(path, []).append(found)
            else:
                missing.setdefault(path, []).append(target)
    referrers = {path: {importer for importer, text in live.items() if path in targets(importer, text)} for path in files}
    group = {path: {path} for path in files}

    def join(left, right):
        merged = group[left] | group[right]
        for member in merged:
            group[member] = merged

    for path, found in links.items():
        for target in found:
            join(path, target)
    linked = {path for path, found in links.items() for path in [path, *found]}

    def data(path):
        return not path.endswith(".ts") and path not in linked and path not in missing

    first = {}
    for path in sorted(files):
        if data(path) and not referrers[path] and path not in case["waiting"]:
            join(path, first.setdefault(posixpath.dirname(path), path))
    result = []
    for members in sorted({tuple(sorted(value)) for value in group.values()}):
        lacking = sorted({name for path in members for name in missing.get(path, [])})
        is_test = lambda path: "🧪️" in path or ".test." in path
        if lacking or any(path in over for path in members):
            verdict = "half"
        elif any(path in case["waiting"] or referrers[path] - set(members) for path in members):
            verdict = "take"
        elif all(is_test(path) for path in members) and any(not is_test(found) for path in members for found in external.get(path, [])):
            verdict = "take"
        elif all(data(path) for path in members):
            folder = posixpath.dirname(members[0])
            beside = {}
            for name in live:
                other = posixpath.dirname(name)
                if other != folder and posixpath.dirname(other) == posixpath.dirname(folder):
                    beside.setdefault(other, set()).add(posixpath.basename(name))
            alike = sum(all(posixpath.basename(path) in names for path in members) for names in beside.values())
            verdict = "take" if 2 * alike > len(beside) else "ask-author"
        else:
            verdict = "ask-author"
        result.append({"files": list(members), "verdict": verdict, "missing": lacking})
    return result


wrong = [[case["name"], judge(case)] for case in fixture["cases"] if judge(case) != case["expected"]]
if wrong:
    print(json.dumps(wrong, ensure_ascii=False), file=sys.stderr)
    sys.exit(1)
print(json.dumps({"cases": len(fixture["cases"])}))
