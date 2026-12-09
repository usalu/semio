#!/usr/bin/env python3
"""👀️ Independent oracle of the folder watch fixture. It shares no code with `../🦀️.rs`: it replays every scenario on a temporary folder and decides with a plain snapshot comparison (names, sizes and times of the accepted files down to the declared depth) whether a watcher must be notified, using the standard library only.

usage: python3 -I 🐍️.py   check the fixture, exit 0 when every scenario agrees, 1 on any mismatch
Python 3.9 compatible."""
import json, os, shutil, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf8"))
RULE = FIXTURE["accept"]


def accepted(name):
    return name.endswith(RULE["suffix"]) and (RULE["hidden"] or not name.startswith("."))


def snapshot(root, depth):
    found = {}
    stack = [(root, 0)]
    while stack:
        folder, level = stack.pop()
        for entry in os.scandir(folder):
            if entry.is_dir(follow_symlinks=False):
                found[entry.path] = None
                if level < depth:
                    stack.append((entry.path, level + 1))
            elif accepted(entry.name):
                stat = entry.stat()
                found[entry.path] = (stat.st_size, stat.st_mtime_ns)
    return found


def apply(root, step):
    at = lambda key: os.path.join(root, step[key]) if key in step else None
    if at("mkdir"):
        os.makedirs(at("mkdir"), exist_ok=True)
    if at("stage"):
        os.makedirs(os.path.dirname(at("stage")), exist_ok=True)
        open(at("stage"), "w").close()
    if at("move"):
        os.rename(at("move"), at("to"))
    if at("write"):
        with open(at("write"), "w") as handle:
            handle.write(step.get("text", ""))
    if at("remove"):
        os.remove(at("remove"))


def main():
    bad = 0
    for scenario in FIXTURE["scenarios"]:
        root = tempfile.mkdtemp(prefix="folder-watch-oracle-")
        try:
            for step in scenario["setup"]:
                apply(root, step)
            before = snapshot(root, scenario["depth"])
            for step in scenario["steps"]:
                apply(root, step)
            changed = snapshot(root, scenario["depth"]) != before
            if changed != scenario["notified"]:
                bad += 1
                print("MISMATCH", scenario["name"], changed, scenario["notified"])
        finally:
            shutil.rmtree(root, ignore_errors=True)
    print("%d scenarios, %d mismatches" % (len(FIXTURE["scenarios"]), bad))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
