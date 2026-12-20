#!/usr/bin/env python3
"""⏱️ Independent oracle of the unchanged-backlog fixture: how many events the republish holds, how many paths wait in the queue, how many files must be written (the paths that end on new content) and the digest of the final tree; standard library only, sharing no code with the Rust twin. `--write` stores the numbers in the fixture, no argument checks them.
@see ./🧫️fixtures/⏱️unchanged-backlog.json
"""
import hashlib, json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE = os.path.join(HERE, "🧫️fixtures", "⏱️unchanged-backlog.json")


def path_of(p, directories):
    return f"d{p % directories}/f{p}.txt"


def initial(p):
    return f"path {p} " + "y" * (p % 40)


def final(p, changed_every):
    return initial(p) + " changed" if p % changed_every == 0 else initial(p)


def numbers(fixture):
    paths, rounds, every, directories = fixture["paths"], fixture["rounds"], fixture["changedEvery"], fixture["directories"]
    rows = sorted((path_of(p, directories), final(p, every)) for p in range(paths))
    digest = hashlib.sha256("".join(f"{path}\t{hashlib.sha256(text.encode()).hexdigest()}\n" for path, text in rows).encode()).hexdigest()
    return {"events": paths * rounds, "queuedPaths": paths, "changedPaths": sum(1 for p in range(paths) if p % every == 0), "treeDigest": digest, "guards": guards(fixture)}


def guards(fixture):
    head = fixture["guardHead"]
    rows = {}
    for case in fixture["guards"]:
        missing = case["tamper"] == "missing"
        same_size = not missing and len(case["bytes"].encode()) == len(head.encode())
        stamp_trusted = same_size and case["mtime"] == "recorded" and case["trusted"]
        rows[case["name"]] = {"settledUnchanged": stamp_trusted, "fileAfter": "absent" if missing else "local"}
    return rows


def main():
    fixture = json.load(open(FIXTURE))
    expected = numbers(fixture)
    if "--write" in sys.argv:
        fixture["expected"] = expected
        json.dump(fixture, open(FIXTURE, "w"), ensure_ascii=False, indent=2)
        open(FIXTURE, "a").write("\n")
        return 0
    if fixture["expected"] != expected:
        print("fixture and oracle differ", file=sys.stderr)
        return 1
    print(f"ok {expected['events']} events {expected['changedPaths']} writes {expected['treeDigest'][:12]}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
