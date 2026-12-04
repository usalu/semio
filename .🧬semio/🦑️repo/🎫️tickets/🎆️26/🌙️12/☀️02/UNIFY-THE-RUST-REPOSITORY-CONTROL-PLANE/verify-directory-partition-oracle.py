"""🧪 Independently derive directory partition evidence from the operating system."""
import hashlib,json,os,stat,sys
from pathlib import Path
directory=Path(sys.argv[1]); anchor=directory/"fixed.dir"; root=directory/"m"; placeholder=directory/"v"
a=os.lstat(anchor); m=os.lstat(root); v=os.lstat(placeholder); raw=anchor.read_bytes(); data=json.loads(raw); receipt=(directory/"image.json").read_bytes()
assert stat.S_ISREG(a.st_mode) and a.st_nlink==1 and stat.S_ISDIR(m.st_mode) and stat.S_ISDIR(v.st_mode)
assert m.st_dev==v.st_dev and m.st_ino!=v.st_ino
assert data["underlying"]==dict(dev=str(v.st_dev),ino=str(v.st_ino),mode=v.st_mode)
compact=lambda value:json.dumps(value,separators=(",",":"),ensure_ascii=False)
mapping=compact(dict(kind="directory-partition",anchor=[a.st_dev,a.st_ino,a.st_size],volume=dict(dev=str(m.st_dev),ino=str(m.st_ino),mode=m.st_mode)))
platform={"darwin":"darwin","linux":"linux","win32":"win32"}[sys.platform]
print(compact(dict(mapping=mapping,identity=compact([platform,a.st_dev,a.st_ino,a.st_size,mapping]),receipt=json.loads(receipt),receiptSha256=hashlib.sha256(receipt).hexdigest(),anchor=dict(dev=a.st_dev,ino=a.st_ino,size=a.st_size,nlink=a.st_nlink),root=dict(dev=m.st_dev,ino=m.st_ino,mode=m.st_mode),placeholder=dict(dev=v.st_dev,ino=v.st_ino,mode=v.st_mode))))
