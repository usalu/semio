import json,sys,subprocess
from pathlib import Path
ticket=Path(__file__).parent
manifest=json.loads(Path("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔣️.json").read_text())
checker=next(ticket.parents[2].glob("*11/*30/STAFFAGE-STYLES-LIBRARY*/*check-styles-all.ts"))
out=ticket/"🗑️generated"/"allstyles.log"
done={line.split()[0] for line in out.read_text().splitlines() if "problems 0," in line} if out.exists() else set()
def check(ids):
    group=",".join(ids)
    if group in done:return
    r=subprocess.run([sys.argv[1],"--smol",str(checker),"--asset",group],text=True,capture_output=True)
    if r.returncode and len(ids)>1:
        for i in ids:check([i])
        return
    with out.open("a") as f:print(group,r.returncode,r.stdout.strip(),r.stderr.strip(),file=f)
ids=[e["id"] for e in reversed(manifest["entries"])]
starts=range(0,len(ids),5)
for i in (reversed(starts) if "--reverse" in sys.argv else starts):
    if "--reverse" in sys.argv and ",".join(ids[i:i+5]) in out.read_text(): break
    check(ids[i:i+5])

