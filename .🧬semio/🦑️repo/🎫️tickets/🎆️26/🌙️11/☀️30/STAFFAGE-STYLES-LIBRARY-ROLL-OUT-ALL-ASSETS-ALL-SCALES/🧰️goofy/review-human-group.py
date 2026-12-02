"""🔍 Measure the five figures of a human group in their default pose and moving clip."""
import json
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parents[1]
catalog = Path("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog")
chunks = json.loads(next(ticket.glob("*queue.json")).read_text())["chunks"]
generated = next(ticket.glob("*generated")) / "goofy"
failed = False
for slug in chunks[int(sys.argv[1])]["assets"]:
    if len(sys.argv)>2 and slug.split("/")[-1] not in sys.argv[2:]:
        continue
    asset = json.loads((catalog / slug / "🔣️.json").read_text())["asset"]
    for state, extra in (("default", []), ("clip", ["--clip", asset["presentation"]["defaultClip"], "--t", "0.35"])):
        cmd = ["repo","tools","exec","--light","bun","--",str(Path(__file__).with_name("look.ts")),"--asset",slug,"--scale","50,100,200,500","--check","true",*extra]
        result = subprocess.run(cmd, capture_output=True, text=True)
        (generated / (slug.split("/")[-1]+"-"+state+"-qa.txt")).write_text(result.stdout+result.stderr)
        failed |= result.returncode != 0
        print(slug,state,result.returncode,flush=True)

raise SystemExit(int(failed))
