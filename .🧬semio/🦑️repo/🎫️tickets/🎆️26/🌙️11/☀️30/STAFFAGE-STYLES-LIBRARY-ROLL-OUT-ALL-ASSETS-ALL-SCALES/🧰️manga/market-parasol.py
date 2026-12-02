"""🖋️ Eight articulated canvas gores open above a crank mast and square ballast base."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=SCALES
M=['concrete', 'aluminium-anodised', 'polyester-canvas']
NOTES=text(*["Eight articulated canvas gores open above a crank mast and square ballast base.","Acht bewegliche Stoffbahnen öffnen sich über einem Kurbelmast mit quadratischem Ballastsockel."])
DECISIONS=bilingual_decisions([["Six pleats in each gore and eight stretchers.","Sechs Falten je Bahn und acht Spreizen."],["Three folds per gore retain the octagon.","Drei Falten je Bahn erhalten das Achteck."],["Each gore follows its rib pair.","Jede Bahn folgt ihrem Rippenpaar."],["Eight facets over the slender mast.","Acht Facetten über dem schlanken Mast."]],["Eight articulated canvas gores open above a crank mast and square ballast base.","Acht bewegliche Stoffbahnen öffnen sich über einem Kurbelmast mit quadratischem Ballastsockel."],["Fine wear marks.","Feine Gebrauchsspuren."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all ballast base W y/12 0 0,0,0,210,210 0,85,0,210,210
all socket base K y/2 1 0,80,0,42,42 0,260,0,38,38
all mast mast W y/2 1 0,250,0,24,24 0,1810,0,24,24
all upper mast-upper W y/2 1 0,1780,0,19,19 0,2352,0,19,19
all finial crown K y/2 1 0,2347,0,36,36 0,2395,0,31,31 0,2462,0,8,8
all runner runner K y/2 1 0,1931,0,36,36 0,1983,0,38,38
50/100 winch mast K y/12 1 34.5,1040,0,22.5,28 34.5,1122,0,22.5,28
50 grip mast W y/12 1 71.5,1013,0,17.5,11 71.5,1031,0,17.5,11
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    for idx,t in enumerate(("right","b","c","d","left","f","g","h")):
        rib="rib-"+t;seq={"50":[(1,85),(2,84),(3,81),(4,81),(5,84),(6,85)],"100":[(1,130),(3,162),(5,171)],"200":[(2,246),(5,246)],"500":[(2,246),(5,246)]}[s]
        for j,width in seq:
            bone=f"pleat-{t}-{j}";length=(1350,1300,1270,1270,1300,1350)[j-1]*.001;w=width*.001
            end=k.W(bone,(length,.002,0))
            k.limb(f"gore-{t}-{j}",bone,"white" if idx not in (2,3) else "tone-light",[(.002,.001,0,.002,.0015),(length*.50,.004,0,.003,w*.50),(length,.001,0,.004,w)],e=9,z=(end[2]+w,end[0]+w,2.371),material=M[2])
        tip=k.W(rib,(1.3676,0,0));k.limb("rib-"+t,rib,"black",[(0,0,0,.007,.007),(1.3676,0,0,.007,.007)],e=2,z=(max(0,tip[2])+.008,max(0,tip[0])+.008,2.353),material=M[1])
        if s!="500":
            bone="stretch-"+t;end=k.W(bone,(.55,0,0));k.limb("brace-"+t,bone,"black",[(0,0,0,.005,.006),(.55,0,0,.005,.006)],e=3,z=(max(0,end[2])+.006,max(0,end[0])+.006,end[1]+.006),material=M[1])
def draw(a,s):
    figure(Kit("market-parasol",a,None),s)
def model(m,s):
    figure(Kit("market-parasol",None,m),s)
