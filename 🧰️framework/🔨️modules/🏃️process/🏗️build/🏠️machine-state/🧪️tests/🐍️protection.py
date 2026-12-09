#!/usr/bin/env python3
"""🛡️ Independent oracle of the protected-folder classification. It shares no code with `../🟦️.ts`: it recomputes every case of `🧫️fixtures/protection.json` from the written rule (macOS only; below the home folders Documents, Desktop, Downloads, iCloud Drive, cloud storage, or below /Volumes; case-insensitive; whole path segments), every `provisioned` case and every case of `🧫️fixtures/decision.json` (where the state is kept: declaration, protection, provisioned state, marker, probe): a checkout keeps its own state when `<root>/.cache/b` is a real directory.

usage: python3 -I 🐍️protection.py   exit 0 when every case agrees, 1 on any mismatch
Python 3.9 compatible."""
import json, os, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE = json.load(open(os.path.join(HERE, "🧫️fixtures", "protection.json"), encoding="utf8"))
DECISION = json.load(open(os.path.join(HERE, "🧫️fixtures", "decision.json"), encoding="utf8"))
FOLDERS = ["Documents", "Desktop", "Downloads", "Library/Mobile Documents", "Library/CloudStorage"]


def protected(platform, home, path):
    if platform != "darwin":
        return False
    parts = path.lower().strip("/").split("/")
    for folder in [["volumes"]] + [home.lower().strip("/").split("/") + f.lower().split("/") for f in FOLDERS]:
        if parts[:len(folder)] == folder:
            return True
    return False


def provisioned(root):
    path = os.path.join(root, ".cache", "b")
    return os.path.isdir(path) and not os.path.islink(path)


def provisioned_mismatches():
    found = []
    for row in FIXTURE["provisioned"]:
        with tempfile.TemporaryDirectory() as root:
            for entry in row["directories"]:
                os.makedirs(os.path.join(root, entry), exist_ok=True)
            for entry in row["files"]:
                open(os.path.join(root, entry), "w").close()
            if provisioned(root) != row["provisioned"]:
                found.append(row)
    return found


def decide(f):
    if f["declared"]:
        return ("declared", False, "none", False, False)
    if not f["protected"]:
        return ("checkout", False, "none", False, False)
    if not f["provisioned"]:
        return ("default", False, "none", False, False)
    if f["marker"] == "fresh":
        return ("default", False, "keep", False, False)
    probe = f["probe"]
    if probe == "unprobed":
        return ("checkout", True, "none", False, False)
    if probe == "hung":
        return ("default", False, "write", True, False)
    if probe == "failed":
        return ("checkout", False, "none", False, True)
    return ("checkout", False, "clear" if f["marker"] == "stale" else "none", False, False)


def decision_mismatches():
    found = []
    for row in DECISION["cases"]:
        e = row["expected"]
        if decide(row["facts"]) != (e["directory"], e["probe"], e["marker"], e["notice"], e["fail"]):
            found.append(row)
    return found


def marker(text, now):
    if text is None:
        return "none"
    try:
        row = json.loads(text)
        age = now - row["checkedMilliseconds"]
        return "fresh" if row["choice"] == "default" and 0 <= age <= 86400000 else "stale"
    except Exception:
        return "stale"


def marker_mismatches():
    return [row for row in DECISION["markers"] if marker(row["text"], row["now"]) != row["expected"]]


def main():
    mismatches = [row for row in FIXTURE["cases"] if protected(row["platform"], FIXTURE["home"], row["path"]) != row["protected"]] + provisioned_mismatches() + decision_mismatches() + marker_mismatches()
    for row in mismatches:
        print("MISMATCH", row)
    return 1 if mismatches else 0


if __name__ == "__main__":
    sys.exit(main())
