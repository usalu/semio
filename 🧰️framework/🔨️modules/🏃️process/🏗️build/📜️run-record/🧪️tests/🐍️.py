#!/usr/bin/env python3
"""📜️ Independent oracle of the run records. It shares no code with `../🟦️.ts`: it recomputes the run ids and the run folders a bound removes from the language-agnostic fixture, with the standard library only.

usage: python3 -I 🐍️.py   check the fixture, exit 0 when every case agrees, 1 on any mismatch
Python 3.9 compatible."""
import datetime, json, os, re, sqlite3, stat, sys, tempfile
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
POLICY = json.load(open(os.path.join(HERE, "..", "🧬️schema", "🔣️.json"), encoding="utf8"))["definitions"]["Policy"]["const"]
FIXTURE = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf8"))


def run_id(at_ms, pid, random):
    moment = datetime.datetime(1970, 1, 1, tzinfo=datetime.timezone.utc) + datetime.timedelta(milliseconds=at_ms)
    return "%s%03dZ-%d-%s" % (moment.strftime("%Y%m%dT%H%M%S"), at_ms % 1000, pid, random)


def removed(case):
    bound, now, alive = case["bound"], case["nowMs"], set(case["alive"])
    pattern = re.compile(bound["directoryPattern"])
    idle = [e for e in case["entries"] if e["directory"] and pattern.search(e["name"]) and not (e["record"] is not None and e["record"]["state"] == "running" and e["record"]["pid"] in alive)]
    idle.sort(key=lambda e: (-e["newestMs"], e["name"]))
    aged = set()
    referenced = set(case.get("referenced", []))
    for index, entry in enumerate(idle):
        record = entry["record"]
        clean = record is not None and record["state"] == "finished" and record.get("exitCode") == 0
        limit = bound["maximumAgeMilliseconds"] if clean else bound["failedMaximumAgeMilliseconds"]
        if index >= bound["keepNewest"] and entry["name"] not in referenced and now - entry["newestMs"] > limit:
            aged.add(entry["name"])
    gone = set(aged)
    if "maximumBytes" in bound:
        total = sum(0 if e["name"] in aged else e.get("bytes", 0) for e in idle)
        beyond = [e for i, e in enumerate(idle) if i >= bound["keepNewest"] and e["name"] not in aged and e["name"] not in referenced][::-1]
        def clean_of(e):
            return e["record"] is not None and e["record"]["state"] == "finished" and e["record"].get("exitCode") == 0
        for entry in [e for e in beyond if clean_of(e)] + [e for e in beyond if not clean_of(e)]:
            if total <= bound["maximumBytes"]:
                break
            gone.add(entry["name"])
            total -= entry.get("bytes", 0)
    return sorted(gone)


FAILURE = json.load(open(os.path.join(HERE, "..", "🧬️schema", "🔣️.json"), encoding="utf8"))["definitions"]["Failure"]["const"]


def hits(line, rule):
    """One declared matcher against one line: optional prefix, ordered fragments, forbidden fragments."""
    if "starts" in rule and not line.startswith(rule["starts"]):
        return False
    position = 0
    for fragment in rule.get("contains", []):
        found = line.find(fragment, position)
        if found == -1:
            return False
        position = found + len(fragment)
    return not any(fragment in line for fragment in rule.get("excludes", [])) and ("regex" not in rule or re.search(rule["regex"], line) is not None)


def take(line, rule):
    start = line.find(rule["after"])
    if start == -1:
        return None
    rest = line[start + len(rule["after"]):]
    if "until" in rule and rule["until"] in rest:
        rest = rest.split(rule["until"], 1)[0]
    rest = rest.strip()
    return rest or None


def first_failure(lines):
    for number, line in enumerate(lines):
        rule = next((r for r in FAILURE["patterns"] if hits(line, r)), None)
        if rule is None:
            continue
        message = line.strip() + (" " + lines[number + 1].strip() if rule.get("followLine") and number + 1 < len(lines) else "")
        found = {"kind": rule["kind"], "line": message[:FAILURE["lineCharacters"]]}
        for task in FAILURE["tasks"]:
            if rule["kind"] not in task["kinds"]:
                continue
            scope = task["scope"]
            order = [number] if scope == "same" else range(number, len(lines)) if scope == "after" else range(number, -1, -1)
            name = next((n for n in (take(lines[i], task) for i in order if hits(lines[i], task)) if n), None)
            if name:
                found["task"] = name
                break
        return found
    return None


def route(case, maximum):
    root, state = Path(case["root"]), case["state"]
    default = root.joinpath(*POLICY["directory"])
    if state is not None and state != "relative" and len(state.encode("utf-16-le")) // 2 <= maximum and root not in Path(state).parents and root != Path(state):
        return Path(state).joinpath(*POLICY["directory"][1:]).as_posix()
    checkout = POLICY["sealedCheckout"]
    if case["markers"] and root.parent.name == checkout["directory"] and re.fullmatch(r"[a-f0-9]{%d}" % checkout["idCharacters"], root.name):
        return root.parent.parent.joinpath(*POLICY["directory"]).as_posix()
    return default.as_posix()


