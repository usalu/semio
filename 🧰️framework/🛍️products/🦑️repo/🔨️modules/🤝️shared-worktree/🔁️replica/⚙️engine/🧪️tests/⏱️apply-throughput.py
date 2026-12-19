#!/usr/bin/env python3
"""⏱️ Independent oracle of the apply-throughput fixture: the synthetic journal (every event of index i writes path i % unique, so a later event supersedes an earlier one), the final tree it must produce and the digest of that tree; standard library only, sharing no code with the Rust or TypeScript twins. `--write` stores the numbers in the fixture, no argument checks them.
@see ./🧫️fixtures/⏱️apply-throughput.json
"""
import hashlib, json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE = os.path.join(HERE, "🧫️fixtures", "⏱️apply-throughput.json")


def path_of(p, directories):
    return f"d{p % directories}/e{p % 7}/f{p}.txt"


def content_of(i):
    return f"content {i} " + "x" * (i % 50)


def final_tree(events, superseded_percent, directories):
    unique = events * (100 - superseded_percent) // 100
    last = {}
    for i in range(events):
        last[i % unique] = i
    rows = sorted((path_of(p, directories), content_of(i)) for p, i in last.items())
    digest = hashlib.sha256("".join(f"{path}\t{hashlib.sha256(text.encode()).hexdigest()}\n" for path, text in rows).encode()).hexdigest()
    return unique, digest


def main():
    fixture = json.load(open(FIXTURE))
    unique, digest = final_tree(fixture["events"], fixture["supersededPercent"], fixture["directories"])
    if "--write" in sys.argv:
        fixture["expected"] = {"uniquePaths": unique, "treeDigest": digest}
        json.dump(fixture, open(FIXTURE, "w"), ensure_ascii=False, indent=2)
        open(FIXTURE, "a").write("\n")
        return 0
    if fixture["expected"] != {"uniquePaths": unique, "treeDigest": digest}:
        print("fixture and oracle differ", file=sys.stderr)
        return 1
    print(f"ok {unique} paths {digest[:12]}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
