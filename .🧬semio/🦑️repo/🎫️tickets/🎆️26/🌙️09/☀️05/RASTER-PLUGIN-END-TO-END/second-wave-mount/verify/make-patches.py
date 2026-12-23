"""📦️ Writes the three part patches and their concatenation. Usage: make-patches.py <mount-folder> <changed-list-1> <changed-list-2> <changed-list-3> (`diff -rq` output of each step)."""
import os, re, subprocess, sys

MOUNT = sys.argv[1]
ROOTS = ["/private/tmp/r5-newbase", "/private/tmp/r5-colour", "/private/tmp/r5-geometry", "/private/tmp/r5"]
NAMES = ["part-1-colour.patch", "part-2-geometry.patch", "part-3-content.patch"]
SKIP = {"node_modules", ".mount-tmp", "target", "🗑️generated", ".cache", "__pycache__", ".nx", "dist", "📤️dist", ".DS_Store"}
EXTRA = [[], [], ["✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/" + path for path in (
    "Cargo.lock",
    "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🛰️.proto",
    "🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🖼️media-bridge/📦️packages/🦀️rust/Cargo.toml",
    "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧪️tests/🥣️companion/📦️packages/🦀️rust/Cargo.toml")]]


def under(root, path):
    top = f"{root}/{path}"
    if not os.path.isdir(top):
        return [path]
    rows = []
    for folder, folders, names in os.walk(top):
        folders[:] = [name for name in folders if name not in SKIP]
        rows += [os.path.relpath(f"{folder}/{name}", root) for name in names if name not in SKIP]
    return rows


def changed(listing, old, new, extra):
    paths = set(extra)
    for line in open(listing, encoding="utf-8").read().splitlines():
        if pair := re.match(rf"Files {re.escape(os.path.basename(old))}/(.*) and {re.escape(os.path.basename(new))}/.* differ$", line):
            paths.add(pair[1])
            continue
        only = re.match(r"Only in ([^:]+): (.*)$", line)
        assert only, line
        side, folder = only[1].split("/", 1) if "/" in only[1] else (only[1], "")
        root = old if side == os.path.basename(old) else new
        paths.update(under(root, os.path.join(folder, only[2])))
    return sorted(paths)


combined, binary = b"", []
for index, name in enumerate(NAMES):
    old, new = ROOTS[index], ROOTS[index + 1]
    part, files, added, removed = b"", 0, 0, 0
    for path in changed(sys.argv[2 + index], old, new, EXTRA[index]):
        sides = [f"{old}/{path}", f"{new}/{path}"]
        present = [os.path.exists(side) for side in sides]
        assert any(present) and " " not in path and "\t" not in path, path
        labels = [f"{prefix}/{path}" if there else "/dev/null" for prefix, there in zip("ab", present)]
        result = subprocess.run(["diff", "-u", "--label", labels[0], "--label", labels[1]] + [side if there else "/dev/null" for side, there in zip(sides, present)], capture_output=True)
        assert result.returncode in (0, 1), (path, result.stderr)
        if not result.stdout:
            assert all(present) or os.path.getsize(sides[present.index(True)]) > 0, ("empty file added or removed", path)
            continue
        if result.stdout.startswith(b"Binary files"):
            binary.append((name, path))
            continue
        part += result.stdout
        files, added, removed = files + 1, added + (not present[0]), removed + (not present[1])
    with open(f"{MOUNT}/{name}", "wb") as file:
        file.write(part)
    combined += part
    print(f"{name}: {files} files ({added} added, {removed} deleted), {len(part)} bytes")
with open(f"{MOUNT}.patch", "wb") as file:
    file.write(combined)
print("combined bytes", len(combined), "binary", binary)
