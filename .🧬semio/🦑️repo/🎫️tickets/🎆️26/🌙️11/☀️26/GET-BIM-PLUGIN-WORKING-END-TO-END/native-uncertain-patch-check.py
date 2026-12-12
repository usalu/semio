import json,hashlib,re
from pathlib import Path
t=Path(__file__).parent;w=json.loads((t/"native-observation-uncertain-witness.json").read_text());raw=(t/"native-observation-uncertain.patch").read_text();assert hashlib.sha256(raw.encode()).hexdigest()==w["patchSha256"];lines=raw.splitlines(keepends=True);i=0;out={}
while i<len(lines):
 assert lines[i].startswith("--- a/");p=Path(lines[i][6:].rstrip("\n"));original=p.read_text();assert hashlib.sha256(original.encode()).hexdigest()==w["files"][str(p)]["before"];old=original.splitlines(keepends=True);i+=2;result=[];pos=0
 while i<len(lines) and lines[i].startswith("@@ "):
  m=re.match(r"@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@",lines[i]);assert m;at=int(m.group(1))-1;result+=old[pos:at];pos=at;i+=1
  while i<len(lines) and not lines[i].startswith("--- ") and lines[i][:1] in (" ","+","-"):
   k,v=lines[i][0],lines[i][1:]
   if k in (" ","-"):assert old[pos]==v;pos+=1
   if k in (" ","+"):result.append(v)
   i+=1
 result+=old[pos:];data="".join(result);assert hashlib.sha256(data.encode()).hexdigest()==w["files"][str(p)]["after"];out[str(p)]=data
def one(suffix):return next(v for k,v in out.items() if k.endswith(suffix))
status=one("🎫️gate/📖️status/🟦️.ts");decision=one("📏️decision/🟦️.ts");snippet=status[status.index("function withGrantStatsV1("):status.index("type HostRosterScanPortsV1")]; funcs={}
for name in ("keptHostMegabytesV1","chargedHostMegabytesV1"):
 m=re.search(r"export function "+name+r"\([^\n]*\n(?:[^\n]*\n)*?}",decision);assert m,name;funcs[name]=m.group(0)
schema=json.loads(one("🧬️schema/🔣️.json"));assert schema["definitions"]["Grant"]["properties"]["observationUncertain"]["type"]=="boolean"
assert 'if grant.yes("observationUncertain"){return reserved(grant);}' in one("📏️decision/💳️charge/🦀️.rs");assert 'next["observationUncertain"] = true.into()' in one("🎫️gate/📜️receipt/🦀️.rs");assert 'row.get("revision").is_none()' in one("🎫️gate/📖️status/🦀️.rs")
path=t/"🗑️generated/native-uncertain-snippets.json";path.parent.mkdir(parents=True,exist_ok=True);path.write_text(json.dumps({"status":snippet,"functions":funcs,"patchSha256":w["patchSha256"]}));print(json.dumps({"files":len(out),"patchSha256":w["patchSha256"]}))
