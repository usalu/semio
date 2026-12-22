"""Independent oracle of `remoteCauseV1`: prints kind, signal and first failing test of every vector of cause.json, found with its own regular expressions and the signal table of the Python runtime instead of the code of the implementation."""
import json, re, signal, sys

def name_of(number):
    try:
        return signal.Signals(number).name
    except ValueError:
        return None

def classify(case):
    if case.get("cancelled"):
        return {"kind": "cancelled", "signal": None, "test": None}
    if case.get("timedOut"):
        return {"kind": "timeout", "signal": None, "test": None}
    code = case["exitCode"]
    named = case.get("signal") or (name_of(code - 128) if 128 < code <= 192 else None)
    if named:
        return {"kind": "signal", "signal": named, "test": None}
    text = re.sub(r"\x1b\[[0-9;]*m", "", case["stderr"] + "\n" + case["stdout"])
    failed = re.search(r"^\(fail\) (.+?)(?: \[[\d.]+m?s\])?$", text, re.M)
    if failed:
        return {"kind": "failing-test", "signal": None, "test": failed.group(1)}
    ran = re.search(r"^\((?:pass|fail|skip|todo)\) ", text, re.M)
    loaded = re.search(r"^(?:error|SyntaxError|ReferenceError|TypeError|ResolveMessage|BuildMessage)\b", text, re.M)
    if loaded and not ran:
        return {"kind": "no-test-ran", "signal": None, "test": None}
    return {"kind": "exit", "signal": None, "test": None}

rows = json.load(open(sys.argv[1], encoding="utf8"))
print(json.dumps([classify(row["input"]) for row in rows]))
