"""🧾️ Lists the files of a source tree that differ from a sealed snapshot (changed, added, removed), for `snapshot-take.ts --from TREE --list`.
usage: python3 -I make-ccx-list.py SNAPSHOT_ROOT TREE OUT_LIST. Selection, exclusions and generated-output rules are those of the checkout snapshot protocol."""
import hashlib, json, os, stat, sys

base, tree, out = (os.path.abspath(path) for path in sys.argv[1:4])
receipt = json.load(open(base + "/.snapshot.json", encoding="utf-8"))
protocol = json.load(open(tree + "/🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/🔣️.json", encoding="utf-8"))["definitions"]["Protocol"]["const"]

def excluded(parts):
    if parts[-1] in protocol["excludeEverywhere"] or parts[-1] in protocol["linkEverywhere"] or parts[-1] == ".DS_Store" or parts[-1].endswith((".orig", ".rej")):
        return True
    if len(parts) == 1 and parts[0] in protocol["excludeRootEntries"]:
        return True
    return any(len(parts) >= len(pattern) and all(p in ("*", q) for p, q in zip(pattern, parts[-len(pattern):])) for pattern in protocol["generatedOutputDirectories"])

held = {}
for row in open(base + "/.snapshot.rows", encoding="utf-8"):
    kind, path, digest = row.split("\t")[:3]
    if kind == "f" and not any(excluded(path.split("/")[: n + 1]) for n in range(len(path.split("/")))):
        held[path] = digest

def walk(parts):
    path = os.path.join(tree, *parts)
    try:
        mode = os.lstat(path).st_mode
    except FileNotFoundError:
        return
    if excluded(parts) or stat.S_ISLNK(mode):
        return
    if stat.S_ISDIR(mode):
        for name in os.listdir(path):
            yield from walk(parts + [name])
    elif stat.S_ISREG(mode):
        yield "/".join(parts)

found = {path for entry in receipt["selection"]["entries"] for path in walk([entry])}
changed = [path for path in found if path not in held or hashlib.sha256(open(os.path.join(tree, path), "rb").read()).hexdigest() != held[path]]
removed = [path for path in held if path not in found]
added = sum(path not in held for path in changed)
os.makedirs(os.path.dirname(out), exist_ok=True)
open(out, "w", encoding="utf-8").write("".join(path + "\n" for path in sorted(changed + removed)))
print(f"[list] {len(changed) - added} changed, {added} added, {len(removed)} removed; {len(found)} files in the tree, {len(held)} in the snapshot -> {out}")
for path in sorted(removed)[:12]:
    print("[list] removed", path)
