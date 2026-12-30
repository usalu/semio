#!/usr/bin/env python3
"""🚚️ Lands the recovered staffage framework and the fourth pass of the houses from the private working copy in the repository: `release.py <working copy> <backup folder> [--go]`.

Without `--go` it only lists. A file is taken when it differs from the live one; it is refused when the live file changed after the working copy was made, and every replaced file is kept in the backup folder first.
"""
import hashlib
import os
import shutil
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), *[".."] * 8))
"""🌳️ The repository."""

STAFFAGE = "🎓️teaching/🏛️architecture/🧍️staffage"
TICKETS = ".🧬semio/🦑️repo/🎫️tickets/🎆️26"
TOOLS = f"{TICKETS}/🌙️11/☀️14/PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE"

AREAS = [
    *[f"{STAFFAGE}/{part}" for part in ("🔨️modules", "🧬️schema", "🧪️tests", "🧫️fixtures", "🔮️oracles", "🗂️catalog/🏠️houses", "🗂️catalog/🔣️.json", "📦️packages/🟦️typescript/🟦️.ts", "🎯️targets/⚛️react/🔨️modules/🧊️spatial/🏭️prepare/🟦️.ts")],
    "🧰️framework/🔨️modules/🧊️3d/🗿️model/📏️edges/🟦️.ts",
    f"{TOOLS}/r3-lib.ts", f"{TOOLS}/r3-sheet.ts", f"{TOOLS}/r3-validate.ts",
]
"""🗺️ What the release may touch; nothing else is read or written."""

SKIP = ("node_modules", "__pycache__", "🗑️generated", ".cache", ".DS_Store")


def files(base):
    """📄️ Every regular file of the areas below a base, as paths relative to it."""
    for area in AREAS:
        top = os.path.join(base, area)
        if os.path.isfile(top):
            yield area
        for folder, names, found in os.walk(top):
            names[:] = [n for n in names if n not in SKIP and not os.path.islink(os.path.join(folder, n))]
            yield from (os.path.relpath(os.path.join(folder, f), base) for f in found if f not in SKIP and not os.path.islink(os.path.join(folder, f)))


def digest(path):
    """🔏️ The content hash of a file, or nothing where there is none."""
    return hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.isfile(path) else None


def main(copy, backup, go):
    """🚚️ Lists or lands the differing files."""
    made = os.stat(os.path.join(copy, "tsconfig.json"), follow_symlinks=False).st_birthtime
    plan, refused = [], []
    for path in sorted(set(files(copy))):
        live = os.path.join(ROOT, path)
        if digest(os.path.join(copy, path)) == digest(live):
            continue
        (refused if os.path.exists(live) and os.stat(live).st_mtime > made else plan).append(path)
    for path in plan:
        print("replace" if os.path.exists(os.path.join(ROOT, path)) else "add", path)
    for path in refused:
        print("REFUSED, changed meanwhile:", path)
    print(f"{len(plan)} files, {len(refused)} refused" + ("" if go else ", nothing written"))
    if not go or refused:
        return 1 if refused else 0
    for path in plan:
        live = os.path.join(ROOT, path)
        if os.path.exists(live):
            kept = os.path.join(backup, path)
            os.makedirs(os.path.dirname(kept), exist_ok=True)
            shutil.copy2(live, kept)
        os.makedirs(os.path.dirname(live), exist_ok=True)
        shutil.copyfile(os.path.join(copy, path), live)
    print("written")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1], sys.argv[2], "--go" in sys.argv))
