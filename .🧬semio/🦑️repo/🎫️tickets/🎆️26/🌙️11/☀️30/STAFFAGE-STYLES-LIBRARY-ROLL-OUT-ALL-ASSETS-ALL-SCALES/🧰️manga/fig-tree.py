"""🖋️ A squat fig spreads six crooked arms below a wide canopy of palmate leaves."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["fig-tree-bark","fig-tree-wood","fig-tree-leaf-sun","fig-tree-leaf-shade"]
NOTES=text(*["A squat fig spreads six crooked arms below a wide canopy of palmate leaves.","Eine niedrige Feige spreizt sechs krumme Äste unter ihrem breiten Dach aus handförmigen Blättern."])
DECISIONS=bilingual_decisions([["Six elbows, broad palmate fans and light twigs.","Sechs Astknie, breite Blattfächer und helle Zweige."],["Grouped leaf fans on low scaffold branches.","Gruppierte Blattfächer auf tiefen Gerüstästen."],["The irregular broad canopy retains open forks.","Die unregelmäßige Krone lässt Astgabeln offen."],["The outline spreads on a very short bole.","Die Silhouette breitet sich über sehr kurzem Stamm aus."]],["A squat fig spreads six crooked arms below a wide canopy of palmate leaves.","Eine niedrige Feige spreizt sechs krumme Äste unter ihrem breiten Dach aus handförmigen Blättern."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot root-plate K y/2 0 0,0,0,320,300 0,330,0,210,210
all bole trunk W y/2 0 0,290,0,220,210 30,840,20,180,170
all upper fol-upper-2 W y/1.9 2 -900,3980,650,710,670 -1020,4590,700,1120,1040 -1060,5250,640,730,680 -990,5680,590,190,190
50/100/200 bridge fol-upper-1 L y/2 2 1090,3710,-530,710,730 1220,4320,-590,1220,1100 1160,4970,-570,790,780 1010,5400,-470,260,230
500 mantle leader-2 W y/2 2 0,2380,0,1620,1570 -40,3300,-40,2970,2770 -90,4370,-130,2200,2110 -220,5150,-140,860,970
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    lobes=[(1,2.69,2.65,1.01,.99,.96,1.08),(2,1.05,2.62,2.66,1.01,1.01,1.09),(3,-2.14,2.78,1.86,1.23,.99,1.10),(4,-2.80,2.66,-.48,.99,1.04,1.13),(5,-.45,2.69,-2.70,1.12,1.06,1.18),(6,1.84,2.77,-2.09,1.07,1.17,1.09)]
    for i,x,y,z,rx,rz,h in lobes:
        a=f"main-{i}";b=a+"-2";c=a+"-3";bone="fol-"+a
        k.cone("elbow-"+str(i),a,"black",k.frames[a]["o"],k.frames[b]["o"],.113,.079,z=0,material=M[1],role="body")
        if s!="500":k.cone("arm-"+str(i),b,"black",k.frames[b]["o"],k.frames[c]["o"],.079,.041,z=0,material=M[1],role="body")
        k.loft("pad-"+str(i),bone,"black" if i%2==0 or s!="500" else "white","y",[(x,y-.78*h,z,.48*rx,.46*rz),(x,y,z,rx,rz),(x-.07,y+(.33 if s!="500" else .62)*h,z-.09,.78*rx,.76*rz),(x-.13,y+(.52 if s!="500" else 1)*h,z-.12,.31*rx,.29*rz)],e=1.86,z=(z+rz,x+rx,y+h),material=M[3])
        if s!="500":
            k.loft("light-"+str(i),bone,"white","y",[(x-.13,y-.22*h,z-.11,.61*rx,.61*rz),(x-.1,y+.18*h,z-.07,.82*rx,.83*rz),(x-.15,y+.61*h,z-.08,.68*rx,.66*rz),(x-.12,y+h,z-.12,.19*rx,.20*rz)],e=1.85,z=(z+rz+.02,x+rx+.02,y+h+.02),material=M[2])
        if s in ("50","100"):
            mid=f"fol-riser-{i}";xx,yy,zz=k.frames[mid]["o"]
            k.loft("riser-"+str(i),mid,"white","y",[(xx,yy-.60,zz,.52,.53),(xx,yy,zz,.91,.85),(xx-.15,yy+.52,zz-.07,.64,.70),(xx-.23,yy+.85,zz-.12,.17,.24)],e=1.82,z=(zz+1,xx+1,yy+1),material=M[2])
        if s=="50":
            for j,(u,v) in enumerate(((-.43,.27),(.39,.36),(.19,-.48))):
                k.loft(f"finger-{i}-{j}",bone,"tone-light" if j==1 else "white","y",[(x+u*rx,y+.23*h,z+v*rz,.23*rx,.21*rz),(x+u*rx-.03,y+.41*h,z+v*rz,.37*rx,.36*rz),(x+u*rx-.13,y+.72*h,z+v*rz,.07*rx,.09*rz)],e=1.41,z=(z+rz+.04,x+rx+.04,y+h+.04),material=M[2])
def draw(a,s):
    figure(Kit("fig-tree",a,None),s)
def model(m,s):
    figure(Kit("fig-tree",None,m),s)
