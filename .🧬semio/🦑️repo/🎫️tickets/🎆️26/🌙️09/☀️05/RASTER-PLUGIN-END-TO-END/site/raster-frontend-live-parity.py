"""🧭 Compare the renderer and wire source records of a managed cut with a workspace."""

from collections import Counter
import hashlib
import os
from pathlib import Path
import sys
import unicodedata

frozen, workspace = (Path(value).resolve(strict=True) for value in sys.argv[1:])
os_root = "🧰️framework/🛍️products/💻️os/🔨️modules/"
prefixes = {
    "raster": "✏️s/🔌️plugins/🖨️raster/",
    "variant": "✏️s/🧑‍💻dev/🎭️variants/🖨️raster/",
    "channel": "🧰️framework/🔨️modules/🧾️app-channel/",
    "wire": os_root + "📡️spr/🧵️channel/",
    "guest": os_root + "🔌️plugin/🧬️guest-contract/",
    "renderer": os_root + "📺️renderer/",
}
extension = {".ts", ".tsx", ".css", ".json", ".rs", ".wit"}
excluded = ("🧪", "🗑", "node_modules", ".")
counts = Counter()
differences = {key: [] for key in prefixes}
selected = {key: set() for key in prefixes}


def source(path):
    return path.suffix in extension and all(not part.startswith(excluded) for part in path.parts)


with (frozen / ".snapshot.rows").open(encoding="utf-8") as stream:
    for line in stream:
        fields = line.rstrip("\n").split("\t", 3)
        if len(fields) != 4 or fields[0] != "f":
            continue
        _, name, digest, _ = fields
        key = next((key for key, prefix in prefixes.items() if name.startswith(prefix)), None)
        if key is None or not source(Path(name)):
            continue
        selected[key].add(unicodedata.normalize("NFC", name))
        counts[key] += 1
        path = workspace / name
        try:
            with path.open("rb") as file:
                checksum = hashlib.file_digest(file, "sha256").hexdigest()
        except FileNotFoundError:
            checksum = "missing"
        if checksum != digest:
            differences[key].append(name)

for key, prefix in prefixes.items():
    for current, dirs, files in os.walk(workspace / prefix):
        dirs[:] = [name for name in dirs if not name.startswith(excluded)]
        for filename in files:
            path = Path(current) / filename
            relative = path.relative_to(workspace)
            name = unicodedata.normalize("NFC", relative.as_posix())
            if source(relative) and not path.is_symlink() and name not in selected[key]:
                differences[key].append("added " + name)
    print(f"{key} {counts[key]} sources {len(differences[key])} differences")
    for difference in sorted(differences[key]):
        print(f"  {difference}")
