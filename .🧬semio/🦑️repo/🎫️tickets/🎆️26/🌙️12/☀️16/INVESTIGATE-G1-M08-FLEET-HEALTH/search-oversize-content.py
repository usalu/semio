from pathlib import Path
import hashlib,json,os,subprocess,time
try: os.nice(10)
except (AttributeError,OSError): pass
ticket=Path(__file__).parent; generated=ticket/"🗑️generated"; generated.mkdir(exist_ok=True)
lower=int(os.getenv("SEMIO_GIT_MIN_BYTES","1"));upper=int(os.getenv("SEMIO_GIT_MAX_BYTES","131072"));assert 1<=lower<=upper<=1073741824
small=(lower,upper)==(1,131072);medium=(lower,upper)==(131073,2097152)
checkpoint=generated/("packed-search-checkpoint.json" if small else "packed-large-checkpoint.json" if medium else "packed-oversize-checkpoint.json");report=ticket/("packed-content-search.md" if small else "packed-large-search.md" if medium else "packed-oversize-search.md")
need={"2a3a4a505297d3aac67ecb71d63ecb84bbbeefd78cf130ca0bfa33180f4f1f4c","500acb5fb7dcb3f09793e6b3c89160c345cfca96b0a83dad5bd2c6a665503ac0","5c7bde517a81aa7ff3f6d70af2900a987bb27ac8439b4bf05bd5f4903291f200","7f4dc4f4b7f6abe54a6417a2bf08732f272c490b6ebd03d39d86b757f06ebc4e","84178a877ffd1aa1e70d24ee6dadb663adb2c4ebf3c7cd9f403794f77ea31373"}
for line in Path(".cache/f/conflicts/events.jsonl").read_text().splitlines():
 row=json.loads(line); value=row.get("base","")
 if isinstance(value,str) and value.startswith(("b7d526","0a564")): need.add(value)
probe=os.getenv("SEMIO_GIT_PROBE_SHA");
if probe:
 assert len(probe)==64 and all(c in "0123456789abcdef" for c in probe)
 need={probe};checkpoint=generated/("packed-probe-checkpoint.json" if small else "packed-large-probe-checkpoint.json" if medium else "packed-oversize-probe-checkpoint.json");report=ticket/("packed-probe.md" if small else "packed-large-probe.md" if medium else "packed-oversize-probe.md")
recovery=Path(".cache/f/preserved-held"); assert not recovery.is_symlink()
previous=json.loads(checkpoint.read_text()) if checkpoint.exists() else {}
last=previous.get("last",""); prior=previous.get("checked",0); matches=previous.get("matches",{}); need-=set(matches)
base=["repo","tools","exec","--light","git","--","cat-file"]
listing=subprocess.Popen(base+["--batch-all-objects","--batch-check=%(objectname) %(objecttype) %(objectsize)"],stdout=subprocess.PIPE,stderr=subprocess.DEVNULL)
reader=subprocess.Popen(base+["--batch"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL)
started=time.monotonic(); written=0; observed=0; scanned=0; cursor=last; complete=False; error=None
try:
 for raw in listing.stdout:
  parts=raw.decode("ascii","replace").split()
  if len(parts)!=3 or len(parts[0]) not in (40,64) or not parts[2].isdigit(): continue
  oid,kind,size=parts[0],parts[1],int(parts[2])
  if last and oid<=last: continue
  if cursor and oid<=cursor: raise RuntimeError("object list not in strictly increasing order")
  observed+=1
  if kind=="blob" and lower<=size<=upper:
   reader.stdin.write((oid+"\n").encode());reader.stdin.flush(); header=reader.stdout.readline().decode("ascii","replace").split()
   if len(header)!=3 or header[0]!=oid or header[1]!="blob" or int(header[2])!=size: raise RuntimeError("unexpected object response")
   digestor=hashlib.sha256(); remaining=size
   while remaining:
    chunk=reader.stdout.read(min(1048576,remaining))
    if not chunk: raise RuntimeError("incomplete object")
    digestor.update(chunk);remaining-=len(chunk)
   if reader.stdout.read(1)!=b"\n": raise RuntimeError("missing object terminator")
   digest=digestor.hexdigest(); scanned+=1
   if digest in need:
    if not probe:
     folder=recovery/digest;folder.mkdir(parents=True,exist_ok=True);assert not folder.is_symlink();target=folder/"payload";assert not target.is_symlink()
     if target.exists():
      with target.open("rb") as existing: assert hashlib.file_digest(existing,"sha256").hexdigest()==digest
     else:
      reader.stdin.write((oid+"\n").encode());reader.stdin.flush();header=reader.stdout.readline().decode("ascii","replace").split()
      if len(header)!=3 or header[0]!=oid or header[1]!="blob" or int(header[2])!=size: raise RuntimeError("unexpected match response")
      fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600);remaining=size;verify=hashlib.sha256()
      with os.fdopen(fd,"wb") as stream:
       while remaining:
        chunk=reader.stdout.read(min(1048576,remaining))
        if not chunk: raise RuntimeError("incomplete match")
        stream.write(chunk);verify.update(chunk);remaining-=len(chunk)
       stream.flush();os.fsync(stream.fileno())
      if reader.stdout.read(1)!=b"\n" or verify.hexdigest()!=digest: raise RuntimeError("match verification failed")
    matches[digest]=oid;need.remove(digest)
   if scanned%250==0: time.sleep(0.1)
  cursor=oid
  if time.monotonic()-started>=120 or not need: break
 else: complete=listing.wait()==0
except Exception as exc: error=type(exc).__name__+": "+str(exc)
finally:
 for proc in (listing,reader):
  if proc.poll() is None: proc.terminate()
 for proc in (listing,reader):
  try: proc.wait(timeout=5)
  except subprocess.TimeoutExpired: proc.kill();proc.wait()
state={"last":cursor,"checked":prior+scanned,"matches":matches,"complete":complete,"error":error}
checkpoint.write_text(json.dumps(state,indent=2)+"\n")
report.write_text("# Bounded Packed Content Search\n\nRead-only low-priority search of locally available Git objects, in hash order. Only blobs in the selected byte band are checked; other objects, other sizes and unavailable copies are not covered. The checkpoint is a progress marker, not a proof of absence. Matches are preserved by content hash outside the ticket.\n\nChecked blobs: "+str(state["checked"])+"; objects observed in this pass: "+str(observed)+"; complete: "+str(complete)+"; error: "+str(error)+"; matches: "+repr(matches)+".\n")
report.open("a").write("\nByte band: "+str(lower)+"–"+str(upper)+".\n")
print("checked",state["checked"],"observed",observed,"complete",complete,"error",error,"matches",len(matches),flush=True)
