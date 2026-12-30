"""#️⃣ One digest of everything a seal wrote, with the file count and bytes per folder and the files that repeat another one.

usage: python3 -I sealed-hash.py <seal folder> <file list to write>
"""
import collections
import hashlib
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
total = hashlib.sha256()
folders, seen, repeated = collections.defaultdict(lambda: [0, 0]), set(), 0
listed = []
for path in sorted(root.rglob("*")):
    if not path.is_file() or path.name == "lock":
        continue
    data = path.read_bytes()
    digest = hashlib.sha256(data).hexdigest()
    relative = path.relative_to(root)
    listed.append(f"{relative.as_posix()}\t{digest}\n")
    total.update(f"{relative.as_posix()}\0{digest}\n".encode())
    row = folders[relative.parent.as_posix() if len(relative.parts) > 1 else relative.name]
    row[0] += 1
    row[1] += len(data)
    repeated += len(data) if digest in seen else 0
    seen.add(digest)
pathlib.Path(sys.argv[2]).write_text("".join(listed), encoding="utf-8")
for name, (count, size) in sorted(folders.items(), key=lambda row: -row[1][1]):
    print(f"{size / 1048576:9.1f} MiB {count:7} {name}")
print(f"repeated files {repeated / 1048576:.1f} MiB\nsealed sha256 {total.hexdigest()}")
