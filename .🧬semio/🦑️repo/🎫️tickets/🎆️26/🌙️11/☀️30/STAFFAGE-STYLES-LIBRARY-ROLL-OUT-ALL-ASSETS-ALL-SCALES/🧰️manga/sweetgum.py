"""🖋️ Long low branches shorten up the leader into a pyramidal sweetgum with pointed star leaves."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["sweetgum-bark","sweetgum-bark-young","sweetgum-leaf-sun","sweetgum-leaf-shade","sweetgum-wood"]
NOTES=text(*["Long low branches shorten up the leader into a pyramidal sweetgum with pointed star leaves.","Lange untere Äste verkürzen sich am Leittrieb zu einer pyramidenförmigen Krone mit spitzen Sternblättern."])
DECISIONS=bilingual_decisions([["Star points cut the edges of twelve leaf sprays.","Sternspitzen säumen zwölf Laubwedel."],["Nine jagged sprays climb the leader.","Neun gezackte Wedel steigen am Leittrieb."],["Seven pointed branch fans.","Sieben spitz zulaufende Astfächer."],["Four basal star fans under a single tapered spire.","Vier untere Sternfächer unter einer sich verjüngenden Spitze."]],["Long low branches shorten up the leader into a pyramidal sweetgum with pointed star leaves.","Lange untere Äste verkürzen sich am Leittrieb zu einer pyramidenförmigen Krone mit spitzen Sternblättern."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all basal root-plate K y/1.76 0 0,0,0,490,430 0,500,0,340,310
all stem trunk W y/1.8 0 0,390,0,350,320 20,3650,10,250,230
all leader-a leader-1 K y/1.72 1 20,3540,10,260,230 70,7050,-40,210,190
all leader-b leader-2 W y/1.72 1 70,6940,-40,220,200 20,10560,60,170,150
all leader-c leader-3 K y/1.72 1 20,10420,60,180,160 -60,14070,30,130,120
all leader-d leader-4 W y/1.72 1 -60,13910,30,130,120 20,16900,50,47,45
all apex fol-limb-12 W y/1.5 2 30,15250,250,650,630 50,16300,260,860,780 20,17420,110,440,380 -10,17980,20,33,39
500 spire leader-3 W y/1.55 2 90,6000,-170,2500,2450 200,7860,-250,3570,3140 80,11060,-130,2560,2460 -60,14600,20,1310,1460 0,16920,100,290,350
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    flags=[(1,4.20,5.88,.98,.963,1.04),(2,-3.31,6.63,2.44,.90,1.08),(3,1.27,7.43,-3.75,1.03,.89),(4,1.95,8.33,3.09,.93,.86),(5,-2.85,9.47,-1.27,.91,.92),(6,2.57,10.25,-1.24,.89,.87),(7,-1.10,11.19,2.16,.85,.85),(8,-.71,11.99,-1.88,.82,.83),(9,1.29,12.70,.89,.78,.76),(10,-1.15,13.48,.37,.71,.70),(11,.50,14.20,-.65,.64,.68),(12,.06,15.52,.58,.61,.59)]
    keep={"50":range(1,13),"100":(1,2,3,4,5,6,7,9,11,12),"200":(1,2,3,4,6,8,11),"500":(1,2,3,4)}[s]
    for i,x,y,z,w,d in flags:
        if i not in keep:continue
        a=f"limb-{i}";b=f"limb-{i}-2";f=f"fol-limb-{i}";o=tuple(k.frames[a]["o"]);el=tuple(k.frames[b]["o"])
        k.cone(f"bough-{i}",a,"black",o,el,.19 if i<6 else .135,.095,z=(el[2],el[0],el[1]),material=M[0])
        k.cone(f"fork-{i}",b,"black",el,(x,y+.16,z),.098,.041,z=(z,x,y+.16),material=M[1])
        h={"50":1.12,"100":1.26,"200":1.51,"500":1.64}[s]
        k.loft(f"star-{i}",f,"white" if i%4!=3 else "black","y",[(x,y-.30,z,w*.32,d*.35),(x,y+.21,z,w,d),(x-.03,y+.59,z+.02,w*.65,d*.61),(x-.08,y+h,z+.06,w*.055,d*.06)],e=1.38,z=(z+d,x+w,y+h),material=M[2 if i%4!=3 else 3])
        if s in ("50","100"):
            for j,(sx,sz) in enumerate([(-.63,.18),(.66,-.13),(.15,.64)] if s=="50" else [(-.62,.15),(.64,-.10)]):
                k.loft(f"tooth-{i}-{j}",f,"white","y",[(x+sx*w*.45,y+.23,z+sz*d*.44,.24*w,.23*d),(x+sx*w,y+.49,z+sz*d,.25*w,.23*d),(x+sx*w*1.12,y+.91,z+sz*d*1.09,.024,.027)],e=1.38,z=(z+d+.01,x+w+.01,y+h+.01),material=M[2])
def draw(a,s):
    figure(Kit("sweetgum",a,None),s)
def model(m,s):
    figure(Kit("sweetgum",None,m),s)
