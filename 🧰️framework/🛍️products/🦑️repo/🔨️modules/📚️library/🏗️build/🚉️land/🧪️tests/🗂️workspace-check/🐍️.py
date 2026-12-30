"""🗂️ Independent oracle of the workspace check: exits non-zero naming every case whose verdict or named manifest differs from the fixture."""
import json, os, re, sys


def error(output, tree):
    """The error lines, free of the tree, and the last manifest they name."""
    lines = [line.strip() for line in output.replace(tree + "/", "").split("\n") if line.strip()]
    start = next((at for at, line in enumerate(lines) if line.startswith("error")), 0)
    text = "\n".join(lines[start:])
    named = re.findall(r"`([^`]*Cargo\.toml)`", text)
    return text, named[-1] if named else None


def verdict(case):
    """Passed on success; unverified unless both sides say which manifest fails; live-red when both say the same."""
    if case["overlay"]["status"] == 0:
        return "passed"
    mine, manifest = error(case["overlay"]["output"], "/overlay")
    if case["overlay"]["status"] is None or manifest is None or case["live"]["status"] is None:
        return "unverified"
    if case["live"]["status"] == 0:
        return "caused"
    theirs, other = error(case["live"]["output"], "/live")
    if other is None:
        return "unverified"
    return "live-red" if theirs == mine else "caused"


def namer(output):
    """Who names the missing manifest: the workspace, else the package that depends on it."""
    text = output.replace("/overlay/", "")
    found = re.search(r"referenced by workspace at `([^`]+)`", text) or re.search(r"as a dependency of package `[^`]*\(([^)`]+)\)`", text)
    return found.group(1) if found else "-"


table = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🔣️.json"), encoding="utf-8"))
wrong = [case["name"] for case in table["cases"] if verdict(case) != case["verdict"] or (error(case["overlay"]["output"], "/overlay")[1] or "Cargo.toml") != case["manifest"] or namer(case["overlay"]["output"]) != case["by"]]
if wrong:
    sys.exit("differs: " + ", ".join(wrong))
print(len(table["cases"]))
