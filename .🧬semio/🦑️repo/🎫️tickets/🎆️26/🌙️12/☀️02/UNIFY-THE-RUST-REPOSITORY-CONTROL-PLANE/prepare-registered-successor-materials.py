"""📚 Combine verified release inputs with the next authored material rosters."""
from hashlib import file_digest, sha256
import json
from pathlib import Path
import sys

ticket = Path(__file__).resolve().parent
root = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
routes = ticket / "🗑️generated/routes"
previous = json.loads((routes / sys.argv[1]).read_bytes())
selected = set(previous)
for name in sys.argv[2:]:
    selected.update(path for path in (ticket / name).read_text().splitlines() if path)
for path in selected:
    relative = Path(path)
    physical = root / relative
    if relative.is_absolute() or ".." in relative.parts or physical.resolve(strict=True) != physical:
        raise ValueError(f"Expected a direct physical release input: {path}")

def observation():
    values = {}
    for path in sorted(selected):
        with (root / path).open("rb") as stream:
            values[path] = file_digest(stream, "sha256").hexdigest()
    return values

current = observation()
if current != observation():
    raise ValueError("Selected source changed while constructing the release roster")
record = (json.dumps(current, indent=2, ensure_ascii=False) + "\n").encode()
output = routes / f"release-indexed-snapshot-{sha256(record).hexdigest()[:12]}.json"
output.write_bytes(record)
print(output)
print(f"{len(current)} paths, {len(current) - len(previous)} added, {sum(current[path] != sha for path, sha in previous.items())} updated")
