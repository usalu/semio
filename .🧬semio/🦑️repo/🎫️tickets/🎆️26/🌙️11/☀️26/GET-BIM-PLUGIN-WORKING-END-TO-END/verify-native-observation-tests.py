from pathlib import Path
import hashlib,json,re,runpy
p=Path(__file__).parent
native=runpy.run_path(str(p/"native-observation-parity.py"))["out"]
w=json.loads((p/"native-observation-tests-witness.json").read_text());native_w=json.loads((p/"native-observation-generation-witness.json").read_text());assert w["requiresNativePatchSha256"]==native_w["patchSha256"]
patch=(p/"native-observation-tests.patch").read_text();assert hashlib.sha256(patch.encode()).hexdigest()==w["patchSha256"]
lines=patch.splitlines(keepends=True);i=0;count=0
while i<len(lines):
 previous=lines[i].rstrip("\n");name=lines[i+1][6:].rstrip("\n");entry=w[name];i+=2;out=[]
 if previous=="--- /dev/null":
  assert entry["before"] is None and not Path(name).exists();old=[]
 elif entry["before"]==native_w.get(name,{}).get("after"):
  assert name.endswith("🎫️gate/📖️status/🦀️.rs"); data=native[name];assert hashlib.sha256(data.encode()).hexdigest()==entry["before"];old=data.splitlines(keepends=True)
 else:
  data=Path(name).read_text();assert hashlib.sha256(data.encode()).hexdigest()==entry["before"];old=data.splitlines(keepends=True)
 pos=0
 while i<len(lines) and lines[i].startswith("@@ "):
  m=re.match(r"@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@",lines[i]);assert m;at=max(0,int(m.group(1))-1);out+=old[pos:at];pos=at;i+=1
  while i<len(lines) and not lines[i].startswith("--- ") and lines[i][:1] in (" ","+","-"):
   k,v=lines[i][0],lines[i][1:]
   if k in (" ","-"):assert old[pos]==v;pos+=1
   if k in (" ","+"):out.append(v)
   i+=1
 out+=old[pos:];assert hashlib.sha256("".join(out).encode()).hexdigest()==entry["after"];count+=1
print(json.dumps({"testPatchSha256":w["patchSha256"],"files":count,"fixtureSha256":hashlib.sha256((p/"ts-observation-generation-fixture.json").read_bytes()).hexdigest(),"rustCompiled":False,"rustExecuted":False}))
