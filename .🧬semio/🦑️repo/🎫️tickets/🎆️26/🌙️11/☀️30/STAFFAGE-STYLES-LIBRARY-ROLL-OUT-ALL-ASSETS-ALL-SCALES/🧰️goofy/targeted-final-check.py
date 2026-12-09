"""🔎 Verify the moving car and chair, handheld props and the jogger reference envelope."""
import subprocess,sys
from pathlib import Path
w=Path(__file__).parent
g=w.parent/"🗑️generated/goofy"
samples={
"city-car":("🚜️vehicles",50,["parked","hatch-open","bonnet-open"],"park-and-open-hatch",8),
"cafe-chair":("🛋️furniture",50,["seat-rest","tilted-on-two-legs"],"pull-out-and-sit",.5),
"person-with-white-cane":("👤️humans",200,["constant-contact-stance","diagonal-technique"],"constant-contact-walk",.35),
"standing-violinist":("👤️humans",200,["playing","bow-at-tip"],"bowing",.35),
"jogger":("👤️humans",500,[],"jog",.35)}
import json
for name in sys.argv[1:] or samples:
    cat,scale,poses,clip,seconds=samples[name];slug=cat+"/"+name
    asset=json.loads((Path("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog")/slug/"🔣️.json").read_text())["asset"]
    if name=="jogger":poses=[asset["presentation"]["defaultPose"]];clip=asset["presentation"]["defaultClip"]
    if name=="cafe-chair":poses[0]=asset["presentation"]["defaultPose"]
    base=["repo","tools","exec","--light","bun","--"]
    for k,args in [("schema",[str(w/"schema.ts"),slug])]+[(p,[str(w/"look.ts"),"--asset",slug,"--scale",str(scale),"--pose",p]) for p in poses]+[("clip",[str(w/"look.ts"),"--asset",slug,"--scale",str(scale),"--clip",clip,"--t",str(seconds),"--check","true"])]:
        r=subprocess.run(base+args,capture_output=True,text=True);(g/(name+"-target-"+k+".txt")).write_text(r.stdout+r.stderr);print(name,k,r.returncode,flush=True)
        if r.returncode:raise SystemExit(r.returncode)
