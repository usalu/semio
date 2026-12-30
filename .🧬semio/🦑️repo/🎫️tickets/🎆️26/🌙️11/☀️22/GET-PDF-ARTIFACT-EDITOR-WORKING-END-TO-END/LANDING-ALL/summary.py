#!/usr/bin/env python3
"""📊️ Compares the runs on `base` and `all`: `suites.sh report` prints markdown tables and counts."""
import collections, json, re, sys
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import runner

SHORT = [("🧰️framework/", "F/"), ("F/🛍️products/💻️os/", "OS/"), ("OS/🔨️modules/📺️renderer/🧑‍🎨engine/", "R/"), ("R/🧱️elements/", "E/"), ("F/🔨️modules/", "M/")]


def short(path):
    for long, brief in SHORT:
        path = path.replace(long, brief)
    return path.replace("/🟦️.tsx", "/ (tsx)").replace("/🟦️.ts", "/")


def cell(result):
    if result is None:
        return "-"
    values = collections.Counter(result["cases"].values())
    if result["code"] == "timeout":
        return "timeout"
    if not result["cases"]:
        return "0 run" if result["code"] == 0 else "no load"
    return f"{values['pass']} pass" + (f", {values['fail']} fail" if values["fail"] else "") + (f", {values['skip']} skip" if values["skip"] else "")


def reason(result):
    log = re.sub(r"\x1b\[[0-9;]*m", "", Path(result["log"]).read_text(errors="replace"))
    for label, pattern in (("needs cargo, rustc, repo or tsc (blocked here)", r"blocked by rehearsal"), ("sandbox path too deep for the copy", r"private-repository-parent-too-deep"),
                           ("Playwright or browser missing", r"(?i)playwright|browserType\.launch|Executable doesn't exist"), ("wasm or generated build output missing", r"(?i)\.wasm|_bg\.js|🤖️generated.*(?:ENOENT|resolve)"),
                           ("a file outside the copy or a built file is missing", r"ENOENT|is missing|Cannot find module|Failed to resolve import"), ("test timeout", r"(?i)timed out|timeout"),
                           ("needs a launcher or provider variable", r"SEMIO_[A-Z_]+|Explicit .* required|designation required"), ("assertion", r"AssertionError|expect\(")):
        if re.search(pattern, log):
            return label
    return "other error"


def classify(before, after):
    fail = lambda r: {k for k, v in r["cases"].items() if v == "fail"} if r else set()
    passed = lambda r: {k for k, v in r["cases"].items() if v == "pass"} if r else set()
    new, fixed = fail(after) & passed(before), fail(before) - fail(after)
    if before is None:
        return "new test, passes" if after and runner.status(after) == "pass" else "new test, " + (runner.status(after) if after else "deleted")
    if after is None:
        return "removed with its file"
    if new:
        return f"NEW ({len(new)})"
    if runner.status(after) == "pass":
        return "fixed" if runner.status(before) != "pass" else "same"
    if runner.status(after) == "not-run":
        return "not run"
    return "already there" + (f", {len(fixed)} fixed" if fixed else "")


def main():
    after, before = runner.done("all"), runner.done("base")
    jobs = dict(runner.plan("all")[0])
    changed = set(json.loads((runner.WORK / "discovery.json").read_text())["changed"])
    rows, evidence = [], collections.Counter()
    for path in sorted(set(after) | set(before)):
        a, b = after.get(path), before.get(path)
        exists = (runner.WORK / "base" / path).is_file()
        verdict = classify(b, a) if (b or not exists) else "same"
        notable = verdict != "same" or path in changed or any(n in path for n in runner.NAMED)
        if a and runner.status(a) != "pass":
            evidence[reason(a) if not verdict.startswith("NEW") else "new failure"] += 1
        if notable:
            rows.append((0 if verdict.startswith("NEW") else 1 if "fixed" in verdict else 2 if "already" in verdict or verdict == "not run" else 3, short(path), cell(b) if exists else "absent", cell(a), verdict))
    print("| Suite | base | all | class |\n| --- | --- | --- | --- |")
    for _, *row in sorted(rows):
        print("| `" + row[0] + "` | " + " | ".join(row[1:]) + " |")
    print("\nWhy files do not pass on `all` (first matching sign in the log):\n")
    for name, count in evidence.most_common():
        print(f"- {name}: {count}")
    for side, results in (("all", after), ("base", before)):
        print(f"\n{side}: {len(results)} files {dict(collections.Counter(runner.status(r) for r in results.values()))}; tests {dict(collections.Counter(v for r in results.values() for v in r['cases'].values()))}")
    blind = [p for p in after if not after[p]["cases"] and p in before and not before[p]["cases"] and runner.status(after[p]) != "not-run"]
    print(f"files that load on neither side: {len(blind)}")
    new_cases = sum(1 for p, r in after.items() for k in r["cases"] if before.get(p) and k not in before[p]["cases"])
    vanished = [(short(p), len(g)) for p, r in before.items() if (g := {k for k, v in r["cases"].items() if v == "pass"} - set(after.get(p, {}).get("cases", {})))]
    print(f"tests that are new in files also run on base: {new_cases}; passing tests that vanish: {vanished or 'none'}")
    removed = [short(p) for p in before if p not in after]
    print(f"files only on base: {removed}")
    print(f"selected but not runnable alone (register or helper modules): {len(runner.plan('all')[1])}")


main()
