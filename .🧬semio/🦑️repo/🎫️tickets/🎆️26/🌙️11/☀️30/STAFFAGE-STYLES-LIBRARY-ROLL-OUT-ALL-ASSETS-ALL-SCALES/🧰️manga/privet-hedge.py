"""🖋️ A long clipped privet wall rises above eight short woody stems."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["privet-bark","privet-leaf","privet-wood","bark-mulch"]
NOTES=text(*["A long clipped privet wall rises above eight short woody stems.","Eine lange geschnittene Ligusterwand steht über acht kurzen Holzstämmen."])
DECISIONS=bilingual_decisions([["Staggered clips and dark leaf nicks break the flat face.","Gestaffelte Schnitte und dunkle Blattscharten gliedern die Front."],["Four overlapping clipped panels.","Vier überlappende Schnittflächen."],["Two large clipped foliage panels.","Zwei große geschnittene Laubfelder."],["Single prismatic clipped hedge.","Ein einziger prismatischer Heckenkörper."]],["A long clipped privet wall rises above eight short woody stems.","Eine lange geschnittene Ligusterwand steht über acht kurzen Holzstämmen."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all ground root-plate K y/12 3 0,0,0,1990,290 0,44,0,2000,300
all underside block-4 K y/12 1 0,190,0,1910,280 0,320,0,1990,375 0,560,0,1970,360
500 wall block-4 W y/14 1 0,350,0,1975,369 0,1850,0,2000,375 0,1990,0,1960,340
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    panels={"50":[(1,-1.75,.249,1.974),(2,-1.25,.253,1.994),(3,-.75,.251,1.979),(4,-.25,.256,2),(5,.25,.251,1.976),(6,.75,.256,1.989),(7,1.25,.256,1.972),(8,1.75,.248,1.993)],"100":[(1,-1.5,.498,1.988),(3,-.5,.503,2),(5,.5,.505,1.981),(7,1.5,.499,1.995)],"200":[(3,-1,1,1.985),(6,1,1,2)],"500":[]}
    for i,x,w,h in panels[s]:
        b=f"block-{i}"
        k.loft(f"trim-{i}",b,"white","y",[(x,.35,0,w,.37),(x,.59,0,w,.375),(x,h-.06,0,w,.357),(x,h,0,w*.96,.34)],e=12,z=(.376,x+w,h),material=M[1])
        if s in ("50","100"):
            for j in range(5 if s=="50" else 3):
                xx=x+w*(.28 if j%2 else -.38);yy=.55+j*.24+.05*(i%3)
                k.loft(f"nick-{i}-{j}",b,"black","x",[(xx-.058,yy+.035,.374,.004,.004),(xx,yy,.375,.017,.007),(xx+.061,yy+.041,.374,.003,.003)],e=1.4,z=(.39,x+w+.01,h+.01),material=M[1])
    for i in range(1,9):
        x=-2+(i-.5)*.5
        k.cone(f"trunk-{i}",f"stem-{i}","black",(x,.035,0),(x+.013,.29,0),.035,.023,z=(.04,x+.04,.29),material=M[0])
def draw(a,s):
    figure(Kit("privet-hedge",a,None),s)
def model(m,s):
    figure(Kit("privet-hedge",None,m),s)
