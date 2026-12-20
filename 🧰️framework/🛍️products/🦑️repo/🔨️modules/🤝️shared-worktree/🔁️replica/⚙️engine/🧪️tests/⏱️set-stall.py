#!/usr/bin/env python3
"""⏱️ Independent oracle of the set-stall fixture: the final tree of one change set (member m puts `set/m<m>.txt` with `memberBytes` characters led by `member <m> `) and the ordinary files (`plain/p<i>.txt`); standard library only, sharing no code with the Rust twin. `--write` stores the numbers in the fixture, no argument checks them.
@see ./🧫️fixtures/⏱️set-stall.json
"""
import hashlib, json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE = os.path.join(HERE, "🧫️fixtures", "⏱️set-stall.json")


def member_text(m, size):
    head = f"member {m} "
    return head + "z" * (size - len(head))


def numbers(fixture):
    rows = [(f"set/m{m}.txt", member_text(m, fixture["memberBytes"])) for m in range(fixture["members"])]
    rows += [(f"plain/p{i}.txt", f"plain {i}") for i in range(fixture["plainPaths"])]
    rows.sort()
    digest = hashlib.sha256("".join(f"{path}\t{hashlib.sha256(text.encode()).hexdigest()}\n" for path, text in rows).encode()).hexdigest()
    return {"paths": len(rows), "treeDigest": digest}


def main():
    fixture = json.load(open(FIXTURE, encoding="utf-8"))
    expected = numbers(fixture)
    if "--write" in sys.argv:
        fixture["expected"] = expected
        with open(FIXTURE, "w", encoding="utf-8") as handle:
            json.dump(fixture, handle, ensure_ascii=False, indent=2)
            handle.write("\n")
        return 0
    if fixture["expected"] != expected:
        print("fixture and oracle differ", file=sys.stderr)
        return 1
    print(f"ok {expected['paths']} paths {expected['treeDigest'][:12]}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
