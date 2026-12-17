"""Materialize the verified Draw overlay for the repository's native stage runner."""

from pathlib import Path
import json
import subprocess
import sys


root = Path.cwd().resolve()
ticket = Path(__file__).resolve().parent
output = Path(sys.argv[1]).resolve()
stage = Path(sys.argv[2]).resolve()
if not stage.is_relative_to(root / ".cache") or stage.exists():
    raise SystemExit("Use a new short repository cache stage")

core = output / "draw-native-core.DRAFT.patch"
draft = output / "draw-native-raster-with-surface.DRAFT.patch"
base_patches = (
    "native-indexed-blob-reader.DRAFT.patch",
    "native-snapshot-kernel.DRAFT.patch",
    "native-snapshot-media-registration.DRAFT.patch",
    "native-revoked-snapshot-close.DRAFT.patch",
)
archive_patches = (
    "native-archive-export.DRAFT.patch",
    "native-archive-import.DRAFT.patch",
    "native-kernel-archive-pair.DRAFT.patch",
    "native-folder-plan.DRAFT.patch",
    "native-frame-fault-extraction.DRAFT.patch",
    "surface-raster-lease-stage-fix.DRAFT.patch",
)


def compose():
    subprocess.run(["repo", "tools", "exec", "--light", "python", "--",
        str(ticket / "compose-draw-source-patch.py"), str(core),
        *(str(ticket / patch) for patch in base_patches)], check=True)
    subprocess.run(["repo", "tools", "exec", "--light", "python", "--",
        str(ticket / "compose-native-archive-patches.py"), str(draft), str(core),
        *(str(ticket / patch) for patch in archive_patches)], check=True)


compose()
overlay = Path(str(draft) + ".overlay.json")
entries = {Path(path).relative_to(root): text for path, text in json.loads(overlay.read_text()).items()}
tree = stage / "tree"
maximum = max(len(str(tree / entry).encode("utf-16-le")) // 2 for entry in entries)
if maximum > 256 or any(Path("AGENTS.md").name == path.name for path in entries):
    raise SystemExit("Stage path exceeds the repository path boundary")
original = {path: (root / path).read_bytes() if (root / path).is_file() else None for path in entries}
subprocess.run(["repo", "land", "checkout", str(stage),
    *(str(path) for path, text in original.items() if text is not None)], check=True)
compose()
if entries != {Path(path).relative_to(root): text for path, text in json.loads(overlay.read_text()).items()}:
    raise SystemExit("A staged source changed while the stage was acquired")
for path, text in entries.items():
    baseline = original[path]
    expected = (root / path).read_bytes() if (root / path).is_file() else None
    if expected != baseline or (baseline is not None and (tree / path).read_bytes() != baseline):
        raise SystemExit(f"Source changed while staging {path}")
    if text is None:
        subprocess.run(["repo", "land", "delete", str(stage), str(path)], check=True)
        continue
    (tree / path).parent.mkdir(parents=True, exist_ok=True)
    (tree / path).write_bytes(text.encode("utf-8"))
print(f"{len(entries)} checked source paths staged with a {maximum}-unit path maximum")
