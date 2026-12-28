"""↩️ Makes `WAY-BACK-from-the-new-start-program-stage`: the start program and the wrapper `boot.sh` installed since 22 December (57: eabfd0a6 and 3cd1f7b3), unchanged except for the number, which is one above the highest number that is installed here, on live or in any stage. Run it again right before it is needed; it puts nothing live.

Usage: python3 -I make-way-back.py [<number>]"""
import glob
import hashlib
import json
import os
import re
import sys

ROOT = "/Users/ueli/Documents/semio/"
HOME = os.path.expanduser("~/.local/share/semio/")
ENTRY = os.path.expanduser("~/Library/Application Support/semio/fleet/entry/boot.mjs")
PROGRAM = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs"
WRAPPER = PROGRAM.replace("🟨️.mjs", "🐚️.sh")
STAGE = "WAY-BACK-from-the-new-start-program-stage"
KEPT = HOME + "start-program-57-of-22-December.mjs"
KEPT_WRAPPER = HOME + "start-program-57-of-22-December.sh"
LINE = re.compile(r"^export const bootVersionV1=(\d+);$", re.M)


def number(path):
    found = LINE.search(open(path, encoding="utf8").read())
    return int(found[1]) if found else 0


def main():
    text = open(KEPT, encoding="utf8").read()
    assert hashlib.sha256(text.encode()).hexdigest().startswith("eabfd0a6")
    others = {path: number(path) for path in [ENTRY, ROOT + PROGRAM, *glob.glob(HOME + "*-stage/tree/" + PROGRAM)] if "/" + STAGE + "/" not in path}
    version = int(sys.argv[1]) if len(sys.argv) > 1 else max(others.values()) + 1
    assert version > max(others.values()), "a machine refuses a number that is not higher"
    file = HOME + STAGE + "/tree/" + PROGRAM
    os.makedirs(os.path.dirname(file), exist_ok=True)
    open(file, "w", encoding="utf8").write(LINE.sub(f"export const bootVersionV1={version};", text))
    wrapper = open(KEPT_WRAPPER, "rb").read()
    assert hashlib.sha256(wrapper).hexdigest().startswith("3cd1f7b3")
    open(HOME + STAGE + "/tree/" + WRAPPER, "wb").write(wrapper)
    bases = {path: hashlib.sha256(open(ROOT + path, "rb").read()).hexdigest() for path in (PROGRAM, WRAPPER)}
    title = f"DO NOT LAND unless the new start program fails: the program of 22 December with the number {version}; make it anew with make-way-back.py right before"
    json.dump({"version": 1, "id": STAGE, "lane": "agent", "title": title, "bases": bases, "deletes": []}, open(HOME + STAGE + "/stage.json", "w"), ensure_ascii=False, indent=1)
    print("number", version, "above", sorted(set(others.values())), "| bases", [base[:8] for base in bases.values()])


if __name__ == "__main__":
    main()
