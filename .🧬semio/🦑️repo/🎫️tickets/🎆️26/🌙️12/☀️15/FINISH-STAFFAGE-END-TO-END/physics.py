from pathlib import Path
import subprocess,sys,json
ticket=Path(__file__).parent
batches=json.loads((ticket/"🗂️batches.json").read_text())
out=ticket/"🗑️generated"/"physics.log"
ids=list(dict.fromkeys(["hosta-clump"]+[item["slug"] for batch in batches.values() for item in batch]))
if "--batches" in sys.argv: ids=[item["slug"] for batch in sys.argv[3:] for item in batches[batch]]
for slug in (reversed(ids) if "--reverse" in sys.argv else ids):
    if out.exists() and f"PASS {slug}\n" in out.read_text(): continue
    r=subprocess.run([sys.argv[1],"--smol","🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts","--asset",slug,"--no-progress","--quiet"],capture_output=True,text=True)
    with out.open("a") as f:
        print("PASS" if r.returncode==0 else "FAIL",slug,file=f)
        if r.returncode:print(r.stdout,r.stderr[-500:],file=f)

