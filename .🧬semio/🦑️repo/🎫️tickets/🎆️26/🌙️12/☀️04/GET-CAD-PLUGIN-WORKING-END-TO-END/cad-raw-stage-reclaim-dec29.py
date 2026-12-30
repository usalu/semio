"""🧹 Remove two verified historical CAD raw stages when the disk is below its soft floor."""

import hashlib
import json
import shutil
import subprocess
import sys
import zlib
from pathlib import Path
from urllib.parse import unquote


ROOT = Path.home() / ".sbc"
CORE = "semio_hub_cad_component.core.wasm"
RAW_CORE = Path("🔌️plugin-modules") / "📐️cad" / CORE
DESTINATION = Path.home() / "Documents" / "cad.semio-tech.com"
CASES = (
    ("nnum-dec26", 430845715, 1798305081684364134, "wqual-dec26", 430849372, 1798306251081226447,
     "6114674d896f", "eaa067e4bc69ead9acb13ec05660f875af5cd4598973805f324c8e4bc1f2cc02"),
    ("rc11-raw", 439548074, 1798350339698977480, "rc13-qual", 441044051, 1798358273835503437,
     "9069a1f237f0", "f55fec47c591c9fbd797a1618a8b1992c9334073c1d70254196127739f199388"),
)


def identity(path, inode, unchanged):
    stat = path.lstat()
    if path.is_symlink() or not path.is_dir() or path.resolve().parent != ROOT.resolve():
        raise RuntimeError(f"Unexpected stage location {path}")
    if (stat.st_dev, stat.st_ino, stat.st_mtime_ns, stat.st_ctime_ns) != (16777229, inode, unchanged, unchanged):
        raise RuntimeError(f"Stage identity changed {path}")


def read_receipt(path):
    return json.loads((path / ".static-site.json").read_bytes())


def packed_core(path, release, expected):
    manifest = json.loads((path / "semio-site.json").read_bytes())
    entries = [item for item in manifest["files"] if item["path"].endswith("/" + CORE)]
    if manifest["release"] != release or read_receipt(path)["release"] != release or len(entries) != 1:
        raise RuntimeError(f"Wrong packed identity {path}")
    entry = entries[0]
    stream = zlib.decompressobj(31)
    digest = hashlib.sha256()
    total = 0
    for part in entry["parts"]:
        part_path = path / unquote(part["path"]).lstrip("/")
        if not part_path.resolve().is_relative_to(path.resolve()) or part_path.stat().st_size != part["bytes"]:
            raise RuntimeError(f"Invalid packed part {part_path}")
        with part_path.open("rb") as file:
            while block := file.read(65536):
                decoded = stream.decompress(block)
                total += len(decoded)
                digest.update(decoded)
    remaining = stream.flush()
    total += len(remaining)
    digest.update(remaining)
    if not stream.eof or total != entry["bytes"] or entry["sha256"] != expected or digest.hexdigest() != expected:
        raise RuntimeError(f"Packed core mismatch {path}")


if sys.platform != "darwin" or len(sys.argv) != 2:
    raise SystemExit("Supply a result path on the audited macOS host")

before = shutil.disk_usage(ROOT).free
if before >= 25 * 1024**3:
    raise SystemExit("The disk has recovered above its soft watermark")

pages_before = (DESTINATION / ".static-site.json").read_bytes()
for raw, raw_inode, raw_time, packed, packed_inode, packed_time, release, expected in CASES:
    source, retained = ROOT / raw, ROOT / packed
    identity(source, raw_inode, raw_time)
    identity(retained, packed_inode, packed_time)
    if (source / ".git").exists():
        raise RuntimeError(f"Raw stage has a repository marker {source}")
    with (source / RAW_CORE).open("rb") as file:
        if hashlib.file_digest(file, "sha256").hexdigest() != expected:
            raise RuntimeError(f"Raw core mismatch {source}")
    packed_core(retained, release, expected)

removed = []
for raw, raw_inode, raw_time, packed, packed_inode, packed_time, release, expected in CASES:
    source, retained = ROOT / raw, ROOT / packed
    holders = subprocess.run(["/usr/sbin/lsof", "-w", "+D", str(source)], capture_output=True, check=False)
    if holders.returncode != 1 or holders.stdout or holders.stderr:
        raise RuntimeError(f"Raw stage is held or its open-file census failed {source}")
    identity(source, raw_inode, raw_time)
    identity(retained, packed_inode, packed_time)
    shutil.rmtree(source)
    removed.append(raw)

for _, _, _, packed, packed_inode, packed_time, release, _ in CASES:
    identity(ROOT / packed, packed_inode, packed_time)
    if read_receipt(ROOT / packed)["release"] != release:
        raise RuntimeError(f"Retained packed receipt changed {packed}")
if (DESTINATION / ".static-site.json").read_bytes() != pages_before:
    raise RuntimeError("The Pages receipt changed during reclamation")

after = shutil.disk_usage(ROOT).free
result = {"removed": removed, "before": before, "after": after, "difference": after - before}
Path(sys.argv[1]).write_text(json.dumps(result) + "\n")
print(json.dumps(result))
