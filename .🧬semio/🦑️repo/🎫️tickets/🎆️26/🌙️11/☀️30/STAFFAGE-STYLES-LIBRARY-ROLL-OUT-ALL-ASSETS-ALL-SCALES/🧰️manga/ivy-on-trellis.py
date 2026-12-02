"""🖋️ Four climbing ivy stems thread a timber trellis, with pointed leaves projecting beyond the frame."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["ivy-leaf","ivy-stem","timber-c24","steel-s235"]
NOTES=text(*["Four climbing ivy stems thread a timber trellis, with pointed leaves projecting beyond the frame.","Vier kletternde Efeutriebe durchziehen ein Holzspalier; spitze Blätter ragen über den Rahmen."])
DECISIONS=bilingual_decisions([["Open lattice, angled shoots and cut leaf tips.","Offenes Gitter, schräge Triebe und gekerbte Blattspitzen."],["Grouped leaves leave windows in the trellis.","Blattgruppen lassen Fenster im Gitter."],["A few dark climbing stems cross the upright slats.","Einige dunkle Klettertriebe queren die aufrechten Latten."],["Frame and four rising ivy masses.","Rahmen und vier aufsteigende Efeumassen."]],["Four climbing ivy stems thread a timber trellis, with pointed leaves projecting beyond the frame.","Vier kletternde Efeutriebe durchziehen ein Holzspalier; spitze Blätter ragen über den Rahmen."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all left post-l W y/8 2 -900,0,0,50,52 -900,2100,0,50,52
all right post-r W y/8 2 900,0,0,50,52 900,2100,0,50,52
all rail panel K x/8 2 -910,400,-28,27,20 910,400,-28,27,20
all lintel panel K x/8 2 -910,1980,-28,35,20 910,1980,-28,35,20
50/100 middle panel W x/8 2 -910,1160,-27,23,20 910,1160,-27,23,20
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    vines=[(-.62,-.69,-.61,1.99),(-.20,-.26,-.12,1.84),(.22,.31,.16,1.90),(.64,.58,.67,2.04)]
    for j,(x,xx,tip,h) in enumerate(vines,1):
        bone=f"stem-{j}";k.loft("vine-"+str(j),bone,"black","y",[(x,0,.037,.023,.021),(xx,.63,.055,.017,.016),(x+.07,1.17,.064,.013,.012),(tip,h,.071,.008,.008)],e=1.77,z=(.08,x+.1,h),material=M[1])
        for tier,yy,dx in (("lo",.77,-.03),("hi",1.48,.03)):
            b=f"fol-{j}-{tier}";w=.244 if tier=="lo" else .25;cx=x+dx
            k.loft("spray-"+b,b,"black" if (tier=="lo" and j%2) else "white","y",[(cx-.07,yy-.24,.02,w*.27,.038),(cx,yy,-.015 if j%2==0 else .015,w,.109),(cx+.06,yy+.23,.015,w*.80,.101),(cx+.08,yy+.43,.022,w*.24,.039)],e=1.55,z=(.126,cx+w,yy+.43),material=M[0])
            spots=((-0.15,-.10),(.06,-.02),(.15,.16),(-.07,.20),(.08,.30)) if s=="50" else ((-.14,-.07),(.13,.16),(-.06,.22)) if s=="100" else ((.12,.13),) if s=="200" else ()
            for jx,(u,v) in enumerate(spots):
                ax=cx+u;ay=yy+v
                k.loft(f"leaf-{b}-{jx}",b,"tone-light" if jx==1 else "white","y",[(ax,ay-.085,.087,.009,.012),(ax,ay-.018,.091,.085,.025),(ax+.013,ay+.036,.080,.072,.034),(ax+.033,ay+.079,.065,.016,.018)],e=1.42,z=(.14,ax+.10,ay+.09),material=M[0])
    if s!="500":
        for j,(x0,y0,x1,y1) in enumerate(((-.85,.40,.73,1.98),(-.85,.80,.33,1.98),(-.85,1.20,-.07,1.98),(-.45,.40,.86,1.71),(-.05,.40,.86,1.31),(-.85,1.98,.73,.40),(-.85,1.58,.33,.40),(-.45,1.98,.86,.67),(-.05,1.98,.86,1.07))):
            k.cone("lattice-"+str(j),"panel","white",(x0,y0,-.055),(x1,y1,-.055),.016,.016,z=(-.04,-.04,y1),role="body",material=M[2])
def draw(a,s):
    figure(Kit("ivy-on-trellis",a,None),s)
def model(m,s):
    figure(Kit("ivy-on-trellis",None,m),s)
