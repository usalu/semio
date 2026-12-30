"""🧺 Remove two historical browser diagnostics whose packed cores are retained elsewhere."""

import hashlib
import json
import shutil
import subprocess
import sys
from pathlib import Path


ROOT = Path.home() / ".sbc"
PAGES = Path.home() / "Documents" / "cad.semio-tech.com" / ".static-site.json"
CASES = (
    ("rc12-qual", "574c15f61399", 440984649, 1798351002850709395,
     "8822edc6c3becfe50db0748a4a68d46ab958be8173554e56d011a1df3a7f4982", "rc11-qual"),
    ("d28-catalog-ui-qual", "2990e2c7b441", 459042389, 1798425086804524361,
     "e9f1ba2bc74dfd355f6379ad89e82e041d461e0f25266f12b27356d4e37d5b81", "d28-local-ui-qual"),
)


def core_identity(path):
    manifest = json.loads((path / "semio-site.json").read_bytes())
    return next(row["sha256"] for row in manifest["files"] if row["path"].endswith("/semio_hub_cad_component.core.wasm"))


def check_stage(case):
    name, release, inode, unchanged, digest, kept = case
    stage = ROOT / name
    stat = stage.lstat()
    if stage.is_symlink() or stage.resolve().parent != ROOT.resolve() or not stage.is_dir():
        raise RuntimeError(f"Unexpected diagnostic directory {stage}")
    if (stat.st_dev, stat.st_ino, stat.st_mtime_ns, stat.st_ctime_ns) != (16777229, inode, unchanged, unchanged):
        raise RuntimeError(f"Diagnostic identity changed {stage}")
    marker = stage / ".git"
    if not marker.is_dir() or marker.is_symlink() or any(marker.iterdir()):
        raise RuntimeError(f"Diagnostic contains repository metadata {stage}")
    receipt = (stage / ".static-site.json").read_bytes()
    if hashlib.sha256(receipt).hexdigest() != digest or json.loads(receipt)["release"] != release:
        raise RuntimeError(f"Diagnostic receipt changed {stage}")
    if core_identity(stage) != core_identity(ROOT / kept):
        raise RuntimeError(f"Retained diagnostic core differs {kept}")
    return stage


if sys.platform != "darwin" or len(sys.argv) != 2:
    raise SystemExit("Supply a result path on the audited macOS host")

before = shutil.disk_usage(ROOT).free
if before >= 16 * 1024**3:
    raise SystemExit("Free space has recovered above the reclamation threshold")
pages = PAGES.read_bytes()
kept_receipts = {case[-1]: (ROOT / case[-1] / ".static-site.json").read_bytes() for case in CASES}

for case in CASES:
    check_stage(case)

for case in CASES:
    stage = check_stage(case)
    holders = subprocess.run(["/usr/sbin/lsof", "-w", "+D", str(stage)], capture_output=True, check=False)
    if holders.returncode != 1 or holders.stdout or holders.stderr:
        raise RuntimeError(f"Diagnostic is held or its open-file census failed {stage}")
    shutil.rmtree(stage)

if PAGES.read_bytes() != pages or any((ROOT / name / ".static-site.json").read_bytes() != receipt for name, receipt in kept_receipts.items()):
    raise RuntimeError("A retained receipt changed during reclamation")

after = shutil.disk_usage(ROOT).free
result = {"removed": [case[0] for case in CASES], "before": before, "after": after, "difference": after - before}
Path(sys.argv[1]).write_text(json.dumps(result) + "\n")
print(json.dumps(result))
