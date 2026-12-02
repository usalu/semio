"""🔭 Measure repaired contacts and render the previously uninspected figures."""
import subprocess,sys
from pathlib import Path
w=Path(__file__).parent
g=w.parent/"🗑️generated/goofy"
group=sys.argv[1]
cases={
"cat":[("🐕️animals/domestic-cat","50,100,200,500",["--pose","sitting-tail-wrapped","--parts","tail|metatarsus|paw"],True),("🐕️animals/domestic-cat","50,100,200,500",[],False),("🐕️animals/domestic-cat","50,100,200,500",["--clip","walk-cycle","--t",".35"],False)],
"doctor":[("👤️humans/doctor-with-clipboard","50",["--parts","smile|thumb|palm|clipboard|paper|clip|pen"],True),("👤️humans/doctor-with-clipboard","50",["--clip","read-and-note","--t","4"],False),("👤️humans/doctor-with-clipboard","50",["--pose","talking-to-patient"],False)],
"scooter":[("👤️humans/e-scooter-rider","50,100,200,500",["--pose","kicking-off","--parts","shoe|foot|toe"],True),("👤️humans/e-scooter-rider","50,200,500",[],False),("👤️humans/e-scooter-rider","100",[],True),*[("👤️humans/e-scooter-rider","50,100,200,500",["--clip","kick-start","--t",t,"--parts","shoe|foot|toe"],False) for t in (".4",".8","1.2","1.6","2.0","2.4","2.8")]],
"extra":[("👤️humans/cyclist","100",[],True),("👤️humans/elderly-person-knitting","100",[],True)]}
for i,(slug,scales,args,visual) in enumerate(cases[group]):
    p=g/("final-contact-"+group+"-"+str(i)+".txt")
    cmd=["repo","tools","exec","--light","bun","--",str(w/"look.ts"),"--asset",slug,"--scale",scales,*args]
    if not visual:cmd+=["--check","true"]
    with p.open("w") as out:r=subprocess.run(cmd,stdout=out,stderr=subprocess.STDOUT)
    print(group,i,r.returncode,flush=True)
