"""🔎️ Compare restored Lowpoly manifests and explicit target bytes to a held cut."""

from hashlib import sha256
from pathlib import Path
import sys
import tomllib

live = Path.cwd().resolve()
cut = Path(sys.argv[1]).resolve()
base = Path("✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any")
owners = ["✏️editor/🎮️commands/🧬️dispatch", "✏️editor/🎮️commands/📤️media", "✏️editor/🎮️commands/🖌️paint", "🧬️schema/🧬️mutations/👥️groups", "🧬️schema/🧬️mutations/🖌️paint-content"]


def digest(path):
    """🔏️ Name missing files or compute their exact bytes' digest."""
    return sha256(path.read_bytes()).hexdigest() if path.is_file() else None


for owner in owners:
    relative = base / owner / "📦️packages/🦀️rust/Cargo.toml"
    source, held = live / relative, cut / relative
    print(f"MANIFEST {owner}: live={digest(source)} cut={digest(held)}")
    if not source.is_file():
        continue
    data = tomllib.loads(source.read_text())
    targets = []
    for kind in ("lib", "bin", "example", "test", "bench"):
        value = data.get(kind, [])
        entries = value if isinstance(value, list) else [value]
        targets.extend((kind, entry["path"]) for entry in entries if isinstance(entry, dict) and "path" in entry)
    build = data.get("package", {}).get("build")
    if isinstance(build, str):
        targets.append(("build", build))
    for kind, path in targets:
        target = (source.parent / path).resolve().relative_to(live)
        print(f"  {kind} {target}: live={digest(live / target)} cut={digest(cut / target)}")
print(f"HUB_LOCK live={digest(live / '🌎️hub/Cargo.lock')} cut={digest(cut / '🌎️hub/Cargo.lock')}")
