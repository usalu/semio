"""🖋️ Five ascending limbs open into an umbrella of pale Japanese cherry blossoms."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["cherry-bark","cherry-bark-young","cherry-leaf-sun","cherry-leaf-shade","cherry-blossom","cherry-wood"]
NOTES=text(*["Five ascending limbs open into an umbrella of pale Japanese cherry blossoms.","Fünf aufsteigende Äste öffnen sich zu einem Schirm aus hellen Kirschblüten."])
DECISIONS=bilingual_decisions([["Blossom clusters and horizontal bark marks.","Blütenbüschel und waagerechte Rindenstriche."],["Small flower lobes interrupt the umbrella edge.","Kleine Blütenlappen gliedern die Schirmkante."],["Broad pale pads on black scaffold limbs.","Breite helle Polster auf dunklen Gerüstästen."],["An open fork under a wide blossom canopy.","Offene Gabel unter breitem Blütendach."]],["Five ascending limbs open into an umbrella of pale Japanese cherry blossoms.","Fünf aufsteigende Äste öffnen sich zu einem Schirm aus hellen Kirschblüten."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot root-plate K y/2 0 0,0,0,330,310 10,380,0,220,210
all stem trunk W y/2 0 10,340,0,230,210 20,1960,10,180,170
50/100 scar trunk K y/1.53 0 110,370,90,110,100 120,1910,80,80,80
all back fol-core K y/1.9 3 390,4760,200,1030,1130 410,5630,180,2500,2540 360,6340,160,2200,2080
all top fol-top W y/2.1 4 560,6230,230,950,970 620,6970,250,1780,1670 600,7630,220,1240,1150 520,8070,200,430,450
500 umb fol-core W y/2 4 270,4900,120,1790,1690 240,5830,70,3540,3470 210,6700,50,3160,3060 240,7460,60,1850,1870
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    elbows=[(1,2.92,5.89,.90,1.38,1.19,1.15),(2,.57,6.04,2.70,1.24,1.31,1.18),(3,-2.62,5.84,.77,1.12,1.35,1.14),(4,-2.18,5.92,-1.84,1.24,1.31,1.18),(5,1.60,6.03,-2.49,1.28,1.38,1.21)]
    for i,x,y,z,rx,rz,h in elbows:
        a=f"sc-{i}a";b=f"sc-{i}b";fol=f"fol-{i}"
        k.cone("fork-"+str(i),a,"black",k.frames[a]["o"],k.frames[b]["o"],.15,.095,z=0,material=M[5],role="body")
        k.cone("arm-"+str(i),b,"black",k.frames[b]["o"],(x,y+.12,z),.095,.035,z=0,material=M[5],role="body")
        k.loft("bloom-"+str(i),fol,"white" if i%2 else "black","y",[(x,y-.62*h,z,.45*rx,.45*rz),(x,y,z,rx,rz),(x-.07,y+.61*h,z-.05,.83*rx,.83*rz),(x-.14,y+h,z-.08,.31*rx,.33*rz)],e=1.86,z=(z+rz,x+rx,y+h),material=M[4])
        if s=="500":continue
        for j,(u,v) in enumerate(((-.48,.21),(-.10,.51),(.36,.40),(.48,-.17),(.14,-.46)) if s=="50" else ((-.44,.27),(.34,.43),(.19,-.45)) if s=="100" else ((-.39,.28),)):
            xx=x+rx*u;zz=z+rz*v
            k.loft(f"petal-{i}-{j}",fol,"white","y",[(xx,y+.01*h,zz,.34*rx,.34*rz),(xx,y+.36*h,zz,.50*rx,.49*rz),(xx-.04,y+.76*h,zz-.025,.36*rx,.35*rz),(xx-.07,y+.86*h,zz-.036,.14*rx,.13*rz)],e=1.79,z=(z+rz+.03,x+rx+.03,y+h+.03),material=M[4])
    if s=="50":
        for j,yy in enumerate((.57,.79,1.03,1.31,1.67)):
            k.loft("lenticel-"+str(j),"trunk","black","y",[(.025,yy,.17,.085,.011),(.051,yy+.018,.17,.058,.009)],e=1.38,z=.25,material=M[0],role="texture")
def draw(a,s):
    figure(Kit("japanese-cherry",a,None),s)
def model(m,s):
    figure(Kit("japanese-cherry",None,m),s)
