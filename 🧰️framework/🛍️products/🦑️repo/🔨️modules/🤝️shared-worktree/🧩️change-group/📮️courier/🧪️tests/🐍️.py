"""🐍️ An independent reading of `🧫️fixtures/🔣️.json`: what the hub says about an announced row and what the worker does when a publication arrives."""
import json, pathlib, posixpath, re, sys

fixture = json.loads((pathlib.Path(__file__).parent / "🧫️fixtures" / "🔣️.json").read_text(encoding="utf-8"))


def verdict(case):
    """⚖️ The first reason that applies, else take."""
    states = {row["state"] for row in case["elsewhere"]}
    reasons = [
        ("refused", "refused" in case),
        ("replayed", "delete" in case["history"] or case["committed"] is True),
        ("known", bool(case["history"]) or case["live"] == case["sha256"]),
        ("exists", case["live"] is not None),
        ("rival", case["rival"] or "other" in states),
        ("stale", case["ageMs"] > 60000),
        ("wait", not case["complete"] or case["committed"] is None or "unknown" in states),
        ("unreachable", "unreachable" in states),
    ]
    return next((word for word, applies in reasons if applies), "take")


def refusal(case):
    """🚫️ Which fixture paths may leave a machine at all."""
    path, parts = case["path"], case["path"].split("/")
    if ".." in parts or parts[0] in (".git", ".cache") or path.endswith(".tmp") or {"🤖️generated", "🗑️generated"} & set(parts):
        return "not-shared"
    name = parts[-1]
    if name.startswith(".env") or name.endswith(".pem") or re.search(r"PRIVATE KEY-----|AKIA[0-9A-Z]{16}", case["content"]):
        return "credential"
    return None


def limit(case):
    """🧮️ Thirty-two a machine, sixty-four a round, in the given order."""
    left, result = 64, []
    for machine, count in case["machines"]:
        taken = min(count, 32, left)
        left -= taken
        if taken:
            result.append([machine, taken])
    return result


def proposal(case):
    """🧭️ The one version that the machines who published an importer hold."""
    held = {row["sha256"] for row in case["versions"] if row["machine"] in case["publishers"]}
    return held.pop() if len(held) == 1 else None


def manifest(case):
    """📦️ Why a new manifest may not be created yet."""
    text = case["text"]
    if text.count("[") != text.count("]"):
        return "undecidable: not readable"
    members = re.search(r"members\s*=\s*\[([^\]]*)\]", text)
    named = re.findall(r'"([^"]+)"', members.group(1)) if members else []
    named += re.findall(r'path\s*=\s*"([^"]+)"', text)
    for name in named:
        if "*" in name:
            return f"undecidable: glob {name}"
        target = posixpath.normpath(posixpath.join(posixpath.dirname(case["path"]), name, "Cargo.toml"))
        if target.startswith(".."):
            return f"undecidable: {name} leaves the tree"
        if target not in case["here"]:
            return f"names {target}, which is not here"
    return None


def excuse(case):
    """🪦️ Why silence of a machine does not hold a file back."""
    if case["retired"]:
        return "retired"
    if not case["enrolled"]:
        return "never-enrolled"
    return "silent" if case["attestedAgeMs"] is not None and case["attestedAgeMs"] > 2 * 86400000 else None


def ask(case):
    """🕸️ All, then fifths, then one by one; a reply counts only for the paths it was asked."""
    answered, calls, left = set(), [], list(case["paths"])
    for size in (len(left), -(-len(left) // 5), 1):
        for start in range(0, len(left), size):
            part = left[start:start + size]
            calls.append(len(part))
            if len(part) <= case["upTo"]:
                answered |= {path for path in part if path not in case["never"] and not (path in case["damaged"] and len(part) > 1)}
        left = [path for path in left if path not in answered]
        if not left:
            break
    return {"answered": [path for path in case["paths"] if path in answered], "calls": calls}


def blocked(case):
    """⏳️ Who is named after three silent turns, at most once an hour."""
    count, said, lines = {}, {}, []
    for turn in case["turns"]:
        now = {(machine, row) for machine, rows in turn["unanswered"].items() for row in rows}
        count = {key: count.get(key, 0) + 1 for key in now}
        out = []
        for machine in sorted({machine for machine, _ in count}):
            number = sum(1 for key, turns in count.items() if key[0] == machine and turns >= 3)
            if number and turn["atMs"] - said.get(machine, -10**12) >= 3600000:
                said[machine] = turn["atMs"]
                out.append([machine, number])
        lines.append(out)
    return lines


def absence(case):
    """📂️ Up the folders until one is listed; its names say whether the next part is there."""
    parts, calls = case["path"].split("/"), 0
    for depth in range(len(parts) - 1, -1, -1):
        calls += 1
        names = case["listed"].get("/".join(parts[:depth]))
        if names is None or any("\ufffd" in name for name in names):
            continue
        there = parts[depth].lower() in [name.lower() for name in names]
        verdict = "absent" if not there else "present" if depth == len(parts) - 1 else "unknown"
        return {"expected": verdict, "calls": calls}
    return {"expected": "unknown", "calls": calls}


def arrival(case):
    """📬️ Whose bytes are in the file now and which publication the journals name."""
    live, latest, head, announced = case["live"], case["latest"], case["head"], case["announced"]
    changed = "keep" if live != latest else "wait"
    if head is None:
        return changed
    if head["own"] and head["sha256"] == live or not head["own"] and head["sha256"] == latest and latest not in announced:
        return "settled"
    if head["sha256"] not in announced:
        return "report"
    if live != head["sha256"]:
        return changed
    if latest is None:
        return "report"
    if latest != head["sha256"]:
        return "restore"
    return "settled" if case["settledMs"] >= 120000 else "wait"


wrong = [[c["name"], verdict(c)] for c in fixture["verdicts"] if verdict(c) != c["expected"]]
wrong += [[c["name"], refusal(c)] for c in fixture["refusals"] if refusal(c) != c["expected"]]
wrong += [[c["name"], limit(c)] for c in fixture["limits"] if limit(c) != c["expected"]]
wrong += [[c["name"], proposal(c)] for c in fixture["proposals"] if proposal(c) != c["expected"]]
wrong += [[c["name"], manifest(c)] for c in fixture["manifests"] if manifest(c) != c["expected"]]
wrong += [[c["name"], excuse(c)] for c in fixture["excuses"] if excuse(c) != c["expected"]]
wrong += [[c["name"], ask(c)] for c in fixture["asks"] if ask(c) != c["expected"]]
wrong += [[c["name"], blocked(c)] for c in fixture["blocked"] if blocked(c) != [t["expected"] for t in c["turns"]]]
wrong += [[c["name"], absence(c)] for c in fixture["absences"] if absence(c) != {"expected": c["expected"], "calls": c["calls"]}]
wrong += [[c["name"], arrival(c)] for c in fixture["arrivals"] if arrival(c) != c["expected"]]
if wrong:
    print(json.dumps(wrong, ensure_ascii=False), file=sys.stderr)
    sys.exit(1)
print(json.dumps({"cases": sum(len(fixture[key]) for key in ("verdicts", "arrivals", "refusals", "limits", "proposals", "manifests", "excuses", "asks", "blocked", "absences"))}))
