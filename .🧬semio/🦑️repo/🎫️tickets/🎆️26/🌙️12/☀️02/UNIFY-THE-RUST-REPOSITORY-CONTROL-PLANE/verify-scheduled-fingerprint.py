"""🧮 Physical scheduler fingerprint and independent hashlib comparison."""
from pathlib import Path
import hashlib,json,math,os,signal,subprocess,sys,tempfile,time,uuid
T=Path(__file__).resolve().parent;G=T/"🗑️generated";W=Path.cwd().resolve();V=json.loads((W/"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🧪️tests/🛫️single-flight/directory-identity.json").read_bytes());REF=T/"scheduled-fingerprint-reference.mjs"
S=json.loads((W/"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🧬️schema/🔣️.json").read_bytes())["definitions"]["Policy"]["const"]
Q=json.loads((W/"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📋️queue-view/🧬️schema/🔣️.json").read_bytes())["definitions"]["Policy"]["const"]
def digest(x):return hashlib.sha256(x).hexdigest()
def normalize(args):
 out=[];after=False;i=0
 while i<len(args):
  token=args[i];i+=1
  if after or not token.startswith("--") or token=="--":
   if token=="--":after=True
   out.append(token);continue
  name=token.split("=",1)[0]
  if name not in Q["presentationFlags"]:out.append(token);continue
  if name in Q["valueFlags"] and "=" not in token:i+=1
 return out
def key(args,fp):
 norm=normalize(args);limit=norm.index("--") if "--" in norm else len(norm);label=" ".join(norm[:limit][:2])[:200]
 return label+"#"+digest(json.dumps([norm,fp],ensure_ascii=False,separators=(",",":")).encode())
def fingerprint(root,limit=None):
 rows=[];pending=[root]
 while pending:
  directory=pending.pop()
  with os.scandir(directory) as scan:
   for e in scan:
    if e.name in S["fingerprintSkips"] or any(e.name.startswith(x) for x in S["fingerprintSkipPrefixes"]):continue
    if e.is_dir(follow_symlinks=False):pending.append(Path(e.path));continue
    st=e.stat(follow_symlinks=False);relative=e.path[len(str(root)):];rows.append(relative+"\0"+str(st.st_size)+"\0"+str(math.floor(st.st_mtime_ns/1_000_000)))
    if len(rows)>(S["fingerprintEntries"] if limit is None else limit):return None
 rows.sort(key=lambda x:x.encode("utf-16-be","surrogatepass"))
 return digest((str(root)+"\n"+"\n".join(rows)).encode("utf8"))
def reference(root,args,limit=None):
 path=G/("fingerprint-ref-"+uuid.uuid4().hex+".json");path.write_text(json.dumps({"root":str(root),"args":args,**({"limit":limit} if limit is not None else {})}),encoding="utf8")
 try:
  p=subprocess.run(["repo","--lang=en","tools","exec","--light","bun","--",str(REF),str(path)],cwd=W,capture_output=True,text=True,timeout=60,check=True)
  return json.loads(p.stdout.splitlines()[-1])
 finally:path.unlink(missing_ok=True)
CLI=None
def native(root,args,token=None):
 token=token or str(uuid.uuid4());run=subprocess.run([str(CLI),"--fingerprint-scheduled-directory-v1",str(root),token,"--",*args],cwd=W,capture_output=True,text=True,timeout=60);assert run.returncode==0,(run.returncode,run.stderr);return token,json.loads(run.stdout)
def check(root,args):
 expected=fingerprint(root);assert expected is not None;actual=reference(root,args);assert actual=={"fingerprint":expected,"key":key(args,expected)},(actual,expected,key(args,expected));
 if CLI is not None:
  _,observed=native(root,args);assert observed==actual,(observed,actual)
 return actual
