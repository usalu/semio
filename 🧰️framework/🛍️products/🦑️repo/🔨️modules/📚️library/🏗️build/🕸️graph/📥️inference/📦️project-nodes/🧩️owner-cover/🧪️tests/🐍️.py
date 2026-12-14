"""Independent oracle of the covering owner selections: a stored record covers an asked selection when its stem starts with the sha256 digest (24 hex digits) of the owner root, its record file and its selection file exist, its selected targets are a strict superset of the asked targets and its selected inputs are the same set. Reads {"cases"} from argv[1] and prints, per case, the covering stems ordered by number of targets, then stem."""
import hashlib
import json
import sys


def digest(text):
    return hashlib.sha256(text.encode("utf8")).hexdigest()


def stem(root, targets, inputs):
    facts = json.dumps([sorted(set(targets)), sorted(set(inputs))], separators=(",", ":"), ensure_ascii=False)
    return digest(root)[:24] + "-" + digest(facts)[:12]


def covering(case):
    own = digest(case["root"])[:24] + "-"
    asked = set(case["targets"])
    present = set(case["names"])
    me = stem(case["root"], case["targets"], case["inputs"])
    out = []
    for name in sorted(present):
        if not name.startswith(own) or not name.endswith(".selection.json"):
            continue
        key = name[: -len(".selection.json")]
        if key == me or key + ".json" not in present:
            continue
        named = case["selections"].get(name)
        if named is None:
            continue
        wide = set(named["selectedTargets"])
        if len(wide) <= len(asked) or not asked <= wide or sorted(set(named["selectedInputs"])) != sorted(set(case["inputs"])):
            continue
        out.append((len(named["selectedTargets"]), key))
    return [key for _, key in sorted(out)]


print(json.dumps([covering(case) for case in json.load(open(sys.argv[1], encoding="utf8"))["cases"]], ensure_ascii=False))
