from pathlib import Path
import hashlib,json,tarfile,time
root=Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-READINESS-ON-G1-M12/🗑️generated")
wanted={}
for archive in ("pause-0218-own.tar.gz","partition-reversion-0232.tar.gz"):
 with tarfile.open(root/archive,"r:gz") as tar:
  for member in tar.getmembers():
   if not member.isfile() or "/._" in member.name:continue
   wanted[member.name]=hashlib.sha256(tar.extractfile(member).read()).hexdigest()
for row in json.loads((root/"pause-0218-worktree.json").read_text())["captured"]:wanted.setdefault(row["path"],row["sha256"])
needles=[json.dumps(p,ensure_ascii=False).encode() for p in wanted]+[json.dumps(p,ensure_ascii=True).encode() for p in wanted]
store=Path("/Volumes/semio-store/v1/origins");began=int(time.time()*1000);latest={};local={};errors=[];total=0
for origin in sorted(store.iterdir()):
 if not origin.is_dir():continue
 try:paths=sorted(x for x in (origin/"segments").iterdir() if x.name[:1].isdigit() and x.name.endswith(".jsonl"))
 except FileNotFoundError:continue
 except OSError as error:errors.append([origin.name,str(error)]);continue
 for path in paths:
  try:
   with path.open("rb") as file:
    for line in file:
     total+=len(line)
     if not any(n in line for n in needles):continue
     try:row=json.loads(line)
     except (ValueError,UnicodeError):continue
     name=row.get("path");hlc=row.get("hlc")
     if name in wanted and isinstance(hlc,str):
      if name not in latest or hlc>latest[name].get("hlc",""):latest[name]=row
      if origin.name=="g1-m12" and row.get("sha256")==wanted[name]:local[name]=hlc
  except OSError as error:errors.append([str(path),str(error)])
 print("scanned",origin.name,flush=True)
result={"beganMs":began,"endedMs":int(time.time()*1000),"bytes":total,"errors":errors,"rows":[{"path":name,"preserved":digest,"localEvent":local.get(name),"latest":latest.get(name)} for name,digest in wanted.items()]}
with (root/"pause-0218-journal-winners.json").open("x") as f:json.dump(result,f,ensure_ascii=False)
print(json.dumps({"bytes":total,"errors":len(errors),"localMatches":len(local),"observedLatestMatches":sum(1 for r in result["rows"] if r["latest"] and r["latest"].get("sha256")==r["preserved"]),"paths":len(wanted)}),flush=True)
