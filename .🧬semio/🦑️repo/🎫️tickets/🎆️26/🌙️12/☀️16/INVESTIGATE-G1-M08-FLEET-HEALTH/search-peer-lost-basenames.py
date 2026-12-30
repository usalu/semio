from pathlib import Path
import base64,hashlib,json,os,subprocess,sys,time
root=Path.cwd();ticket=Path(__file__).parent;recovery=root/".cache/f/preserved-held";peer=sys.argv[1]
assert peer in {"g1-server","g1-m02","g1-m03","g1-m07","g1-m10","g1-m11","g1-m13","g1-m14","g1-m17","g1-m01","g1-m06","g1-m12","g1-m15","g1-m16","g1-m18","g1-m20","g1-m21","g1-m22"}
rows=[json.loads(line) for line in (root/".cache/f/unpublished-edits.jsonl").read_text().splitlines() if line.strip()];paths={}
for row in rows:
 h=row.get("local",{}).get("sha256");p=row.get("path")
 if isinstance(p,str) and isinstance(h,str) and len(h)==64 and all(c in "0123456789abcdef" for c in h) and not (recovery/h/"payload").exists():paths.setdefault(p,set()).add(h)
for row in map(json.loads,(root/".cache/f/conflicts/events.jsonl").read_text().splitlines()):
 h=row.get("base");p=row.get("path")
 if isinstance(p,str) and isinstance(h,str) and h.startswith(("b7d526","0a564")):paths.setdefault(p,set()).add(h)
basenames={}
for path,hashes in paths.items():basenames.setdefault(path.split("/")[-1],set()).update(hashes)
def call(request):
 cmd=["repo","fleet","mesh","call",peer,"lost","--json","--input="+json.dumps(request,ensure_ascii=False)];p=subprocess.run(cmd,capture_output=True,text=True,check=True,timeout=25,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"});return json.loads(p.stdout)["result"]
saved=[];errors=[];entries=[];tree_count=0;checked=0;complete=False;started=time.monotonic()
try:
 after=""
 while True:
  d=call({"op":"entries","after":after,"limit":200})
  if d.get("error"):raise ValueError("entries "+str(d["error"]))
  entries.extend(d.get("rows",[]));n=d.get("next")
  if n is None:break
  if not isinstance(n,str) or n<=after:raise ValueError("invalid entry cursor")
  after=n
  if time.monotonic()-started>90:raise TimeoutError("entry budget")
 for entry in entries:
  if time.monotonic()-started>120:raise TimeoutError("tree budget")
  if entry.get("kind")!="d":continue
  tree=call({"op":"tree","entry":entry["entry"]});tree_count+=1
  if tree.get("error") or tree.get("truncated"):errors.append((entry["entry"],tree.get("error") or "tree truncated"))
  matches=[{"entry":entry["entry"],"path":row["path"]} for row in tree.get("rows",[]) if row.get("kind")=="f" and row.get("path","").split("/")[-1] in basenames]
  if len(matches)>100:errors.append((entry["entry"],"basename match limit"));matches=matches[:100]
  for start in range(0,len(matches),5):
   if time.monotonic()-started>120:raise TimeoutError("fetch budget")
   answer=call({"op":"fetch","files":matches[start:start+5]});checked+=len(answer.get("rows",[]))
   if answer.get("rest"):errors.append((entry["entry"],"fetch remainder"))
   for row in answer.get("rows",[]):
    if row.get("error"):errors.append((row.get("path"),row["error"]));continue
    data=base64.b64decode(row["base64"],validate=True);digest=hashlib.sha256(data).hexdigest()
    if digest!=row.get("sha256"):raise ValueError("peer digest mismatch")
    if digest not in basenames.get(row["path"].split("/")[-1],set()):continue
    folder=recovery/digest;folder.mkdir(parents=True,exist_ok=True);target=folder/"payload"
    if recovery.is_symlink() or folder.is_symlink() or target.is_symlink():raise ValueError("unsafe recovery")
    try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
    except FileExistsError:
     if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("saved mismatch")
    else:
     with os.fdopen(fd,"wb") as stream:stream.write(data);stream.flush();os.fsync(stream.fileno())
    if hashlib.sha256(target.read_bytes()).hexdigest()!=digest:raise ValueError("backup mismatch")
    saved.append((row["path"],digest,entry["entry"]))
 complete=True
except (OSError,ValueError,KeyError,subprocess.SubprocessError,TimeoutError) as error:errors.append(("operation",type(error).__name__+": "+str(error)[:200]))
(ticket/("peer-lost-basenames-"+peer+".md")).write_text("# Peer Retained Entries: "+peer+"\n\nRead-only inspection of retained non-round entries; matching basenames of current notice paths and held bases were compared by exact hash. Standalone files, truncated trees, inaccessible entries, nonmatching paths and later changes are not covered.\n\nEntries: "+str(len(entries))+"; trees: "+str(tree_count)+"; checked files: "+str(checked)+"; complete: "+str(complete)+"; saved: "+repr(saved)+"; errors: "+repr(errors)+"\n")
print(peer,"entries",len(entries),"trees",tree_count,"checked",checked,"complete",complete,"matches",len(saved),"errors",len(errors))
