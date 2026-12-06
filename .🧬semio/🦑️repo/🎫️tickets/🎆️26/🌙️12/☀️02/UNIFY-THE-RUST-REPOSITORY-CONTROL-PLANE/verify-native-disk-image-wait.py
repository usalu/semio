"""🧪 Mount one private APFS image and exercise real native disk recovery."""
from pathlib import Path
import json
import os
import shutil
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
repo = Path(sys.argv[1]).resolve(strict=True)
source = Path(sys.argv[2]).resolve(strict=True)
test = Path(sys.argv[3]).resolve(strict=True)
work = Path(tempfile.mkdtemp(prefix="disk-image-", dir=ticket/"🗑️generated"))
image_dir = work/".cache/b/r"
mount = image_dir/"m"
mount.mkdir(parents=True)
backing = image_dir/"fixed.dmg"
mount_device = mount.stat().st_dev
attached = False

def disk(*args):
    result=subprocess.run([repo,"--lang=en","tools","exec","--light","hdiutil","--",*args],
                          capture_output=True,text=True,timeout=30)
    assert result.returncode==0,(args,result.stdout,result.stderr)
    return result

def available():
    stats = os.statvfs(mount)
    return stats.f_bavail * stats.f_frsize

try:
    disk("create","-size","96m","-fs","APFS","-type","SPARSE","-volname","semio-disk-wait",str(image_dir/"fixture"))
    sparse=image_dir/"fixture.sparseimage"
    disk("attach","-nobrowse","-mountpoint",str(mount),str(sparse))
    attached = mount.stat().st_dev != mount_device
    assert attached
    identity=sparse.stat()
    sparse.rename(backing)
    assert backing.stat().st_ino==identity.st_ino
    data=os.urandom(1024*1024)
    with (mount/"fill").open("xb") as writer:
        for _ in range(96):
            if available()<=8*1024*1024:break
            writer.write(data)
            writer.flush()
            os.fsync(writer.fileno())
    before = available()
    assert 0 < before < 16*1024*1024, before
    environment = dict(os.environ, SEMIO_DISK_TEST_MOUNTED=str(work), SEMIO_WORKSPACE_ROOT=str(source))
    subprocess.run([test,"--ignored","disk_admission_physical_image","--nocapture"],
                   env=environment,check=True,timeout=12)
    after = available()
    assert after > 16*1024*1024, after
    print(json.dumps({"freeBefore": before, "freeAfter": after, "mountDevice": mount.stat().st_dev}))
finally:
    if attached:
        if backing.exists():
            backing.rename(image_dir/"fixture.sparseimage")
        disk("detach",str(mount))
    assert mount.stat().st_dev == mount_device
    shutil.rmtree(work)
