"""Independent oracle of the owner record census: the key of a record is the first 24 hex digits of the sha256 of the owner root, a dash and the first 12 hex digits of the sha256 of the compact JSON of the sorted selected targets (null when none) and the sorted selected inputs; a root is present when `<key>.json` is among the names of the directory. Reads {"cases"} from the file in argv[1] and prints, per case, the sorted present roots."""
import hashlib
import json
import sys


def digest(text):
    return hashlib.sha256(text.encode("utf8")).hexdigest()


def key(root, targets=None, inputs=()):
    facts = json.dumps([None if targets is None else sorted(set(targets)), sorted(set(inputs))], separators=(",", ":"), ensure_ascii=False)
    return digest(root)[:24] + "-" + digest(facts)[:12]


def census(case):
    names = set(case["names"])
    return sorted(root for root in case["roots"] if key(root, case["selections"][root]["selectedTargets"], case["selections"][root]["selectedInputs"]) + ".json" in names)


print(json.dumps([census(case) for case in json.load(open(sys.argv[1], encoding="utf8"))["cases"]], ensure_ascii=False))
