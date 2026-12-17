import argparse, gzip, hashlib, json, os, shutil, stat, struct, sys, uuid, zlib
from pathlib import Path

SIZE = 20400087040
DIGEST = "3240c6fff5744d93206c35b0430287fa6362955185b82987e3e8c047aa1c5bbf"
VOLUME = "363DD4E5-D78F-43AE-B515-D313F8D2C4F9"
FLOOR = 8 * 1024**3
PAGE = 4096
CHUNK = 4 * 1024**2
GPT_LIMIT = 4 * 1024**2

def punch(fd, offset, length):
 if not length: return
 if sys.platform != "darwin": raise OSError("durable sparse punching unavailable")
 import fcntl
 fcntl.fcntl(fd,99,struct.pack("=IIqq",0,0,offset,length))

def sparse_probe(parent, floor):
 if shutil.disk_usage(parent).free < floor + 10 * 1024**2: raise OSError("host free floor blocks sparse probe")
 path=parent/(".sparse-probe-"+uuid.uuid4().hex);fd=None
 try:
  fd=os.open(path,os.O_RDWR|os.O_CREAT|os.O_EXCL|getattr(os,"O_NOFOLLOW",0),0o600)
  if sys.platform=="darwin":
   os.write(fd,b"x"+bytes(8*1024**2-2)+b"y");os.fsync(fd);punch(fd,PAGE,8*1024**2-2*PAGE)
  else:
   os.write(fd,b"x");os.lseek(fd,8*1024**2-1,os.SEEK_SET);os.write(fd,b"y")
  os.fsync(fd);os.close(fd);fd=None
  fd=os.open(path,os.O_RDONLY|getattr(os,"O_NOFOLLOW",0));row=os.fstat(fd)
  if not hasattr(row,"st_blocks") or row.st_blocks*512>=row.st_size//2: raise OSError("durable sparse extents unavailable")
 finally:
  if fd is not None: os.close(fd)
  try:os.unlink(path)
  except FileNotFoundError:pass

def open_regular(path):
 fd = os.open(path, os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0))
 row = os.fstat(fd)
 if not stat.S_ISREG(row.st_mode) or row.st_nlink != 1:
  os.close(fd)
  raise ValueError("single-link regular input required")
 return fd, row

def gpt(fd, size):
 if size % 512 or size < 4096:
  raise ValueError("aligned GPT image required")
 def read(offset, length):
  os.lseek(fd, offset, os.SEEK_SET)
  data = bytearray()
  while len(data) < length:
   part = os.read(fd, length - len(data))
   if not part: raise ValueError("short GPT read")
   data.extend(part)
  return bytes(data)
 def header(lba, other):
  raw = read(lba * 512, 512)
  if raw[:8] != b"EFI PART": raise ValueError("GPT signature required")
  hsize, crc = struct.unpack_from("<II", raw, 12)
  if not 92 <= hsize <= 512: raise ValueError("bounded GPT header required")
  check = bytearray(raw[:hsize]); check[16:20] = b"\0" * 4
  if zlib.crc32(check) != crc: raise ValueError("GPT header CRC mismatch")
  current, backup, first, last = struct.unpack_from("<QQQQ", raw, 24)
  table, count, width, entries_crc = struct.unpack_from("<QIII", raw, 72)
  length = count * width
  if current != lba or backup != other or first > last or last >= size // 512 or width < 128 or width % 8 or not 0 < length <= GPT_LIMIT or table * 512 + length > size:
   raise ValueError("bounded GPT geometry required")
  if zlib.crc32(read(table * 512, length)) != entries_crc: raise ValueError("GPT entries CRC mismatch")
  return raw[56:72], first, last, count, width, entries_crc
 last = size // 512 - 1
 if header(1, last) != header(last, 1): raise ValueError("GPT copies disagree")

