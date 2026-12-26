"""🧮️ Independent progress-retirement oracle: retain live, unknown, missing, newest and recently written scopes; retire only older, confirmed-dead scopes with bytes."""
import json
import sys


def retire(case):
    scopes = case["scopes"]
    living = any(s["holder"] == "live" for s in scopes)
    current = None if living else max(scopes, key=lambda s: (s["newestMs"], s["identity"]), default=None)
    out = [
        s for s in scopes
        if s["holder"] == "dead" and s is not current and s["bytes"] > 0 and case["nowMs"] - s["newestMs"] >= case["protectedMs"]
    ]
    return [s["identity"] for s in sorted(out, key=lambda s: (s["newestMs"], s["identity"]))]


print(json.dumps([retire(case) for case in json.load(open(sys.argv[1], encoding="utf8"))["cases"]]))
