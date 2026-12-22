from pathlib import Path
import json,tarfile
root=Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-READINESS-ON-G1-M12/🗑️generated")
with tarfile.open(root/"pause-2337-preservation.tar.gz","r:gz") as tar: rows=json.load(tar.extractfile("manifest.json"))["files"]
wanted={(row["path"],row["sha256"]) for row in rows}
digests=[row["sha256"] for row in rows]
found={}
segments=Path("/Volumes/semio-store/v1/origins/g1-m12/segments")
files=sorted(x for x in segments.iterdir() if x.name[:1].isdigit() and x.name.endswith(".jsonl"))
for path in files:
    try:
        with path.open() as file:
            for line in file:
                if not any(digest in line for digest in digests): continue
                try: event=json.loads(line)
                except json.JSONDecodeError: continue
                key=(event.get("path"),event.get("sha256"))
                if key in wanted: found[key]=event.get("hlc")
    except OSError as error: print("read error",path.name,type(error).__name__)
print("segments",len(files),"matched path+sha",len(found),"of",len(wanted))
for path,digest in sorted(wanted):
    if (path,digest) not in found: print("not matched",path)
    else: print("matched",found[(path,digest)],path)
