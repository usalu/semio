from pathlib import Path
import hashlib,json,os,subprocess,sys

root=Path.cwd();ticket=Path(__file__).parent;recovery=root/".cache/f/preserved-held";progress=ticket/"🗑️generated/notice-store-progress.jsonl"
if "--worker" in sys.argv:
 machine=json.loads((root/".cache/f/machine.json").read_text());store=Path(machine["storeRoot"])/"v1/blobs"
 for digest in json.loads(sys.stdin.read()):
  result={"sha256":digest,"status":"absent"}
  try:
   source=store/digest[:2]/digest;data=source.read_bytes()
   if hashlib.sha256(data).hexdigest()!=digest:raise ValueError("digest mismatch")
   folder=recovery/digest;folder.mkdir(parents=True,exist_ok=True);target=folder/"payload";assert not recovery.is_symlink() and not folder.is_symlink() and not target.is_symlink()
   try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
   except FileExistsError:assert hashlib.sha256(target.read_bytes()).hexdigest()==digest
   else:
    with os.fdopen(fd,"wb") as stream:stream.write(data);stream.flush();os.fsync(stream.fileno())
   assert hashlib.sha256(target.read_bytes()).hexdigest()==digest;result["status"]="saved"
  except FileNotFoundError:pass
  except (OSError,ValueError,AssertionError) as error:result["status"]=type(error).__name__
  with progress.open("a") as out:out.write(json.dumps(result)+"\n");out.flush();os.fsync(out.fileno())
 sys.exit(0)
rows=[json.loads(line) for line in (root/".cache/f/unpublished-edits.jsonl").read_text().splitlines() if line.strip()];wanted={row.get("local",{}).get("sha256") for row in rows};wanted=sorted(h for h in wanted if isinstance(h,str) and len(h)==64 and all(c in "0123456789abcdef" for c in h) and not (recovery/h/"payload").exists())
frozen=ticket/"🗑️generated/notice-store-targets.json"
if frozen.exists():wanted=json.loads(frozen.read_text())
else:frozen.write_text(json.dumps(wanted)+"\n")
offset=int(sys.argv[1]) if len(sys.argv)>1 else 0;batch=wanted[offset:offset+10];before=progress.stat().st_size if progress.exists() else 0
cmd=["repo","tools","exec","--light","python","--",str(Path(__file__)),"--worker"]
try:
 result=subprocess.run(cmd,input=json.dumps(batch),capture_output=True,text=True,timeout=45,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"});state="exit "+str(result.returncode)
except subprocess.TimeoutExpired:state="timed out"
updates=[]
if progress.exists():
 with progress.open("r") as stream:
  stream.seek(before);updates=[json.loads(line) for line in stream if line.strip()]
report=ticket/"notice-store-search.md";previous=report.read_text() if report.exists() else "# Unpublished Hash Lookup in Shared Store\n\nRead-only exact content-addressed lookup. Matches are verified before exclusive local preservation. A timeout or absent blob does not establish irretrievability.\n"
report.write_text(previous+"\nOffset "+str(offset)+"; requested "+str(len(batch))+"; "+state+"; results "+repr(updates)+".\n")
print("offset",offset,"requested",len(batch),"completed",len(updates),"saved",sum(row.get("status")=="saved" for row in updates),state)
