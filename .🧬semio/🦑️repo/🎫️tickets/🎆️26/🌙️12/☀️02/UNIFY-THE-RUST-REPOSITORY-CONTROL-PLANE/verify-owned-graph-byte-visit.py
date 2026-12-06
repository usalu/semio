"""🧪 Run independent operating-system checks for bounded descriptor admission."""
import json
import os
from pathlib import Path
import stat
import sys
import tempfile

fixture=Path(sys.argv[1])
root=Path(sys.argv[2])
contract=json.loads(fixture.read_bytes())
contents=contract["contents"].encode("utf-8")


def identity(facts):
 return facts.st_dev,facts.st_ino,facts.st_nlink,facts.st_size,facts.st_mtime_ns,facts.st_ctime_ns,facts.st_mode


def observe(parent,key,maximum,change):
 if change=="cancel":return "Cancelled",False
 try:file=os.open(key,os.O_RDONLY|os.O_NOFOLLOW,dir_fd=parent)
 except FileNotFoundError:return "missing",False
 with os.fdopen(file,"rb",buffering=0) as stream:
  old=os.fstat(file)
  if not stat.S_ISREG(old.st_mode) or old.st_nlink!=1 or old.st_dev!=os.fstat(parent).st_dev+(change=="wrongDevice"):return "Boundary",False
  if old.st_size>maximum:return "TooLarge",False
  data=stream.read(maximum+1)
  if change=="cancelAfter":return "Cancelled",bool(data)
  if change=="replace":
   os.rename(key,"old",src_dir_fd=parent,dst_dir_fd=parent)
   fresh=os.open(key,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600,dir_fd=parent)
   with os.fdopen(fresh,"wb",buffering=0) as writer:writer.write(contents)
  if change=="append":
   change=os.open(key,os.O_WRONLY|os.O_APPEND|os.O_NOFOLLOW,dir_fd=parent)
   with os.fdopen(change,"ab",buffering=0) as writer:writer.write(b"!")
  if identity(old)!=identity(os.fstat(file)) or identity(old)!=identity(os.stat(key,dir_fd=parent,follow_symlinks=False)):
   return "Conflict",bool(data)
  assert data==contents
  return "present",bool(data)


for row in contract["owned"]:
 with tempfile.TemporaryDirectory(dir=root,prefix="owned-byte-oracle-") as directory:
  path=Path(directory)
  if row["change"]!="missing":(path/"source").write_bytes(contents)
  if row["change"]=="alias":os.link(path/"source",path/"alias")
  parent=os.open(path,os.O_DIRECTORY|os.O_NOFOLLOW)
  try:
   outcome,offered=observe(parent,"source",row["maximum"],row["change"])
   assert (outcome,offered)==(row["expected"],row["offered"]),row["name"]
  finally:os.close(parent)
print(len(contract["owned"]),"independent physical descriptor cases passed")
