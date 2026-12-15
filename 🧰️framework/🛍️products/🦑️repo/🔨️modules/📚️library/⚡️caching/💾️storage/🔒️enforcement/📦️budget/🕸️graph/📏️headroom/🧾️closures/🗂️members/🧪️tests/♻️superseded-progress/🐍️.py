"""Independent oracle of the retirement of superseded owner checkpoint generations: a scope is current when a living holder names it, or, when no holder lives, when it is the newest written (ties by the greater identity); every other scope with bytes is retired, oldest first, unless it was written within the protected idle time. Reads {"cases"} from the file in argv[1] and prints, per case, the retired identities in retirement order."""
import json
import sys


def retire(case):
    scopes = case["scopes"]
    living = any(s["holder"] == "live" for s in scopes)
    current = None if living else max(scopes, key=lambda s: (s["newestMs"], s["identity"]), default=None)
    out = [
        s for s in scopes
        if s["holder"] != "live" and s is not current and s["bytes"] > 0 and case["nowMs"] - s["newestMs"] >= case["protectedMs"]
    ]
    return [s["identity"] for s in sorted(out, key=lambda s: (s["newestMs"], s["identity"]))]


print(json.dumps([retire(case) for case in json.load(open(sys.argv[1], encoding="utf8"))["cases"]]))
