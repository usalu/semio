"""🖋️ A thornless honey locust has four arching arms and airy compound foliage framing gaps around the central leader."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["honey-locust-bark","honey-locust-wood","honey-locust-leaf-sun","honey-locust-leaf-shade"]
NOTES=text(*["A thornless honey locust has four arching arms and airy compound foliage framing gaps around the central leader.","Eine dornenlose Gleditschie hat vier bogige Äste und lockeres Fiederlaub mit Lücken um den Leittrieb."])
DECISIONS=bilingual_decisions([["Open leaf sprays on arching wood.","Offene Blattwedel an gebogenen Ästen."],["Paired sprays terminate the long branches.","Paarige Fiederbüschel schließen lange Äste ab."],["Four widely spaced outer leaf masses.","Vier weit auseinanderliegende äußere Blattmassen."],["Spreading crown above one visible fork.","Ausladende Krone über einer sichtbaren Gabel."]],["A thornless honey locust has four arching arms and airy compound foliage framing gaps around the central leader.","Eine dornenlose Gleditschie hat vier bogige Äste und lockeres Fiederlaub mit Lücken um den Leittrieb."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot root-plate K y/2 0 0,0,0,540,480 0,540,0,320,310
all bole trunk W y/2 0 0,480,0,330,310 20,3100,0,240,230
all leader leader-1 K y/2 0 20,2960,0,240,230 -90,6530,100,160,150
all high leader-2 W y/2 0 -90,6450,100,170,160 -20,10050,-100,100,100
all summit fol-upper-2 W y/1.94 2 -1870,10450,490,1080,1010 -1980,12180,520,1930,1890 -1810,13740,440,1370,1410 -1590,15000,380,260,290
50/100 stroke trunk K y/1.51 0 150,510,120,150,130 140,3060,100,100,90
50/100/200 upper fol-upper-1 L y/1.85 2 2030,9210,-370,890,920 2240,10890,-420,1840,1770 2120,12160,-330,1480,1330 1940,13050,-280,470,540
500 heart leader-3 W y/1.88 2 -40,8750,0,1800,1900 -80,10850,40,3490,3730 -160,12850,30,2470,2620 -350,14200,40,860,920
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    clouds=[(1,4.35,9.31,3.22,1.12,1.48,2.47),(2,-2.14,9.13,4.99,1.49,1.15,2.28),(3,-4.32,9.37,-3.04,1.25,1.47,2.48),(4,1.78,8.98,-4.94,1.51,1.18,2.44)]
    for i,x,y,z,rx,rz,h in clouds:
        a=f"main-{i}";b=a+"-2";c=a+"-3";bone="fol-"+a
        k.cone("arch-"+a,a,"black",k.frames[a]["o"],k.frames[b]["o"],.20,.13,z=0,role="body",material=M[1])
        k.cone("arch-tip-"+a,b,"black",k.frames[b]["o"],(x,y+.05,z),.13,.037,z=0,role="body",material=M[1])
        k.loft("spray-"+a,bone,"black" if i in (2,4) or s!="500" else "white","y",[(x*.88,y-.38*h,z*.90,.44*rx,.46*rz),(x,y,z,rx,rz),(x-.04,y+.30*h,z-.05,.80*rx,.78*rz),(x-.11,y+(.42 if s!="500" else 1)*h,z-.09,.27*rx,.28*rz)],e=1.64,z=(z+rz,x+rx,y+h),material=M[3])
        if s!="500":
            k.loft("leaf-"+a,bone,"white","y",[(x-.13,y-.16*h,z-.12,.53*rx,.58*rz),(x-.11,y+.21*h,z-.09,.84*rx,.85*rz),(x-.15,y+.61*h,z-.12,.65*rx,.68*rz),(x-.11,y+h,z-.09,.18*rx,.22*rz)],e=1.75,z=(z+rz+.02,x+rx+.02,y+h+.02),material=M[2])
            bone=f"fol-riser-{i}";xx,yy,zz=k.frames[bone]["o"]
            k.loft("rising-"+a,bone,"white","y",[(xx,yy-.54,zz,.52,.56),(xx,yy+.58,zz,1.47,1.53),(xx-.17,yy+1.79,zz-.12,1.21,1.14),(xx-.30,yy+2.55,zz-.18,.26,.31)],e=1.78,z=(zz+1.6,xx+1.6,yy+2.6),material=M[2])
        for j,(u,v) in enumerate(((-.43,.30),(.40,.39),(.25,-.42)) if s=="50" else ((-.43,.30),) if s=="100" else ()):
            k.loft(f"pinna-{i}-{j}","fol-"+a,"tone-light" if j==1 else "white","y",[(x+rx*u,y+.18*h,z+rz*v,.22*rx,.20*rz),(x+rx*u,y+.41*h,z+rz*v,.38*rx,.35*rz),(x+rx*u-.10,y+.73*h,z+rz*v,.11*rx,.12*rz)],e=1.48,z=(z+rz+.04,x+rx+.04,y+h+.04),material=M[2])
def draw(a,s):
    figure(Kit("honey-locust",a,None),s)
def model(m,s):
    figure(Kit("honey-locust",None,m),s)
