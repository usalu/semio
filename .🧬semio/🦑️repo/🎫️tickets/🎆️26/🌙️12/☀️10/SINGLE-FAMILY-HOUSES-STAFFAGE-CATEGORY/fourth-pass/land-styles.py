#!/usr/bin/env python3
"""🎭️ Lands checked renditions, their scripts and reports from the style workspace: `land-styles.py <workspace> <style>…`; refuses a live rendition that changed after the workspace was made."""
import os
import shutil
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), *[".."] * 8))
HOUSES = "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses"
TICKETS = ".🧬semio/🦑️repo/🎫️tickets/🎆️26"
STYLES = f"{TICKETS}/🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"
REPORTS = f"{TICKETS}/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY/fourth-pass/styles"
LANDED = os.path.join(ROOT, REPORTS, "landed.txt")


def same(a, b):
    """🔏️ Whether two files hold the same bytes."""
    return os.path.isfile(a) and os.path.isfile(b) and open(a, "rb").read() == open(b, "rb").read()


def main(copy, styles):
    """🚚️ Copies what differs."""
    made = os.lstat(os.path.join(copy, "package.json")).st_birthtime
    ours = set(open(LANDED).read().split("\n")) if os.path.exists(LANDED) else set()
    paths = [f"{HOUSES}/{slug}/🎭️styles/{style}/🔣️.json" for style in styles for slug in sorted(os.listdir(os.path.join(ROOT, HOUSES)))]
    for style in styles:
        folder = f"{STYLES}/🧰️{style}"
        paths += [f"{folder}/{name}" for name in sorted(os.listdir(os.path.join(copy, folder))) if name.endswith((".py", ".ts", ".sh", ".json")) and os.path.isfile(os.path.join(copy, folder, name))]
        paths.append(f"{REPORTS}/{style}.md")
    count = 0
    for path in paths:
        source, live = os.path.join(copy, path), os.path.join(ROOT, path)
        if not os.path.isfile(source) or same(source, live):
            continue
        if path not in ours and os.path.exists(live) and os.stat(live).st_mtime > made:
            print("REFUSED, changed meanwhile:", path)
            continue
        os.makedirs(os.path.dirname(live), exist_ok=True)
        shutil.copyfile(source, live)
        ours.add(path)
        count += 1
    open(LANDED, "w").write("\n".join(sorted(p for p in ours if p)) + "\n")
    print(f"{count} files landed for {', '.join(styles)}")


main(sys.argv[1], sys.argv[2:])
