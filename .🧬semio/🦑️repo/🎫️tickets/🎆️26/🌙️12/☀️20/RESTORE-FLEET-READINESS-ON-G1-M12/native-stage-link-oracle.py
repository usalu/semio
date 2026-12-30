"""🧪 Observe old open-handle writes against hard-link and independent custody."""
import json
import os
from pathlib import Path
import tempfile

base=Path(__file__).parent/'🗑️generated'
root=Path(tempfile.mkdtemp(prefix='nl-',dir=base))
old=root/'old'; link=root/'held'; independent=root/'bytes'; fresh=root/'fresh'
fd=os.open(old,os.O_RDWR|os.O_CREAT|os.O_EXCL,0o600)
try:
    os.write(fd,b'old'); os.fsync(fd); original=os.fstat(fd)
    os.link(old,link,follow_symlinks=False)
    saved=os.open(independent,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
    try: os.write(saved,b'old'); os.fsync(saved)
    finally: os.close(saved)
    new=os.open(fresh,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
    try: os.write(new,b'new'); os.fsync(new)
    finally: os.close(new)
    os.replace(fresh,old)
    os.lseek(fd,0,os.SEEK_SET); os.write(fd,b'OLD'); os.fsync(fd)
    assert old.read_bytes()==b'new' and link.read_bytes()==b'OLD' and independent.read_bytes()==b'old'
    assert link.stat().st_ino==original.st_ino and old.stat().st_ino!=original.st_ino
finally: os.close(fd)
print(json.dumps({'oldHandleChangesRetainedInode':True,'independentBytesRemain':True,'newTargetIntact':True,'root':str(root)}))