def stage(archive, receipt, output, proof, size, digest, floor, volume=None):
 parent = output.parent
 if parent != proof.parent or parent.resolve() != parent or not parent.is_dir() or parent.is_symlink(): raise ValueError("canonical private output directory required")
 sparse_probe(parent,floor)
 archive_fd, before = open_regular(archive)
 receipt_fd, receipt_stat = open_regular(receipt)
 output_stage = parent / (".raw-stage-" + uuid.uuid4().hex)
 proof_stage = parent / (".proof-stage-" + uuid.uuid4().hex)
 raw_fd = None; published = False; proof_published = False
 try:
  with os.fdopen(receipt_fd, "rb") as source:
   receipt_bytes = source.read(4097)
  if len(receipt_bytes) > 4096: raise ValueError("bounded receipt required")
  claim = json.loads(receipt_bytes)
  if claim.get("size") != size or claim.get("sha256") != digest or claim.get("archiveBytes") != before.st_size or volume is not None and claim.get("volumeUuid") != volume: raise ValueError("preservation receipt mismatch")
  raw_fd = os.open(output_stage, os.O_RDWR | os.O_CREAT | os.O_EXCL | getattr(os, "O_NOFOLLOW", 0), 0o600)
  digestor = hashlib.sha256(); length = 0
  with os.fdopen(archive_fd, "rb") as raw:
   with gzip.GzipFile(fileobj=raw) as stream:
    while True:
     block = stream.read(CHUNK)
     if not block: break
     if length + len(block) > size: raise ValueError("archive exceeds declared length")
     digestor.update(block); length += len(block)
     if shutil.disk_usage(parent).free < floor + len(block) + 1048576: raise OSError("host free floor would be crossed")
     start=0;offset=length-len(block);zero_runs=[]
     while start+PAGE<=len(block):
      if block[start:start+PAGE].count(0)!=PAGE:start+=PAGE;continue
      run=start+PAGE
      while run+PAGE<=len(block) and block[run:run+PAGE].count(0)==PAGE:run+=PAGE
      zero_runs.append((offset+start,run-start));start=run
     if sys.platform=="darwin":
      view=memoryview(block)
      while view:
       written=os.write(raw_fd,view)
       if written<=0:raise OSError("short raw write")
       view=view[written:]
      os.fsync(raw_fd)
      for zero_offset,zero_length in zero_runs:punch(raw_fd,zero_offset,zero_length)
     else:
      cursor=0
      for zero_offset,zero_length in zero_runs:
       end=zero_offset-offset;view=memoryview(block)[cursor:end]
       while view:
        written=os.write(raw_fd,view)
        if written<=0:raise OSError("short raw write")
        view=view[written:]
       os.lseek(raw_fd,zero_length,os.SEEK_CUR);cursor=end+zero_length
      view=memoryview(block)[cursor:]
      while view:
       written=os.write(raw_fd,view)
       if written<=0:raise OSError("short raw write")
       view=view[written:]
  archive_fd=None
  if length != size or digestor.hexdigest() != digest: raise ValueError("raw length or digest mismatch")
  after = os.lstat(archive)
  if (after.st_dev,after.st_ino,after.st_size,after.st_mtime_ns,after.st_nlink) != (before.st_dev,before.st_ino,before.st_size,before.st_mtime_ns,before.st_nlink): raise ValueError("archive changed during staging")
  os.ftruncate(raw_fd, size); os.fsync(raw_fd); gpt(raw_fd, size)
  if shutil.disk_usage(parent).free < floor: raise OSError("host free floor crossed")
  actual = os.fstat(raw_fd)
  if not stat.S_ISREG(actual.st_mode) or actual.st_nlink != 1 or actual.st_size != size: raise ValueError("exact staged raw file required")
  os.close(raw_fd);raw_fd=os.open(output_stage,os.O_RDONLY|getattr(os,"O_NOFOLLOW",0));reopened=os.fstat(raw_fd)
  if (actual.st_dev,actual.st_ino,actual.st_size)!=(reopened.st_dev,reopened.st_ino,reopened.st_size):raise ValueError("staged raw identity changed")
  verification=hashlib.sha256();read_bytes=0
  while True:
   if shutil.disk_usage(parent).free < floor:raise OSError("host free floor crossed")
   block=os.read(raw_fd,CHUNK)
   if not block:break
   verification.update(block);read_bytes+=len(block)
  if read_bytes!=size or verification.hexdigest()!=digest:raise ValueError("post-close raw verification failed")
  actual=os.fstat(raw_fd)
  row = {"version":1,"path":str(output),"size":size,"sha256":digest,"volumeUuid":volume,"archiveBytes":before.st_size,"archiveDev":str(before.st_dev),"archiveIno":str(before.st_ino),"preservationReceiptSha256":hashlib.sha256(receipt_bytes).hexdigest(),"fileDev":str(actual.st_dev),"fileIno":str(actual.st_ino),"fileMtimeNs":str(actual.st_mtime_ns),"allocatedBytes":actual.st_blocks*512,"gpt":"verified"}
  pfd = os.open(proof_stage, os.O_WRONLY | os.O_CREAT | os.O_EXCL | getattr(os,"O_NOFOLLOW",0), 0o600)
  with os.fdopen(pfd,"wb") as target:
   target.write((json.dumps(row,sort_keys=True,separators=(",",":"))+"\n").encode());target.flush();os.fsync(target.fileno())
  os.link(output_stage,output,follow_symlinks=False);published=True
  os.link(proof_stage,proof,follow_symlinks=False);proof_published=True
  os.unlink(output_stage);os.unlink(proof_stage)
  return row
 finally:
  if archive_fd is not None:
   try: os.close(archive_fd)
   except OSError: pass
  if raw_fd is not None: os.close(raw_fd)
  for temporary in (output_stage,proof_stage):
   try: os.unlink(temporary)
   except FileNotFoundError: pass
  if published and not proof_published:
   try: os.unlink(output)
   except FileNotFoundError: pass

def main():
 parser=argparse.ArgumentParser();parser.parse_args()
 parent=Path(__file__).resolve().parent / "🗑️generated"
 result=stage(parent/"unmounted-rust-device-dec17.img.gz",parent/"unmounted-rust-device-dec17.json",parent/"recovered-rust-dec17.img",parent/"recovered-rust-dec17.proof.json",SIZE,DIGEST,FLOOR,VOLUME)
 print(json.dumps(result,sort_keys=True))

if __name__ == "__main__": main()
