"""🦶️ Independent oracle of the footprint fingerprints: recomputes every expected value of `🔣️.json` from its inputs with Python's own hashing, and `check` fails when the fixture and the oracle disagree."""
import hashlib, json, math, sys, pathlib

POLICY = {"fingerprintLength": 24}


def half_up(value):
    return int(math.floor(value + 0.5))


def stat_fingerprint(row):
    if row is None:
        return "none"
    if row["type"] == "d":
        return "d:%d" % row["mode"]
    return "%s:%d:%d:%d" % (row["type"], row["size"], half_up(row["mtimeMs"]), row["mode"])


def listing_fingerprint(entries):
    lines = sorted(e if isinstance(e, str) else "%s\0%s" % (e["name"], e["type"]) for e in entries)
    return hashlib.sha256("\n".join(lines).encode("utf-8")).hexdigest()[: POLICY["fingerprintLength"]]


def real_fingerprint(value, root):
    if value == root:
        return "~"
    if value.startswith(root + "/"):
        return "~" + value[len(root):]
    return value


def failure_fingerprint(code):
    return "E:" + code if code in ("ENOENT", "ENOTDIR") else "X:" + code


def compute(fixture):
    return {
        "stat": [dict(case, expect=stat_fingerprint(case["input"])) for case in fixture["stat"]],
        "listing": [dict(case, expect=listing_fingerprint(case["input"])) for case in fixture["listing"]],
        "real": [dict(case, expect=real_fingerprint(case["value"], case["root"])) for case in fixture["real"]],
        "failure": [dict(case, expect=failure_fingerprint(case["code"])) for case in fixture["failure"]],
    }


if __name__ == "__main__":
    path = pathlib.Path(sys.argv[2])
    fixture = json.loads(path.read_text(encoding="utf-8"))
    expected = compute(fixture)
    if sys.argv[1] == "write":
        path.write_text(json.dumps(expected, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    elif sys.argv[1] == "check":
        if expected != fixture:
            sys.exit("fixture and oracle disagree")
