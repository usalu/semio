"""🖋️ Six knuckled pollard heads support upright leafy switches above a long patchy bole."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["plane-bark","plane-bark-scarred","plane-twig","plane-leaf-sun","plane-leaf-shade","plane-wood"]
NOTES=text(*["Six knuckled pollard heads support upright leafy switches above a long patchy bole.","Sechs knorrige Kopfäste tragen aufrechte belaubte Ruten über einem langen gefleckten Stamm."])
DECISIONS=bilingual_decisions([["Bark patches, old pruning knobs and fresh shoots.","Rindenflecken, Schnittköpfe und frische Ruten."],["Bright cut heads separate the upright shoots.","Helle Schnittköpfe trennen die aufrechten Ruten."],["Fewer joined leaf tufts expose the pollard head.","Wenige verbundene Blattschöpfe lassen den Kopf frei."],["A broad head and short fan of leafy switches.","Ein breiter Kopf und kurzer Fächer belaubter Ruten."]],["Six knuckled pollard heads support upright leafy switches above a long patchy bole.","Sechs knorrige Kopfäste tragen aufrechte belaubte Ruten über einem langen gefleckten Stamm."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot root-plate K y/2 0 0,0,0,490,420 0,490,0,280,260
all bole trunk W y/2 0 0,430,0,285,266 -30,1900,0,240,225 0,3550,0,270,250
all crown-head head K y/1.82 1 0,3450,0,240,250 10,3790,0,390,370 30,4140,0,360,330 0,4340,10,230,220
50/100 scar trunk K y/1.55 1 130,590,120,100,80 180,950,140,70,70 140,1270,140,40,50
50 mark trunk L y/1.60 1 -90,1730,180,80,40 -110,2060,160,120,70 -80,2250,170,45,45
500 core s-ca W y/1.92 3 10,5250,50,790,800 70,6690,60,2060,2100 70,7710,40,1620,1640 130,8480,60,370,310
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    heads=[("e",1.94,6.94,-.35,1.05,1.09,1.23),("ne",.63,7.03,1.65,1.13,1.01,1.29),("nw",-1.27,6.98,1.53,1.04,1.13,1.18),("w",-1.64,6.91,-.36,1.04,1.17,1.29),("s",-.06,7.08,-1.80,1.18,1.14,1.21),("c",.15,7.49,.12,1.05,1.08,1.16)]
    for i,(tag,x,y,z,w,d,h) in enumerate(heads):
        a="s-"+tag+"a";b="s-"+tag+"b";arm="k-"+tag;knob=k.frames[a]["o"];elbow=k.frames[b]["o"]
        k.cone("knuckle-"+tag,arm,"black",k.frames[arm]["o"],knob,.20,.14,z=0,material=M[5],role="body")
        xx,yy,zz=knob;k.loft("cut-"+tag,arm,"white","y",[(xx,yy-.20,zz,.135,.14),(xx,yy-.035,zz,.235,.20),(xx+.03,yy+.15,zz,.18,.17),(xx+.025,yy+.21,zz,.107,.099)],e=1.77,z=(zz+.24,xx+.24,yy+.22),material=M[1])
        k.cone("switch-"+tag,a,"black",knob,elbow,.072,.041,z=0,material=M[2],role="body")
        k.loft("tuft-"+tag,b,"black" if i%3==0 else "white","y",[(x*.84,y-.76*h,z*.82,.42*w,.40*d),(x,y,z,w,d),(x-.04,y+.57*h,z-.05,.82*w,.80*d),(x-.05,y+h,z-.08,.18*w,.21*d)],e=1.89,z=(z+d,x+w,y+h),material=M[3])
        if s!="500":
            k.loft("side-"+tag,b,"white","y",[(x-.13,y-.30*h,z-.11,.47*w,.47*d),(x-.16,y+.14*h,z-.14,.75*w,.72*d),(x-.15,y+.62*h,z-.09,.52*w,.54*d),(x-.09,y+.90*h,z-.07,.14*w,.18*d)],e=1.65,z=(z+d+.02,x+w+.02,y+h+.01),material=M[3])
        for j,(u,v) in enumerate(((-.48,.20),(.29,.42),(.35,-.34)) if s=="50" else ((-.43,.26),) if s=="100" else ()):
            k.loft(f"shoot-{tag}-{j}",b,"white","y",[(x+u*w,y+.05*h,z+v*d,.22*w,.24*d),(x+u*w,y+.4*h,z+v*d,.40*w,.35*d),(x+u*w-.07,y+.80*h,z+v*d,.10*w,.13*d)],e=1.55,z=(z+d+.04,x+w+.04,y+h+.04),material=M[3])
def draw(a,s):
    figure(Kit("london-plane-pollarded",a,None),s)
def model(m,s):
    figure(Kit("london-plane-pollarded",None,m),s)
