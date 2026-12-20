#!/usr/bin/env python3
"""⏱️ Independent oracle of the set-backlog fixture: the synthetic journal of marked change sets (set s, member m puts path `s<s % directories>/set<s>/m<m>.txt` with the text `set <s> member <m>`), the tree the joiner must reach and its digest; standard library only, sharing no code with the Rust twin. `--write` stores the numbers in the fixture, no argument checks them.
@see ./🧫️fixtures/⏱️set-backlog.json
"""
import hashlib, json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE = os.path.join(HERE, "🧫️fixtures", "⏱️set-backlog.json")


def path_of(s, m, directories):
    return f"s{s % directories}/set{s}/m{m}.txt"


def content_of(s, m):
    return f"set {s} member {m}"


def final_tree(sets, members, directories):
    rows = sorted((path_of(s, m, directories), content_of(s, m)) for s in range(sets) for m in range(members))
    digest = hashlib.sha256("".join(f"{path}\t{hashlib.sha256(text.encode()).hexdigest()}\n" for path, text in rows).encode()).hexdigest()
    return len(rows), digest


def main():
    fixture = json.load(open(FIXTURE, encoding="utf-8"))
    paths, digest = final_tree(fixture["sets"], fixture["members"], fixture["directories"])
    if "--write" in sys.argv:
        fixture["expected"] = {"paths": paths, "treeDigest": digest}
        with open(FIXTURE, "w", encoding="utf-8") as handle:
            json.dump(fixture, handle, ensure_ascii=False, indent=2)
            handle.write("\n")
        return 0
    if fixture["expected"] != {"paths": paths, "treeDigest": digest}:
        print("fixture and oracle differ", file=sys.stderr)
        return 1
    print(f"ok {paths} paths {digest[:12]}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