def private_storage():
    expected = FIXTURE["privateStorage"]
    modes = POLICY.get("privateStorage")
    if {key: expected[key] for key in ("directoryMode", "fileMode")} != modes:
        return False
    if os.name != "posix":
        return True
    with tempfile.TemporaryDirectory(prefix="run-mode-", dir=os.environ.get("SEMIO_TEST_ARTIFACT_DIR")) as root:
        for index, mask in enumerate(expected["creationUmasks"]):
            directory = Path(root) / str(index)
            before = os.umask(mask)
            try:
                directory.mkdir(mode=modes["directoryMode"])
                for name in expected["files"]:
                    descriptor = os.open(directory / name, os.O_CREAT | os.O_EXCL | os.O_WRONLY, modes["fileMode"])
                    os.close(descriptor)
                staged = directory / "next-record"
                descriptor = os.open(staged, os.O_CREAT | os.O_EXCL | os.O_WRONLY, modes["fileMode"])
                os.close(descriptor)
                staged.replace(directory / POLICY["recordFile"])
            finally:
                os.umask(before)
            if stat.S_IMODE(directory.stat().st_mode) != expected["directoryMode"]:
                return False
            if any(stat.S_IMODE((directory / name).stat().st_mode) != expected["fileMode"] for name in expected["files"]):
                return False
    return True


def windows_private_storage():
    cases = json.loads((Path(HERE) / "🧫️fixtures/windows-storage.json").read_text(encoding="utf-8"))
    query = """
        SELECT NOT :reparse AND :owner AND :count = 1 AND :kind = 0 AND
               :mask = 2032127 AND :size >= 12 AND :trustee AND
               CASE WHEN :directory THEN :protected AND :flags = 3
                    ELSE :flags IN (0, 16) END
    """
    with sqlite3.connect(":memory:") as db:
        return all(bool(db.execute(query, row["facts"]).fetchone()[0]) == row["admitted"] for row in cases)


def main():
    mismatches = int(not private_storage()) + int(not windows_private_storage())
    if mismatches:
        print("MISMATCH private storage")
    owner = Path(HERE).parents[1] / "📸️checkout-snapshot" / "🧬️schema" / "🔣️.json"
    protocol = json.loads(owner.read_text(encoding="utf8"))["definitions"]["Protocol"]["const"]
    if POLICY["sealedCheckout"] != {"directory": protocol["directory"], "idCharacters": protocol["idCharacters"], "markers": [protocol["receiptName"], protocol["rowsName"]]}:
        mismatches += 1
        print("MISMATCH sealed checkout placement")
    machine = owner.parents[2] / "🏠️machine-state" / "🧬️schema" / "🔣️.json"
    maximum = json.loads(machine.read_text(encoding="utf8"))["definitions"]["Protocol"]["const"]["maximumDirectoryCharacters"]
    for case in FIXTURE["routing"]:
        got = route(case, maximum)
        if got != case["expected"]:
            mismatches += 1
            print("MISMATCH route", case, got)
    for row in FIXTURE["ids"]:
        got = run_id(row["atMs"], row["pid"], row["random"])
        if got != row["id"] or not re.search(POLICY["idPattern"], got):
            mismatches += 1
            print("MISMATCH id", row, got)
    for case in FIXTURE["selections"]:
        got = removed(case)
        if got != sorted(case["removed"]):
            mismatches += 1
            print("MISMATCH", case["name"], got)
    identity_schema = os.path.join(HERE, "..", "..", "..", "🔖️identity", "🧬️schema", "🔣️.json")
    with open(identity_schema, encoding="utf8") as source:
        tolerance = json.load(source)["definitions"]["Policy"]["const"]["toleranceMilliseconds"]
    for case in FIXTURE["outcomes"]:
        record = case["record"]
        deadline = record["startedAtMs"] + tolerance
        birth = case["birth"]
        if record["state"] == "finished":
            outcome = "finished"
        elif birth == "gone" or deadline < case["bootAtMs"] or isinstance(birth, int) and deadline < birth:
            outcome = "lost"
        else:
            outcome = "unverified"
        if outcome != case["outcome"]:
            mismatches += 1
            print("MISMATCH", case["name"], outcome)
    if POLICY["ownerToleranceMilliseconds"] != tolerance:
        mismatches += 1
        print("MISMATCH owner tolerance")
    for case in FIXTURE["abandons"]:
        record, birth = case["record"], case["birth"]
        deadline = record["startedAtMs"] + tolerance
        if record["state"] != "running":
            reason = None
        elif case["bootAtMs"] > deadline:
            reason = "boot-changed"
        elif birth == "gone":
            reason = "owner-gone"
        elif isinstance(birth, int) and birth > deadline:
            reason = "pid-reused"
        else:
            reason = None
        if reason != case["reason"]:
            mismatches += 1
            print("MISMATCH abandon", case["name"], reason)
    for case in FIXTURE["failures"]:
        got = first_failure(case["lines"])
        if got != case["expected"]:
            mismatches += 1
            print("MISMATCH failure", case["name"], got)
    print("%d ids, %d selections, %d abandons, %d failures, %d mismatches" % (len(FIXTURE["ids"]), len(FIXTURE["selections"]), len(FIXTURE["abandons"]), len(FIXTURE["failures"]), mismatches))
    return 1 if mismatches else 0


if __name__ == "__main__":
    sys.exit(main())
