"""🔎 Check the exact small-figure ink settings and posed silhouettes of the first three Goofy human groups."""
import json,subprocess
from pathlib import Path
w=Path(__file__).parent
t=w.parent
g=t/"🗑️generated/goofy"
catalog=Path("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog")
chunks=json.loads((t/"🗂️queue.json").read_text())["chunks"]
for chunk in chunks[1:4]:
    for slug in chunk["assets"]:
        d=catalog/slug
        a=json.loads((d/"🔣️.json").read_text())["asset"]
        r=json.loads((d/"🎭️styles/goofy/🔣️.json").read_text())["rendition"]
        assert r["volumes"]["500"]["outlineMm"]==.1
        shapes=r["representations"].get("500",{}).get("geometry",{})
        assert all(s["penMm"]==.04 for view in shapes.values() for s in view)
        name=slug.split("/")[-1]
        run=["repo","tools","exec","--light","bun","--"]
        for mode,cmd in [("schema",["schema.ts",slug]),("default",["look.ts","--asset",slug,"--scale","500"]),("clip",["look.ts","--asset",slug,"--scale","500","--clip",a["presentation"]["defaultClip"],"--t","0.35","--check","true"])]:
            proc=subprocess.run(run+[str(w/cmd[0]),*cmd[1:]],capture_output=True,text=True)
            (g/(name+"-ink-"+mode+".txt")).write_text(proc.stdout+proc.stderr)
            print(name,mode,proc.returncode,flush=True)
