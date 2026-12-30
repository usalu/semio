"""🐍️ An independent reading of `🧫️fixtures/🔣️.json`: which arrivals are looked at, which added names they lack and what the verdict is."""
import json, pathlib, re, sys

fixture = json.loads((pathlib.Path(__file__).parent / "🧫️fixtures" / "🔣️.json").read_text(encoding="utf-8"))
TOKEN = re.compile(r"""//[^\n]*|/\*[\s\S]*?\*/|"((?:[^"\\\n]|\\.)*)"|'((?:[^'\\\n]|\\.){0,40})'|`((?:[^`\\]|\\.)*)`|([^\W\d][\w$]*|\$[\w$]*)""")


def names(text):
    """🏷️ Identifiers and short literals, comments removed."""
    found = set()
    for double, single, tick, word in TOKEN.findall(text):
        if word:
            found.add(word)
        for literal in (double, single, tick):
            if literal and len(literal) <= 40:
                found.add(literal)
    return found


def suspicious(case):
    """🕵️ Another machine than the hub, over a put of other content, without a known base, on a shared file."""
    parts = case["path"].split("/")
    return case["origin"] != "g1-server" and case["headOperation"] == "put" and not case["sameContent"] and not case["baseKnown"] and not case["path"].endswith(".tmp") and "🤖️generated" not in parts


def judge(case):
    """⚖️ A used export first, then an unknown head base, then the added names."""
    added = names(case["head"]) - names(case["headBase"]) if case["headBaseKnown"] else set()
    absent = added - names(case["put"])
    for other in case["neighbours"]:
        absent -= names(other)
    lost = len(added) >= 3 and 2 * len(absent) > len(added)
    used = any(case["importers"].values())
    verdict = "gone-export" if used else "unknown" if not case["headBaseKnown"] else "lost-names" if lost else "fine"
    return {"added": len(added), "lost": lost, "verdict": verdict}


wrong = [[c["name"], suspicious(c)] for c in fixture["suspicions"] if suspicious(c) != c["expected"]]
wrong += [[c["name"], judge(c)] for c in fixture["names"] if judge(c) != c["expected"]]
wrong += [[c["name"]] for c in fixture["breaks"] if ("breaks-tools" if set(c["after"]) - set(c["before"]) else "fine") != c["expected"]]
if wrong:
    print(json.dumps(wrong, ensure_ascii=False), file=sys.stderr)
    sys.exit(1)
print(json.dumps({"cases": sum(len(fixture[key]) for key in ("suspicions", "names", "breaks"))}))
