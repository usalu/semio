"""🚚️ An independent reading of `🧫️fixtures/🚚️new-files.json`: which own edits stay on the machine while their new files are not sent, and what they wait for."""
import json, pathlib, posixpath, re, sys

fixture = json.loads((pathlib.Path(__file__).parent / "🧫️fixtures" / "🚚️new-files.json").read_text(encoding="utf-8"))


def references(path, files):
    """🔗️ The files a source of the fixtures imports."""
    return [posixpath.normpath(posixpath.join(posixpath.dirname(path), name)) for name in re.findall(r'import\s+"(\.[^"]+)"', files.get(path, ""))]


def play(case):
    """▶️ One case, step by step."""
    files, journal, own, was_new, refused, rows = dict(case["before"]), {}, set(), set(), {}, []

    def record(paths):
        for path in paths:
            journal.setdefault(path, set()).add(files[path])

    def unsent(path):
        if path not in files or path in case["tracked"]:
            return False
        return path not in journal or files[path] not in journal[path] and path in was_new

    for step in case["steps"]:
        if step.get("journalBeforeWrite"):
            record(step["journal"])
        files.update(step["write"])
        own |= set(step["write"])
        if not step.get("journalBeforeWrite"):
            record(step["journal"])
        refused.update(step["refused"])
        first = {path for path in own if unsent(path) and all(name in files for name in references(path, files))}
        while True:
            stuck = {path for path in first if any(name in own and unsent(name) and name not in first for name in references(path, files))}
            if not stuck:
                break
            first -= stuck
        rest = own - first
        waits, seen, todo = set(), set(), list(rest)
        while todo:
            path = todo.pop()
            for name in references(path, files):
                if name not in files:
                    waits.add(name)
                    continue
                if unsent(name):
                    waits.add(name)
                    was_new.add(name)
                if name not in seen and (name in own or unsent(name)):
                    seen.add(name)
                    todo.append(name)
        own = rest if waits else set()
        rows.append({"held": sorted(own), "waits": sorted(f"{name} ({refused[name]})" if name in refused else name for name in waits)})
    return rows


wrong = [[case["name"], play(case)] for case in fixture["cases"] if play(case) != [step["expected"] for step in case["steps"]]]
if wrong:
    print(json.dumps(wrong, ensure_ascii=False), file=sys.stderr)
    sys.exit(1)
print(json.dumps({"cases": len(fixture["cases"])}))
