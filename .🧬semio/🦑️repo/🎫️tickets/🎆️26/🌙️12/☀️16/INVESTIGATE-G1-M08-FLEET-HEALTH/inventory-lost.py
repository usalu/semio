from hashlib import sha256
from pathlib import Path
import os

root = Path.cwd() / ".cache/f/lost"
report = Path(__file__).parent / "retained-inventory.md"
lines = ["# Retained File Inventory", "", "Read-only point-in-time inventory of retained regular files. Metadata-backed files are verified against their recorded digest separately. Legacy files without metadata have no recorded expected digest here; their computed hashes establish a baseline, not proof of their earlier contents. Concurrent replica activity may change this inventory.", "", "| Retained path | Bytes | SHA-256 | Read stability |", "| --- | ---: | --- | --- |"]
count = 0
errors = 0
for directory, dirs, names in os.walk(root, followlinks=False):
    for name in sorted(names):
        if name == ".lost.json":
            continue
        file = Path(directory) / name
        relative = file.relative_to(root).as_posix().replace("|", "&#124;")
        try:
            if file.is_symlink() or not file.is_file():
                lines.append(f"| {relative} | — | — | not a regular file |")
                errors += 1
                continue
            before = file.stat()
            digest = sha256()
            with file.open("rb") as source:
                for block in iter(lambda: source.read(1024 * 1024), b""):
                    digest.update(block)
            after = file.stat()
            stable = before.st_size == after.st_size and before.st_mtime_ns == after.st_mtime_ns
            lines.append(f"| {relative} | {after.st_size} | {digest.hexdigest()} | {'stable' if stable else 'changed while reading'} |")
            errors += not stable
            count += 1
        except OSError as error:
            lines.append(f"| {relative} | — | — | unreadable: {type(error).__name__} |")
            errors += 1
        if count % 100 == 0:
            print(f"Inventoried {count} files", flush=True)
lines[2] += f" Examined {count} regular files; {errors} were unstable, unreadable, or not regular."
report.write_text("\n".join(lines) + "\n")
print(f"Completed {count} files; {errors} require review.", flush=True)
