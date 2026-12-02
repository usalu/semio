"""🖋️ Three sunflowers carry dark discs enclosed by pale ray petals above a spiral of heart leaves."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["sunflower-leaf","sunflower-stem","sunflower-ray","sunflower-disc","sunflower-soil"]
NOTES=text(*["Three sunflowers carry dark discs enclosed by pale ray petals above a spiral of heart leaves.","Drei Sonnenblumen tragen dunkle Scheiben im Kranz heller Zungenblüten über spiraligen Herzblättern."])
DECISIONS=bilingual_decisions([["Sixteen rays around densely inked seed discs.","Sechzehn Zungenblüten um dicht geschwärzte Samenscheiben."],["Twelve rays with staggered leaf stems.","Zwölf Strahlen mit versetzten Blattstielen."],["Eight pale rays per disc.","Acht helle Strahlen je Scheibe."],["Six ray points with broad heart leaves.","Sechs Strahlenspitzen mit breiten Herzblättern."]],["Three sunflowers carry dark discs enclosed by pale ray petals above a spiral of heart leaves.","Drei Sonnenblumen tragen dunkle Scheiben im Kranz heller Zungenblüten über spiraligen Herzblättern."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all hill root-plate K y/2 4 -12,3,0,320,320 -12,43,0,280,270 0,76,0,160,150
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    import math
    plants=[(1,.12,.16,.16,1.31,.20,.20,2.315,.22,.165),(2,-.16,-.04,-.22,1.21,-.07,-.27,2.15,-.09,.157),(3,.07,-.22,.09,1.14,-.27,.10,2.03,-.30,.149)]
    steps={"50":16,"100":12,"200":8,"500":6}[s]
    leaves=[(.26,-.32,-.12),(.32,.33,.13),(.39,.01,.365),(.46,-.08,-.28),(.53,.37,.11),(.60,-.37,.06),(.67,.07,.29),(.75,.11,-.26),(.82,-.24,-.05),(.89,.18,.11)]
    for i,bx,bz,mx,my,mz,x,y,z,ray in plants:
        a=f"stem-{i}a";b=f"stem-{i}b";head=f"head-{i}"
        k.cone(f"shaft-{i}",a,"black",(bx,.061,bz),(mx,my,mz),.025,.018,z=(mz,mx,my),material=M[1])
        k.cone(f"neck-{i}",b,"black",(mx,my,mz),(x,y,z),.018,.012,z=(z,x,y),material=M[1])
        for j in range(steps):
            angle=2*math.pi*j/steps;dx=math.cos(angle)*ray;dy=math.sin(angle)*ray
            k.cone(f"ray-{i}-{j}",head,"white",(x+.53*dx,y+.53*dy,z+.007),(x+dx,y+dy,z-.020+.18*dy),.036 if s=="50" else .042,.003,z=(z+.04,x+ray,y+ray),material=M[2],role="body")
        k.loft(f"disc-{i}",head,"black","z",[(x,y,z-.036,ray*.46,ray*.45),(x,y,z-.01,ray*.64,ray*.64),(x,y-.006,z+.035,ray*.59,ray*.58),(x,y-.009,z+.051,ray*.38,ray*.38)],e=1.94,z=(z+.06,x+ray+.01,y+ray+.01),material=M[3])
        for j,(t,dx,dz) in enumerate(leaves):
            if s=="500" and j not in (0,1,2,3,4,5):continue
            if s=="200" and j in (7,9):continue
            cx=bx+(x-bx)*t;cy=y*t;cz=bz+(z-bz)*t
            tx=cx+dx;tz=cz+dz
            if i==2 and j==5:tx=-.596
            if i==1 and j==4:tx=.570
            if i==1 and j==2:tz=.565
            if i==3 and j==3:tz=-.567
            k.cone(f"petiole-{i}-{j}",a if t<.55 else b,"black",(cx,cy,cz),(cx+.40*(tx-cx),cy+.10,cz+.40*(tz-cz)),.012,.007,z=(max(cz,tz),max(cx,tx),cy+.11),material=M[1])
            line=[(cx+.38*(tx-cx),cy+.095,cz+.38*(tz-cz),.015,.014),(cx+.57*(tx-cx),cy+.12,cz+.57*(tz-cz),.063,.068),(cx+.76*(tx-cx),cy+.057,cz+.76*(tz-cz),.047,.048),(tx,cy-.025,tz,.003,.003)]
            axis="x" if abs(tx-cx)>abs(tz-cz) else "z";idx=0 if axis=="x" else 2
            k.loft(f"blade-{i}-{j}",a if t<.55 else b,"white" if j%3 else "black",axis,sorted(line,key=lambda v:v[idx]),e=1.52,z=(max(cz,tz)+.05,max(cx,tx)+.05,cy+.14),material=M[0])
def draw(a,s):
    figure(Kit("sunflower",a,None),s)
def model(m,s):
    figure(Kit("sunflower",None,m),s)
