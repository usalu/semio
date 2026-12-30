"""📦️ Capture the exact installed Pages receipt as a rollback candidate."""
from hashlib import file_digest, sha256
from pathlib import Path, PurePosixPath
import json
import shutil

ticket = Path(__file__).resolve().parent
workspace = next(parent for parent in ticket.parents if (parent / "🧰️framework").is_dir())
site = workspace.parent / "3d-to-2d.semio-tech.com"
receipt = (site / ".semio-site.json").read_bytes()
expected = "a463829170d3f5abfbf79b988a19f95ba59782db5b606796949e0a9d6114a673"
if sha256(receipt).hexdigest() != expected: raise ValueError("Installed receipt changed")
backup = ticket / "🗑️generated/b"
backup.mkdir()
for row in json.loads(receipt)["files"]:
    relative = PurePosixPath(row["path"])
    if relative.is_absolute() or ".." in relative.parts: raise ValueError("Invalid receipt path")
    source = site.joinpath(*relative.parts)
    if source.resolve(strict=True) != source or not source.is_file(): raise ValueError("Nonphysical receipt member")
    target = backup.joinpath(*relative.parts)
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, target)
    with target.open("rb") as stream: digest = file_digest(stream, "sha256").hexdigest()
    if target.stat().st_size != row["bytes"] or digest != row["sha256"]: raise ValueError(f"Backup mismatch: {relative}")
(backup / ".semio-site.json").write_bytes(receipt)
if sha256((site / ".semio-site.json").read_bytes()).hexdigest() != expected: raise ValueError("Installed receipt changed during backup")
print(f"Backed up {len(json.loads(receipt)['files'])} receipt-pinned files", flush=True)
