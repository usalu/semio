"""🐍️ Recomputes every key of the language-agnostic fixture with Python's hashlib, independent of the TypeScript implementation.

Usage: python3 🐍️.py [--write]
"""
import hashlib, json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE = os.path.join(HERE, "🔣️.json")


def keys(parts):
    head = ["protocol\tdependency-stamp/v1", "lock\t" + parts["lock"]]
    head += ["input\t%s\t%s" % (r["path"], r["sha256"]) for r in sorted(parts["inputs"], key=lambda r: r["path"].encode())]
    head += ["manifest\t%s\t%s" % (r["path"], r["sha256"]) for r in sorted(parts["manifests"], key=lambda r: r["path"].encode())]
    head += ["store\t%s\t%s" % (parts["store"]["path"], parts["store"]["identity"])]
    tail = ["generation\t" + parts["generation"]] + ["receipt\t" + n for n in sorted(parts["receipts"], key=lambda n: n.encode())]
    digest = lambda lines: hashlib.sha256(("\n".join(lines) + "\n").encode()).hexdigest()
    return digest(head + tail), digest(head)


def main():
    data = json.load(open(FIXTURE, encoding="utf-8"))
    bad = 0
    for case in data["cases"]:
        key, source = keys(case["parts"])
        if "--write" in sys.argv:
            case["key"], case["source"] = key, source
        elif (case["key"], case["source"]) != (key, source):
            bad += 1
            print("MISMATCH", case["name"])
    if "--write" in sys.argv:
        json.dump(data, open(FIXTURE, "w", encoding="utf-8"), ensure_ascii=False, indent=2)
        open(FIXTURE, "a").write("\n")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
