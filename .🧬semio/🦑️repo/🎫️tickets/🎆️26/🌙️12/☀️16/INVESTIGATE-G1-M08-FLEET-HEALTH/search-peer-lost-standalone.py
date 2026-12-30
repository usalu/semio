from pathlib import Path
import base64,hashlib,json,os,subprocess,sys

root=Path.cwd();ticket=Path(__file__).parent;peer=sys.argv[1];assert peer in {"g1-server","g1-m02","g1-m03","g1-m07","g1-m10","g1-m11","g1-m13","g1-m14","g1-m17"}
recovery=root/".cache/f/preserved-held";rows=[json.loads(line) for line in (root/".cache/f/unpublished-edits.jsonl").read_text().splitlines() if line.strip()]
wanted={row.get("local",{}).get("sha256") for row in rows};wanted.update(("b7d526371a1eef9785c24ca66df358248a60896918e91fec0e4ef69376feda0c","0a56408187a1cc60f54dfbc162b5336d1b1ad1c304e31e8d89e741b1666a8862"));wanted={h for h in wanted if isinstance(h,str) and len(h)==64 and not (recovery/h/"payload").exists()}
def call(request):
 cmd=["repo","fleet","mesh","call",peer,"lost","--json","--input="+json.dumps(request,ensure_ascii=False)];p=subprocess.run(cmd,capture_output=True,text=True,check=True,timeout=25,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"});return json.loads(p.stdout)["result"]
entries=[];saved=[];errors=[];checked=0;complete=False
try:
 after=""
 while True:
  result=call({"op":"entries","after":after,"limit":200});assert not result.get("error");entries.extend(result.get("rows",[]));next=result.get("next")
  if next is None:break
  if not isinstance(next,str) or next<=after:raise ValueError("invalid cursor")
  after=next
 requests=[{"entry":item["entry"],"path":""} for item in entries if item.get("kind")=="f"]
 for at in range(0,len(requests),5):
  result=call({"op":"fetch","files":requests[at:at+5]})
  if result.get("rest"):errors.append("fetch remainder")
  for row in result.get("rows",[]):
   if row.get("error"):errors.append((row.get("entry"),row["error"]));continue
   data=base64.b64decode(row["base64"],validate=True);digest=hashlib.sha256(data).hexdigest();checked+=1
   if digest!=row.get("sha256"):raise ValueError("peer digest mismatch")
   if digest not in wanted:continue
   folder=recovery/digest;folder.mkdir(parents=True,exist_ok=True);target=folder/"payload";assert not recovery.is_symlink() and not folder.is_symlink() and not target.is_symlink()
   try:fd=os.open(target,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
   except FileExistsError:assert hashlib.sha256(target.read_bytes()).hexdigest()==digest
   else:
    with os.fdopen(fd,"wb") as stream:stream.write(data);stream.flush();os.fsync(stream.fileno())
   saved.append((row["entry"],digest))
 complete=True
except (OSError,ValueError,KeyError,subprocess.SubprocessError,AssertionError) as error:errors.append(type(error).__name__+": "+str(error)[:200])
(ticket/("peer-lost-standalone-"+peer+".md")).write_text("# Standalone Retained Files: "+peer+"\n\nRead-only point-in-time hash search of accessible standalone files, excluding entries refused by the peer gate. Other sources and later changes are not covered.\n\nEntries: "+str(len(entries))+"; checked: "+str(checked)+"; complete: "+str(complete)+"; recovered: "+repr(saved)+"; errors: "+repr(errors)+"\n")
print(peer,"entries",len(entries),"checked",checked,"complete",complete,"saved",len(saved),"errors",len(errors))
