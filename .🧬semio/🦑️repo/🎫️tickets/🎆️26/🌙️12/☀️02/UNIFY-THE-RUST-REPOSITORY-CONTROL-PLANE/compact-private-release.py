"""💾️ Compact the closed private release volume and reattach its authenticated build stores."""
import hashlib,json,plistlib,shutil,stat,subprocess
from pathlib import Path
ticket=Path(__file__).resolve().parent
proof=ticket/"🗑️generated"
mount=Path("/Volumes/semio-exec-proof")
q=mount/"q"
mounts={mount:(proof/"watch-graph-release/exec-proof.sparseimage","D81B3B8D-0A7E-4624-B49A-52FC17B50A70")}
for kind,uid in (("l","A5FDB06D-A31E-4661-883A-05E79868D25A"),("t","E3702B01-1727-40A4-B977-EC1A06DE331A"),("r","BC013200-77F4-4C52-A871-EB2AB9F01BC3"),("o","BD7D77DA-93D3-465E-95F6-22EB8DBAF620")):
    home=q/".cache/b"/kind
    mounts[home/"m"]=(home/"fixed.dmg",uid)
def run(*args,timeout=60):
    return subprocess.check_output(args,timeout=timeout)
def observe():
    images=plistlib.loads(run("/usr/bin/hdiutil","info","-plist"))["images"]
    attached={e["mount-point"]:r["image-path"] for r in images for e in r["system-entities"] if "mount-point" in e and (e["mount-point"]==str(mount) or e["mount-point"].startswith(str(mount)+"/"))}
    assert attached=={str(k):str(v[0]) for k,v in mounts.items()},attached
    rows={}
    for path,(image,uid) in mounts.items():
        volume=plistlib.loads(run("/usr/sbin/diskutil","info","-plist",path))
        assert volume["VolumeUUID"]==uid and image.resolve()==image and stat.S_ISREG(image.stat().st_mode)
        rows[str(path)]=(uid,volume["GlobalPermissionsEnabled"],image.stat().st_ino)
    return rows
def hashes():
    return {str(p.relative_to(q)):hashlib.sha256(p.read_bytes()).hexdigest() for p in [
        q/".cache/s/990ffb8f6746/.snapshot.json",q/".cache/s/990ffb8f6746/.snapshot.rows",q/"Cargo.lock",
        q/".cache/qualification/c1cb3be21f14/linux/t/aarch64-unknown-linux-musl/release/repo",
        q/".cache/qualification/c1cb3be21f14/windows/t/x86_64-pc-windows-gnullvm/release/repo.exe"]}
before=observe();before_hash=hashes();image=mounts[mount][0]
before_size=image.stat().st_blocks*512
detached=[]
try:
    for path in reversed(mounts):
        opened=subprocess.run(["/usr/sbin/lsof","-nP","+f","--",path],capture_output=True,timeout=15)
        assert opened.returncode==1 and not opened.stdout and not opened.stderr,("Busy private volume",str(path))
        run("/usr/bin/hdiutil","detach",path)
        detached.append(path)
    print("All private stores detached",flush=True)
    print(run("/usr/bin/hdiutil","compact",image,timeout=300).decode(),flush=True)
finally:
    for path in reversed(detached):
        run("/usr/bin/hdiutil","attach","-nobrowse","-owners","on" if before[str(path)][1] else "off","-mountpoint",path,mounts[path][0],timeout=90)
after=observe()
assert before==after and before_hash==hashes()
print(json.dumps(dict(mounts=after,witnesses=before_hash,allocatedBytesRecovered=before_size-image.stat().st_blocks*512,free=shutil.disk_usage(image).free)),flush=True)
