"""🐍️ An independent reading of `🧫️fixtures/🔣️.json`: what the gate answers at each step, with its own record of what was checked."""
import hashlib, json, pathlib, sys

fixture = json.loads((pathlib.Path(__file__).parent / "🧫️fixtures" / "🔣️.json").read_text(encoding="utf-8"))


def digest(files, paths):
    """#️⃣ What the files at these paths hold now."""
    return tuple((path, hashlib.sha256(files[path].encode()).hexdigest() if path in files else None) for path in sorted(paths))


def play(case):
    """▶️ One case: a check finishes between the question and the second look."""
    files, record, checks, rows = {}, {}, 0, []
    for step in case["steps"]:
        files.update(step.get("files", {}))
        if not any(path.startswith("tool/") for path in case["members"]):
            rows.append(["passed", "passed", checks])
            continue
        content = digest(files, case["members"])
        known = record.get(content)
        stale = known is None or known["state"] == "red" and digest(files, known["named"]) != known["seen"] or known["state"] == "unavailable" and step["atMs"] - known["at"] >= fixture["retryMs"]
        first = known["state"] if known and (not stale or known["state"] == "unavailable") else "pending" if stale else known["state"]
        if stale:
            checks += 1
            answer = step["answer"]
            if answer == "broken":
                record[content] = {"state": "unavailable", "at": step["atMs"]}
            else:
                named = sorted({name for row in answer for name in (row["path"], row["target"]) if name})
                record[content] = {"state": "red" if answer else "passed", "named": named, "seen": digest(files, named)}
        rows.append([first, record[content]["state"], checks])
    return rows


wrong = [[case["name"], play(case)] for case in fixture["cases"] if play(case) != [step["expected"] for step in case["steps"]]]
if wrong:
    print(json.dumps(wrong, ensure_ascii=False), file=sys.stderr)
    sys.exit(1)
print(json.dumps({"cases": len(fixture["cases"])}))
