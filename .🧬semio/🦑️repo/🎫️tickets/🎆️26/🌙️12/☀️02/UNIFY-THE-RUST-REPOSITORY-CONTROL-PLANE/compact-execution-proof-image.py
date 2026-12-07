"""💽 Compact the idle private execution fixture and restore its verified APFS mounts."""
import hashlib
import json
from pathlib import Path
import plistlib
import shutil
import subprocess
import sys

ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
routes=generated/"routes"
image=generated/"watch-graph-release/exec-proof.sparseimage"
volume=Path("/Volumes/semio-exec-proof")
receipt=routes/"execution-proof-mounts.json"
def run(*args):
    return subprocess.check_output(list(map(str,args)),stdin=subprocess.DEVNULL)
def mounted():
    disks=plistlib.loads(run("hdiutil","info","-plist"))["images"]
    return {e["mount-point"]:(r["image-path"],r.get("writeable"),r.get("shadow-path"))
        for r in disks for e in r["system-entities"] if "mount-point" in e}
def identity(path):
    info=plistlib.loads(run("diskutil","info","-plist",path))
    if info.get("FilesystemType")!="apfs" or info.get("MountPoint")!=str(path):
        raise ValueError(f"Unexpected filesystem at {path}")
    return info["VolumeUUID"]
def ensure_idle(path):
    result=subprocess.run(["lsof","-nP","-Fpc","+f","--",path],capture_output=True)
    if result.returncode!=1 or result.stdout or result.stderr:
        raise RuntimeError(f"Active or unobservable volume {path}")
def restore(rows):
    for row in reversed(rows):
        path=Path(row["mount"])
        if str(path) not in mounted():
            if path.exists() and any(path.iterdir()):
                raise RuntimeError(f"Occupied mount path {path}")
            run("hdiutil","attach","-nobrowse","-noautoopen","-mountpoint",path,row["image"])
        if mounted().get(str(path))!=(row["image"],True,None) or identity(path)!=row["uuid"]:
            raise RuntimeError(f"Restored volume identity mismatch at {path}")
    print(f"Verified {len(rows)} original mount identities",flush=True)
if "--restore" in sys.argv:
    restore(json.loads(receipt.read_bytes())["mounts"])
    sys.exit(0)
known=mounted()
rows=[]
for mount,(backing,writable,shadow) in known.items():
    path=Path(mount)
    if not path.is_relative_to(volume):continue
    expected=image if path==volume else path.parent/"fixed.dmg"
    if Path(backing)!=expected or not writable or shadow or expected.is_symlink():raise ValueError(backing)
    rows.append(dict(mount=mount,image=backing,uuid=identity(path)))
rows.sort(key=lambda row:len(Path(row["mount"]).parts),reverse=True)
assert len(rows)==7 and rows[-1]["image"]==str(image)
retire=sys.argv[1:]==["--retire"]
prior=json.loads(receipt.read_bytes()) if retire else None
if retire and {r["mount"]:r for r in rows}!={r["mount"]:r for r in prior["mounts"]}:raise ValueError("Execution fixture mount identities changed")
original=image.stat()
if not image.is_file() or original.st_nlink!=1:raise ValueError("Expected private fixture image")
before=shutil.disk_usage(image).free
samples={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in (volume/"q/Cargo.toml",volume/"q/package.json")}
if retire:
    if samples!=prior["samples"]:raise ValueError("Retired fixture source changed")
else:
    receipt.write_text(json.dumps(dict(mounts=rows,samples=samples,hostFree=before)))
try:
    for row in rows:
        mount=row["mount"]
        ensure_idle(mount)
        if identity(mount)!=row["uuid"]:raise ValueError(mount)
        run("hdiutil","detach",mount)
        print(f"Detached {mount}",flush=True)
    assert all(r["image"]!=str(image) for r in (dict(image=v[0]) for v in mounted().values()))
    if retire:
        final=image.stat()
        if (final.st_dev,final.st_ino,final.st_nlink)!=(original.st_dev,original.st_ino,1):raise ValueError("Private fixture image changed")
        held=subprocess.run(["lsof","-nP",image],capture_output=True)
        if held.returncode!=1 or held.stdout or held.stderr:raise ValueError("Private fixture remains in use")
        image.unlink()
        after=shutil.disk_usage(image.parent).free
        (routes/"execution-proof-retirement.json").write_text(json.dumps(dict(before=before,after=after,allocated=final.st_blocks*512,mounts=rows)))
        print(f"Retired private fixture. Free bytes before {before}, after {after}",flush=True)
        sys.exit(0)
    subprocess.run(["hdiutil","compact","-batteryallowed",image],stdin=subprocess.DEVNULL,check=True)
finally:
    if image.exists():restore(rows)
for path,digest in samples.items():assert hashlib.sha256(Path(path).read_bytes()).hexdigest()==digest
after=shutil.disk_usage(image).free
(routes/"execution-proof-compaction.json").write_text(json.dumps(dict(before=before,after=after,allocated=image.stat().st_blocks*512,mounts=len(rows))))
print(f"Host available before {before}, after {after}",flush=True)
