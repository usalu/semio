"""🔭️ An independent reading of `🧫️fixtures/🔭️scope.json`: which files the guard would hold, with its own ignore matcher and import reader."""
import json, pathlib, posixpath, re, sys

fixture = json.loads((pathlib.Path(__file__).parent / "🧫️fixtures" / "🔭️scope.json").read_text(encoding="utf-8"))
NOT_SOURCE = {".git", "node_modules", "target", ".cache", "🗑️generated", "🎫️tickets", "🧫️fixtures", "__pycache__"}


def ignored(path):
    """🙈️ The few rule forms of the fixture: a bare name, `**/name/`, `/rooted/` and their negation."""
    parts, verdict = path.split("/"), False
    for end in range(1, len(parts) + 1):
        prefix, verdict = "/".join(parts[:end]), False
        for line in fixture["ignore"].splitlines():
            negate, rule = line.startswith("!"), line.lstrip("!")
            folder, rule = rule.endswith("/"), rule.rstrip("/")
            if folder and end == len(parts):
                continue
            if rule.startswith("**/"):
                rule = rule[3:]
            if "/" in rule:
                hit = prefix == rule.lstrip("/")
            else:
                hit = parts[end - 1] == rule
            if hit:
                verdict = not negate
        if verdict:
            return True
    return False


def shared(path):
    return not ignored(path) and not NOT_SOURCE.intersection(path.split("/"))


def missing(path, files):
    text, found = files[path], []
    pattern = r'^import "([^"]+)";' if path.endswith(".ts") else r'include_str!\("([^"]+)"\)'
    for reference in re.findall(pattern, text, re.M):
        target = posixpath.normpath(posixpath.join(posixpath.dirname(path), reference))
        if target not in files and shared(target):
            found.append(target)
    return sorted(found)


wrong = []
for case in fixture["cases"]:
    held, counts, received = [], {"received": 0, "unindexed": 0}, case.get("received", {})
    for path in case["changed"]:
        if not shared(path):
            continue
        verdict = received.get(path, False)
        if verdict is True:
            counts["received"] += 1
            continue
        if verdict is None:
            counts["unindexed"] += 1
        names = missing(path, case["files"])
        if names:
            held.append([path, names])
    if held != case["expected"] or ("counts" in case and counts != case["counts"]):
        wrong.append([case["name"], held, counts])
print(json.dumps({"cases": len(fixture["cases"]), "wrong": wrong}, ensure_ascii=False))
sys.exit(1 if wrong else 0)
