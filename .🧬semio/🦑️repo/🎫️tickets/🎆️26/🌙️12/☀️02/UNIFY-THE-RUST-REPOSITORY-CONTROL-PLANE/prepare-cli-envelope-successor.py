"""📋 Bind the CLI envelope repair and current policy witnesses to a release roster."""
from hashlib import file_digest, sha256
import json
from pathlib import Path

ticket = Path(__file__).resolve().parent
root = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
routes = ticket / "🗑️generated/routes"
repo = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules")
inventory = repo / "📚️library/🏗️build/🚧️limits/📁️inventory"
repair = [
    Path("Cargo.toml"),
    Path("Cargo.lock"),
    repo / "⌨️cli/📦️packages/🦀️rust/Cargo.toml",
    repo / "⌨️cli/🧭️repo-cli/🦀️.rs",
    inventory / "🦀️.rs",
    inventory / "📦️packages/🦀️rust/Cargo.toml",
]
policy = [
    repo / "📚️library/⚡️caching/🔣️policy.json",
    Path("🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🧬️schema/🔣️.json"),
    repo / "📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧹️retirement/🧬️schema/🔣️.json",
    repo / "🏠️workspace/📦️packages/🐹️go/🗂️runtime-registry/🐹️.go",
]
prior = json.loads((routes / "release-indexed-snapshot-cc38805957ca.json").read_bytes())
paths = set(map(Path, prior))
paths.update(repair)
paths.update(policy)
paths.update(inventory / "🧪️tests" / name for name in ("🦀️.rs", "🔣️.json", "input-transport.json", "🐍️.py"))
for roster in ("capacity-observed-tree-materials.txt", "source-opacity-and-inventory-materials.txt"):
    paths.update(Path(line) for line in (ticket / roster).read_text().splitlines() if line)

def observation():
    values = {}
    for path in sorted(paths, key=str):
        with (root / path).open("rb") as stream:
            values[str(path)] = file_digest(stream, "sha256").hexdigest()
    return values

material = observation()
if material != observation():
    raise ValueError("Selected source changed while constructing the release roster")
checked_capacity = json.loads((routes / "capacity-observed-tree-live-materials.json").read_bytes())
if not all(material[path] == sha for path, sha in checked_capacity.items()):
    raise ValueError("Live capacity source differs from the joined implementation witness")
(ticket / "cli-limits-inventory-release-materials.txt").write_text("".join(f"{path}\n" for path in repair))
record = (json.dumps(material, indent=2, ensure_ascii=False) + "\n").encode()
roster = routes / f"release-indexed-snapshot-{sha256(record).hexdigest()[:12]}.json"
roster.write_bytes(record)
print(roster)
print(f"{len(material)} paths, {len(material) - len(prior)} added, {sum(material[path] != sha for path, sha in prior.items())} updated")
