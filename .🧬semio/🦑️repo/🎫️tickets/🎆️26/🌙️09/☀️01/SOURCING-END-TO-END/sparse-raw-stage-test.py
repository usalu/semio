import gzip, hashlib, importlib.util, json, os, shutil, sqlite3, struct, tempfile, zlib
from pathlib import Path

here=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location("stage",here/"sparse-raw-stage.py")
module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
cases=json.loads((here/"sparse-raw-stage.json").read_text())["cases"]
size=8*1024*1024;last=size//512-1; entries=bytes(128*16);crc=zlib.crc32(entries);guid=bytes(range(16))
def header(current,backup,table):
 row=bytearray(512);struct.pack_into("<8sIIIIQQQQ16sQIII",row,0,b"EFI PART",0x10000,92,0,0,current,backup,34,last-34,guid,table,16,128,crc);struct.pack_into("<I",row,16,zlib.crc32(row[:92]));return row
data=bytearray(size);data[512:1024]=header(1,last,2);data[1024:1024+len(entries)]=entries;data[(last-4)*512:(last-4)*512+len(entries)]=entries;data[last*512:]=header(last,1,last-4);data[100000:100008]=b"evidence"
db=sqlite3.connect(":memory:")
base=here/"🗑️generated";base.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="sparse-test-",dir=base) as name:
 root=Path(name).resolve()
 for row in cases:
  source=bytearray(data)
  if row["mutate"]=="gpt":source[512]=0
  archive=root/(row["name"].replace(" ","-")+".gz");receipt=root/(archive.stem+".json");output=root/(archive.stem+".img");proof=root/(archive.stem+".proof")
  with gzip.open(archive,"wb") as f:f.write(source)
  sha=hashlib.sha256(source).hexdigest();expected="0"*64 if row["mutate"]=="digest" else sha
  receipt.write_text(json.dumps({"size":size,"sha256":expected,"archiveBytes":archive.stat().st_size}))
  ok=True
  try: result=module.stage(archive,receipt,output,proof,size,expected,2**63 if row["mutate"]=="floor" else 0)
  except (ValueError,OSError) as error:ok=False;failure=str(error)
  oracle=bool(db.execute("select ? = 'none'",(row["mutate"],)).fetchone()[0]);assert ok==row["accepted"]==oracle,(row["name"],failure if not ok else "unexpected success")
  if ok:
   assert output.stat().st_size==size and output.stat().st_blocks*512<size,(output.stat().st_size,output.stat().st_blocks*512,result["allocatedBytes"])
   assert output.read_bytes()==source and hashlib.sha256(output.read_bytes()).hexdigest()==sha
   assert json.loads(proof.read_text())==result and result["fileIno"]==str(output.stat().st_ino)
   try:module.stage(archive,receipt,output,proof,size,expected,0);raise AssertionError("overwrite accepted")
   except FileExistsError:pass
  else:assert not output.exists() and not proof.exists()
  assert not list(root.glob(".raw-stage-*")) and not list(root.glob(".proof-stage-*"))
db.close();print("sparse raw stage: 4 cases and SQLite oracle passed")
