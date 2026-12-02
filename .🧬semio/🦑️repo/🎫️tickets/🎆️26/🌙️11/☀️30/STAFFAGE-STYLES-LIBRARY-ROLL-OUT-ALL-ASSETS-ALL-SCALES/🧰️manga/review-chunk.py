"""🔎 Check a published manga group and render its scale and motion contact sheets under one capacity grant."""
from pathlib import Path
import json
import subprocess
import sys
ticket=Path(__file__).resolve().parent.parent
group=int(sys.argv[1])
assets=json.loads((ticket/"🗂️queue.json").read_text())["chunks"][group]["assets"]
out=ticket/"🗑️generated/manga"/f"astra-{group:02d}"
out.mkdir(parents=True,exist_ok=True)
def run(script,args,name):
    cmd=["repo","tools","exec","--light","bun","--",str(ticket/"🧰️manga"/script),*args]
    result=subprocess.run(cmd,capture_output=True,text=True)
    (out/name).write_text(result.stdout+result.stderr)
    result.check_returncode()
for asset in assets:
    run("look.ts",["--asset",asset,"--png","none"],asset.split("/")[1]+".txt")
for flags,name in [([],"motion.txt"),(["--scales"],"scales.txt")]:
    run("review-motion.ts",[*flags,str(out),*assets],name)
