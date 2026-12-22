from pathlib import Path
import json,tarfile,time
root=Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-READINESS-ON-G1-M12/🗑️generated")
with tarfile.open(root/"pause-2337-preservation.tar.gz","r:gz") as tar: rows=json.load(tar.extractfile("manifest.json"))["files"]
wanted={r["path"]:r["sha256"] for r in rows}
needles=[json.dumps(p,ensure_ascii=False).encode() for p in wanted]+[json.dumps(p,ensure_ascii=True).encode() for p in wanted]
store=Path("/Volumes/semio-store/v1/origins"); began=int(time.time()*1000); latest={}; errors=[]; total=0
for origin in sorted(store.iterdir()):
    if not origin.is_dir(): continue
    segments=origin/"segments"
    try: paths=sorted(x for x in segments.iterdir() if x.name[:1].isdigit() and x.name.endswith(".jsonl"))
    except FileNotFoundError: continue
    except OSError as error: errors.append([origin.name,str(error)]); continue
    for path in paths:
        try:
            with path.open("rb") as file:
                for line in file:
                    total+=len(line)
                    if not any(n in line for n in needles): continue
                    try: row=json.loads(line)
                    except (ValueError,UnicodeError): continue
                    name=row.get("path"); hlc=row.get("hlc")
                    if name in wanted and isinstance(hlc,str) and (name not in latest or hlc>latest[name].get("hlc","")): latest[name]=row
        except OSError as error: errors.append([str(path),str(error)])
    print("scanned origin",origin.name,flush=True)
result={"version":1,"beganMs":began,"endedMs":int(time.time()*1000),"bytes":total,"errors":errors,"rows":[{"path":name,"preserved":digest,"latest":latest.get(name)} for name,digest in wanted.items()]}
(root/"preserved-journal-winners.json").write_text(json.dumps(result,ensure_ascii=False))
print("bytes",total,"errors",len(errors),"matched",sum(1 for r in result["rows"] if r["latest"] and r["latest"].get("sha256")==r["preserved"]),"of",len(wanted),flush=True)
