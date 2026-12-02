"""🖋️ Flower trusses rise above leathery spreading leaf whorls on a many-stemmed shrub."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["rhododendron-bark","rhododendron-wood","rhododendron-leaf-sun","rhododendron-leaf-shade","rhododendron-flower"]
NOTES=text(*["Flower trusses rise above leathery spreading leaf whorls on a many-stemmed shrub.","Blütendolden stehen über ledrigen Blattquirlen eines mehrstämmigen Strauchs."])
DECISIONS=bilingual_decisions([["Open corollas and pointed leaves on eight trusses.","Offene Blütenkelche und spitze Blätter an acht Dolden."],["Paired flower cups and leaf rosettes.","Blütenkelchpaare und Blattrosetten."],["Broad terminal flower bunches.","Breite endständige Blütengruppen."],["Four flower cushions above a continuous leafy skirt.","Vier Blütenpolster über einem geschlossenen Laubsaum."]],["Flower trusses rise above leathery spreading leaf whorls on a many-stemmed shrub.","Blütendolden stehen über ledrigen Blattquirlen eines mehrstämmigen Strauchs."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all stem root-plate K y/2 0 0,0,0,160,120 0,260,20,100,80 40,720,30,80,70
all core f-core K y/1.82 3 0,290,0,420,380 60,910,50,1300,1220 30,1670,20,1510,1450 80,2130,50,930,910
all summit f-s0-top W y/1.8 4 90,2280,60,330,310 140,2760,100,450,430 130,2980,110,270,250 130,3075,120,64,69
500 skirt f-core W y/1.9 2 20,540,0,950,940 -10,1390,10,1670,1640 40,2170,30,1430,1400 90,2640,60,810,770
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    heads=[(1,.88,2.12,.51),(2,.25,2.18,.95),(3,-.60,2.10,.85),(4,-.98,2.16,.17),(5,-.89,2.08,-.52),(6,-.26,2.15,-.96),(7,.51,2.11,-.88),(8,.97,2.17,-.26)]
    petals={"50":[(-.17,.04,-.05),(.12,.06,-.13),(.15,.08,.12),(-.08,.12,.16),(0,.22,0)],"100":[(-.12,.04,.02),(.12,.08,.03),(0,.19,-.06)],"200":[(0,.09,0)],"500":[(0,.06,0)]}[s]
    for i,x,y,z in heads:
        if s=="500" and i not in (2,4,6,8):continue
        b=f"f-s{i}-top";m=f"f-s{i}-mid"
        k.cone(f"stem-{i}",f"s{i}-a","black",(.07*x,.07,.07*z),(.78*x,1.74,.78*z),.07,.034,z=(z*.8,x*.8,1.74),material=M[0])
        width={"50":.72,"100":.72,"200":.73,"500":.71}[s]
        k.loft(f"leaves-{i}",m,"white","y",[(x*.92,.78,z*.92,width*.38,width*.43),(x,1.46,z,width,width),(x*.99,1.92,z*.99,width*.79,width*.80),(x,2.25,z,width*.21,width*.20)],e=1.5,z=(z+width,x+width,2.25),material=M[2])
        for j,(xx,yy,zz) in enumerate(petals):
            r={"50":.17,"100":.22,"200":.36,"500":.39}[s];cx=x+xx;cy=y+yy;cz=z+zz
            k.loft(f"cup-{i}-{j}",b,"white","y",[(cx,cy,cz,r*.28,r*.27),(cx,cy+.19,cz,r,r*.94),(cx+.01,cy+.28,cz-.01,r*.91,r*.84),(cx+.014,cy+.31,cz-.015,r*.46,r*.42)],e=1.57,z=(z+width+.01*j,x+width+.01*j,cy+.31),material=M[4])
            if s=="50":
                k.loft(f"throat-{i}-{j}",b,"black","y",[(cx,cy+.295,cz,r*.34,r*.30),(cx,cy+.32,cz,r*.23,r*.20)],e=1.6,z=(z+width+.05,x+width+.05,cy+.32),material=M[4])
def draw(a,s):
    figure(Kit("rhododendron",a,None),s)
def model(m,s):
    figure(Kit("rhododendron",None,m),s)
