from pathlib import Path
import hashlib, mmap, os, struct, datetime
root = Path.cwd()
base = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/"
names = [base+"📥️caller/🎯️flow-task/📬️receipt/📁️record/🟦️.ts", base+"🔧️tools/🐙️semio/🏁️scheduler/🎫️generation/📬️receipts/🟦️.ts", base+"📥️caller/🎯️static-task/📬️receipt/🟦️.ts"]
ckp, wal = root / ".cache/f/state.ckp", root / ".cache/f/state.wal"
wal_before = wal.stat()
with ckp.open("rb") as f:
 before = os.fstat(f.fileno())
 with mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as data:
  assert data[:8] == b"SEMIOSNP" and struct.unpack_from("<I", data, 8)[0] == 1
  generation, paths, files, count, parts = struct.unpack_from("<5I", data, 12)
  payload = struct.unpack_from("<Q", data, 32)[0]
  assert len(data) == 96 + payload and hashlib.sha256(data[:72]).digest()[:8] == data[72:80]
  assert data[80:96] == bytes(16)
  view = memoryview(data)
  assert hashlib.sha256(view[96:]).digest() == data[40:72]
  directory, pos = {}, 96 + parts * 32
  for i in range(parts):
   off = 96 + i*32
   name = data[off:off+24].split(b"\0",1)[0].decode("ascii")
   length = struct.unpack_from("<Q", data, off+24)[0]
   directory[name] = (pos, length); pos += length
  assert pos == len(data)
  def section(name):
   offset, length = directory[name]; return view[offset:offset+length]
  origins = bytes(section("origins")).decode().split("\n")
  pages_start, pages_len = directory["book.pages"]
  starts, lens = section("book.starts"), section("book.lengths")
  queues = section("queue.ids")
  print("generation",generation,"paths",paths,"queue",count,"checkpoint-sha-verified",True)
  for name in names:
   raw = name.encode(); location = data.find(raw, pages_start, pages_start+pages_len)
   found = []
   if location >= 0:
    offset = location-pages_start
    for i, (start,) in enumerate(struct.iter_unpack("<d", starts)):
     if start == offset and struct.unpack_from("<H",lens,i*2)[0] == len(raw): found.append(i)
   print("path",name,"exists",(root/name).is_file(),"book-ids",found)
   for id in found:
    flags = section("files.flags")
    print("file-flags", flags[id] if id < len(flags) else None)
    del flags
    for qi,(q_id,) in enumerate(struct.iter_unpack("<i",queues)):
     if q_id != id: continue
     flag=section("queue.flags")[qi]
     ms=struct.unpack_from("<d",section("queue.ms"),qi*8)[0]
     counter=struct.unpack_from("<I",section("queue.counter"),qi*4)[0]
     oi=struct.unpack_from("<H",section("queue.origin"),qi*2)[0]
     size=struct.unpack_from("<d",section("queue.bytes"),qi*8)[0]
     digest=bytes(section("queue.sha")[qi*32:qi*32+32]).hex()
     print("queue-row",qi,"flags",flag,"origin",origins[oi] if oi<len(origins) else oi,"time",datetime.datetime.fromtimestamp(ms/1000,datetime.timezone.utc).isoformat(),"counter",counter,"bytes",int(size),"sha256",digest)
  del queues,lens,starts,view
 after=os.fstat(f.fileno())
print("fd-unchanged",(before.st_ino,before.st_size,before.st_mtime_ns)==(after.st_ino,after.st_size,after.st_mtime_ns))
try:
 current=ckp.stat();print("path-unchanged",(current.st_ino,current.st_size,current.st_mtime_ns)==(before.st_ino,before.st_size,before.st_mtime_ns))
 wal_after=wal.stat();print("wal-size",wal_after.st_size,"wal-unchanged",(wal_before.st_ino,wal_before.st_size,wal_before.st_mtime_ns)==(wal_after.st_ino,wal_after.st_size,wal_after.st_mtime_ns))
except FileNotFoundError: print("state-changed-during-observation")