def main():
 global CLI
 CLI=Path(sys.argv[1]).resolve(strict=True) if len(sys.argv)>1 else None
 with tempfile.TemporaryDirectory(prefix="sched-fingerprint-",dir=G) as d:
  root=Path(d).resolve()/"root";root.mkdir();supported=[]
  for row in V["files"]:
   p=root/row["name"];p.parent.mkdir(parents=True,exist_ok=True)
   if "sparseBytes" in row:
    with p.open("wb") as f:f.truncate(row["sparseBytes"])
   else:p.write_text(row["text"],encoding="utf8")
   os.utime(p,ns=(row["mtimeNs"],row["mtimeNs"]))
  for name in V["skipDirectories"]:
   p=root/name;p.mkdir();(p/"ignored").write_text("ignored")
  first=check(root,V["args"]);[check(root,args) for args in V["argumentCases"]];(root/"node_modules"/"changed").write_text("ignored too");assert check(root,V["args"])==first
  try:
   (root/"symbolic-link").symlink_to("alpha.txt");check(root,V["args"]);supported.append("symlink")
  except (OSError,NotImplementedError):supported.append("symlink-unavailable")
  pre=root/"pre-epoch";pre.write_text("old")
  try:
   os.utime(pre,ns=(V["preEpochMtimeNs"],V["preEpochMtimeNs"]));actual=pre.stat().st_mtime_ns
   if actual<0:check(root,V["args"]);supported.append("pre-epoch")
   else:supported.append("pre-epoch-unavailable")
  except OSError:supported.append("pre-epoch-unavailable")
  limited=[reference(root,V["args"],V["smallLimit"]) for _ in range(2)];assert all(x["fingerprint"].startswith("unbounded:") for x in limited) and limited[0]!=limited[1]
  missing=root/"missing";unreadable=[reference(missing,V["args"]) for _ in range(2)];assert all(x["fingerprint"].startswith("unreadable:") for x in unreadable) and unreadable[0]!=unreadable[1]
 
  if CLI is not None:
   a,x=native(missing,V["args"]);b,y=native(missing,V["args"]);assert x["fingerprint"]=="unreadable:"+a and y["fingerprint"]=="unreadable:"+b and x["key"]==key(V["args"],x["fingerprint"]) and x!=y
  blocked=Path(d)/"blocked";blocked.mkdir();blocked.chmod(0)
  try:
   try:
    with os.scandir(blocked) as scan:list(scan)
    supported.append("permission-test-unavailable")
   except PermissionError:
    a=reference(blocked,V["args"]);b=reference(blocked,V["args"]);assert a["fingerprint"].startswith("unreadable:") and b["fingerprint"].startswith("unreadable:") and a!=b
    if CLI is not None:
     token,observed=native(blocked,V["args"]);assert observed["fingerprint"]=="unreadable:"+token and observed["key"]==key(V["args"],observed["fingerprint"])
    supported.append("permission-denied")
  finally:blocked.chmod(0o700)
  cancelled="not-run"
  if CLI is not None and os.name!="nt":
   area=Path(d)/"cancel";area.mkdir()
   for n in range(2048):(area/("f%04d"%n)).touch()
   child=subprocess.Popen([str(CLI),"--fingerprint-scheduled-directory-v1",str(area),str(uuid.uuid4()),"--",*V["args"]],cwd=W,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
   time.sleep(.01)
   if child.poll() is None:
    try:child.send_signal(signal.SIGINT)
    except ProcessLookupError:pass
    stdout,stderr=child.communicate(timeout=10)
    if child.returncode==130:assert not stdout;cancelled="exit-130"
    elif child.returncode==0:cancelled="finished-before-signal"
    else:raise AssertionError(("cancellation",child.returncode,stdout,stderr))
   else:child.communicate();cancelled="finished-before-signal"
  elif CLI is not None:cancelled="windows-console-not-exercised"
  print(json.dumps({"version":1,"referenceVsPython":"pass","nativeChecked":CLI is not None,"features":supported,"overflowDistinct":True,"unreadableDistinct":True,"cancellation":cancelled},ensure_ascii=False))

if __name__=="__main__":main()
