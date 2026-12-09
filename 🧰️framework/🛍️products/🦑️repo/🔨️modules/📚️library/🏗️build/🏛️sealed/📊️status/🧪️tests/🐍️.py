"""🐍️ Independent model of the sealed promotion status: decides the view and the lines of every case of the vector file from the facts and the texts of the schema. Run with a path to the vector file and a path to the schema, prints the expected view and lines as JSON."""
import json
import re
import sys


def fill(text, values):
    return re.sub(r"\{(\w+)\}", lambda m: str(values[m.group(1)]) if m.group(1) in values else m.group(0), text)


def age(words, milliseconds):
    seconds = max(0, milliseconds // 1000)
    if seconds < 60:
        return fill(words["second"], {"count": seconds})
    if seconds < 3600:
        return fill(words["minute"], {"count": seconds // 60})
    if seconds < 86400:
        return fill(words["hour"], {"count": seconds // 3600})
    return fill(words["day"], {"count": seconds // 86400})


def view_of(facts, limit):
    doors = [row for row in facts["pointers"] if row["door"]]
    pool = doors if doors else facts["pointers"]
    ordered = sorted(pool, key=lambda row: (-row["promotedAtMs"], row["entry"]))
    paths = sorted(set(facts["changed"]))
    attempt = facts["attempt"]
    return {
        "sealed": None if not ordered else {"digest": ordered[0]["digest"], "files": ordered[0]["files"], "promotedAtMs": ordered[0]["promotedAtMs"]},
        "attempt": None if attempt is None else {"atMs": attempt["atMs"], "outcome": "promoted" if attempt["verdict"] == "commit" else "not-promoted", "reason": attempt["reason"], "digest": attempt["digest"]},
        "drift": {"count": len(paths), "examples": paths[:limit]},
    }


def lines_of(language, view, now, texts, digits):
    text = texts[language]
    out = []
    if view["sealed"] is None:
        out.append(text["sealedNone"])
    else:
        out.append(fill(text["sealed"], {"digest": view["sealed"]["digest"][:digits], "files": view["sealed"]["files"], "age": age(text["age"], now - view["sealed"]["promotedAtMs"])}))
    if view["attempt"] is None:
        out.append(text["attemptNone"])
    else:
        a = view["attempt"]
        key = "attemptPromoted" if a["outcome"] == "promoted" else "attemptNotPromoted"
        out.append(fill(text[key], {"age": age(text["age"], now - a["atMs"]), "reason": a["reason"], "label": text["reasons"].get(a["reason"], a["reason"])}))
    drift = view["drift"]
    if drift["count"] == 0:
        out.append(text["driftNone"])
    else:
        out.append(fill(text["drift"], {"count": drift["count"]}))
        out.extend(fill(text["driftExample"], {"path": path}) for path in drift["examples"])
        if drift["count"] > len(drift["examples"]):
            out.append(fill(text["driftMore"], {"more": drift["count"] - len(drift["examples"])}))
    return out


def main():
    vector = json.load(open(sys.argv[1], encoding="utf8"))
    schema = json.load(open(sys.argv[2], encoding="utf8"))["definitions"]
    policy, texts = schema["Policy"]["const"], schema["Texts"]["const"]
    result = {}
    for case in vector["cases"]:
        view = view_of(case["facts"], policy["exampleLimit"])
        result[case["name"]] = {"view": view, "en": lines_of("en", view, case["nowMs"], texts, policy["digestCharacters"]), "de": lines_of("de", view, case["nowMs"], texts, policy["digestCharacters"])}
    print(json.dumps(result, ensure_ascii=False, sort_keys=True))


main()
