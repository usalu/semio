"""📡️ For landing rollback points: the applied paths the replica still holds for a change group, and those whose applied content is not the latest entry of this machine's journal.
Usage: python3 -I landed-published.py <rollback-id>..."""
import glob,json,os,sys,time
ROOT=os.path.abspath(__file__).split("/.🧬semio/")[0]
ROLLBACKS=os.path.expanduser("~/Library/Caches/semio/land/3f08bbea4d32/rollback")
SEGMENTS="/Users/Shared/semio-store/v1/origins/g1-server/segments/*.jsonl"
applied={}
for identity in sys.argv[1:]:
    for entry in json.load(open(f"{ROLLBACKS}/{identity}/rollback.json"))["entries"]:
        applied[entry["path"]]=entry["after"]
rows={}
for line in open(os.path.join(ROOT,".cache/f/conflicts/events.jsonl"),encoding="utf-8"):
    row=json.loads(line)
    if row.get("path") in applied: rows[(row["path"],row.get("hlc"))]=row
held=sorted({path for (path,_),row in rows.items() if row["event"]=="conflict-detected" and row.get("held")})
latest={}
for segment in sorted(glob.glob(SEGMENTS))[-40:]:
    for line in open(segment,encoding="utf-8"):
        try: row=json.loads(line)
        except ValueError: continue
        if row.get("path") in applied: latest[row["path"]]=row
unpublished=sorted(p for p,h in applied.items() if latest.get(p,{}).get("sha256")!=h)
print(time.strftime("%T"),"paths",len(applied),"held",len(held),"not in journal",len(unpublished))
for p in held: print("  held:",p)
for p in unpublished: print("  not in journal:",p)
