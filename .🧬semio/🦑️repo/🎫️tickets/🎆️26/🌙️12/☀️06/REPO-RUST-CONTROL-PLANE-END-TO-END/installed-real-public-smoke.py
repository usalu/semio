"""Bounded opt-in checks of real installed Repo ingress and fleet reporting."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys

def fleet_result(code, text):
    try:
        data = json.loads(text)
    except (ValueError, TypeError) as error:
        raise ValueError("Fleet report is not JSON") from error
    if not isinstance(data, dict) or type(data.get("version")) is not int or data["version"] != 1 or not isinstance(data.get("workers"), list) or "error" in data:
        raise ValueError("Fleet report is not a versioned worker report")
    rows = data["workers"]
    if not rows:
        raise ValueError("Fleet report has no worker observations")
    if any(not isinstance(row, dict) or not isinstance(row.get("origin"), str) or not row["origin"] or not isinstance(row.get("kind"), str) or not row["kind"] for row in rows):
        raise ValueError("Fleet worker report is malformed")
    blocked = sum(row["kind"] != "ready" for row in rows)
    if code != (1 if blocked else 0):
        raise ValueError("Fleet exit disagrees with worker readiness")
    ready = len(rows) - blocked
    return {"workers": len(rows), "blocked": blocked, "readyWorkers": ready, "ready": ready > 0}

def tool_result(code, text):
    if code != 0 or re.fullmatch(r"v[0-9]+\.[0-9]+\.[0-9]+(?:[-+][0-9A-Za-z.-]+)?\s*", text) is None:
        raise ValueError("Registered Node version query failed")
    return text.strip()

def self_test():
    good = [
        (0, {"version": 1, "workers": [{"origin": "a", "kind": "ready"}]}, (0, 1, True)),
        (1, {"version": 1, "workers": [{"origin": "a", "kind": "no-record"}]}, (1, 0, False)),
        (1, {"version": 1, "workers": [{"origin": "a", "kind": "ready"}, {"origin": "b", "kind": "no-record"}]}, (1, 1, True)),
    ]
    for code, report, expected in good:
        value = fleet_result(code, json.dumps(report))
        assert (value["blocked"], value["readyWorkers"], value["ready"]) == expected
    for code, report in [(0, good[1][1]), (1, good[0][1]), (0, {"version": 1, "workers": []}), (2, {"version": 1, "workers": [], "error": "no-workers"}), (2, {"version": 1, "workers": [], "error": "store-unavailable"}), (0, {"version": True, "workers": []}), (0, {"version": 1, "workers": [{}]})]:
        try:
            fleet_result(code, json.dumps(report))
        except ValueError:
            pass
        else:
            raise AssertionError("Invalid fleet result accepted")
    assert tool_result(0, "v24.1.2\n") == "v24.1.2"
    for code, output in [(1, "v24.1.2"), (0, "not-node"), (0, "v1.2.3\nextra")]:
        try:
            tool_result(code, output)
        except ValueError:
            pass
        else:
            raise AssertionError("Invalid tool result accepted")
    print("installed real smoke pure cases passed")

def run(binary):
    environment = dict(os.environ, SEMIO_REPO_SELF_REINSTALL="off")
    for args, check in [
        (["tools", "exec", "--light", "--language=en", "node", "--", "-p", "process.version"], tool_result),
        (["fleet", "why-not-ready", "--json", "--language=en"], fleet_result),
    ]:
        result = subprocess.run([str(binary), *args], env=environment, capture_output=True, text=True, timeout=60)
        value = check(result.returncode, result.stdout)
        print(json.dumps({"check": args[0], "result": value}), flush=True)

if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        self_test()
    elif len(sys.argv) == 2:
        run(Path(sys.argv[1]).resolve(strict=True))
    else:
        raise SystemExit("Pass installed Repo binary or --self-test")
