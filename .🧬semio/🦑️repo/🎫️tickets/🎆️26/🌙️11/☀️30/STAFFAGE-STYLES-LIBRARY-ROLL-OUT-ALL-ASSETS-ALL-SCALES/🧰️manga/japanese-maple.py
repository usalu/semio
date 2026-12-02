"""🖋️ Three slender trunks carry low, horizontal maple canopies with sharply pointed leaf clusters."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["maple-bark","maple-leaf-sun","maple-leaf-shade","maple-wood"]
NOTES=text(*["Three slender trunks carry low, horizontal maple canopies with sharply pointed leaf clusters.","Drei schlanke Stämme tragen tiefe waagerechte Kronenetagen mit spitz gelappten Blattgruppen."])
DECISIONS=bilingual_decisions([["Staggered shelves and finely cut leaf fingers.","Gestaffelte Etagen und feine Blattfinger."],["Pointed leaf groups on thin lateral forks.","Spitze Blattgruppen an dünnen Seitengabeln."],["Three light shelves with inked undersides.","Drei helle Etagen mit dunklen Unterseiten."],["A low spreading crown retains its stepped profile.","Die niedrige ausladende Krone behält ihr Stufenprofil."]],["Three slender trunks carry low, horizontal maple canopies with sharply pointed leaf clusters.","Drei schlanke Stämme tragen tiefe waagerechte Kronenetagen mit spitz gelappten Blattgruppen."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot root-plate K y/2 0 0,0,0,180,170 0,270,0,120,110
all central stem-c W y/2 0 0,230,0,120,110 40,1530,-50,81,76 90,2990,-110,48,45
all west stem-w K y/2 0 -30,190,0,89,84 -480,1410,270,59,54 -800,2100,420,32,29
all east stem-e K y/2 0 40,190,0,92,84 650,1560,-200,56,49 930,2250,-310,28,30
all crown fol-top W y/1.82 1 80,3550,-100,730,680 90,3910,-110,1050,1020 80,4240,-110,820,770 40,4500,-130,270,240
500 mid fol-core-up W y/1.88 1 -70,2320,-50,1250,1420 -80,2830,-60,2210,2260 -120,3330,-80,1740,1780 -140,3700,-90,760,830
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    ledges=[("t1w",-1.45,1.80,.29,1.35,2.40,.78),("t1e",1.48,1.94,-.20,1.37,2.49,.78),("t2w",-1.52,2.47,.40,1.21,2.03,.82),("t2e",1.50,2.60,-.32,1.23,1.97,.78),("t3w",-.71,3.22,-.11,1.18,1.62,.75),("t3e",.76,3.33,-.11,1.16,1.55,.72)]
    for i,(tag,x,y,z,rx,rz,h) in enumerate(ledges):
        fol="fol-"+tag
        k.cone("fork-"+tag,tag,"black",k.frames[tag]["o"],(x,y+.10,z),.063,.018,z=0,material=M[3],role="body")
        k.loft("shadow-"+tag,fol,"black","y",[(x,y-.37*h,z,.69*rx,.67*rz),(x,y,z,rx,rz),(x-.03,y+.29*h,z-.03,.70*rx,.75*rz)],e=1.84,z=(z+rz,x+rx,y+.31*h),material=M[2])
        k.loft("leaf-cloud-"+tag,fol,"white","y",[(x-.06,y+.02*h,z-.03,.83*rx,.83*rz),(x-.09,y+.35*h,z-.07,.85*rx,.80*rz),(x-.15,y+.77*h,z-.10,.54*rx,.50*rz),(x-.17,y+h,z-.13,.15*rx,.17*rz)],e=1.76,z=(z+rz+.02,x+rx+.02,y+h+.02),material=M[1])
        marks=((-0.57,.18),(-.21,.53),(.33,.51),(.50,-.29),(-.19,-.50)) if s=="50" else ((-.48,.26),(.36,.40)) if s=="100" else ((.37,.28),) if s=="200" and i%2==0 else ()
        for j,(u,v) in enumerate(marks):
            xx=x+rx*u;zz=z+rz*v
            k.loft(f"tooth-{tag}-{j}",fol,"tone-light" if j==1 else "white","y",[(xx,y+.12*h,zz,.22*rx,.20*rz),(xx,y+.36*h,zz,.36*rx,.30*rz),(xx-.11,y+.69*h,zz-.05,.06*rx,.08*rz)],e=1.39,z=(z+rz+.04,x+rx+.04,y+h+.04),material=M[1])
def draw(a,s):
    figure(Kit("japanese-maple",a,None),s)
def model(m,s):
    figure(Kit("japanese-maple",None,m),s)
