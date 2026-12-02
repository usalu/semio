"""🖋️ A narrow upright ginkgo lifts bifid fan-shaped foliage on ascending spurs."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["ginkgo-bark","ginkgo-wood","ginkgo-leaf-sun","ginkgo-leaf-shade"]
NOTES=text(*["A narrow upright ginkgo lifts bifid fan-shaped foliage on ascending spurs.","Ein schmal aufrechter Ginkgo trägt zweigeteilte Blattfächer an aufstrebenden Kurztrieben."])
DECISIONS=bilingual_decisions([["Individual cleft fans and spur shoots.","Einzelne gespaltene Fächer und Kurztriebe."],["Grouped upright fans around the leader.","Aufrechte Fächergruppen um den Leittrieb."],["Few broad fans define the pyramidal habit.","Wenige breite Fächer prägen die Pyramidenform."],["Stepped sides rise to one narrow crest.","Gestufte Seiten steigen zu einer schmalen Spitze."]],["A narrow upright ginkgo lifts bifid fan-shaped foliage on ascending spurs.","Ein schmal aufrechter Ginkgo trägt zweigeteilte Blattfächer an aufstrebenden Kurztrieben."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot root-plate K y/2 0 0,0,0,420,390 10,470,0,290,260
all trunk trunk W y/2 0 10,430,0,290,270 20,3250,-10,220,210
all stem leader-1 K y/2 0 20,3170,-10,220,210 100,6040,-60,170,160
all mid leader-2 W y/2 0 100,5970,-60,170,160 60,9050,70,130,120
all high leader-3 K y/2 0 60,8960,70,130,120 -80,12050,50,80,80
all crest leader-4 W y/1.76 2 -80,11860,50,190,250 -130,12950,50,810,760 -90,14180,30,620,650 -40,14900,10,90,120
50/100 score trunk K y/1.6 0 140,460,120,120,120 140,3210,90,85,90
500 core leader-2 L y/1.8 2 120,5140,-320,810,1010 180,7360,-310,2880,2760 100,9850,-230,2150,2090 -80,12250,-100,910,920
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    fans=[(1,3.12,5.32,1.32,1.045,.92,1.80),(2,-2.61,6.01,1.60,.92,.99,1.69),(3,-.27,6.79,-2.82,1.00,.98,1.65),(4,.88,7.72,2.34,1.05,.93,1.74),(5,-1.80,8.52,-1.04,.98,1.02,1.51),(6,1.43,9.22,-1.28,.97,.94,1.53),(7,-.59,10.11,1.39,.83,.88,1.42),(8,1.09,11.17,.44,.76,.80,1.31),(9,-.47,12.15,-.66,.72,.72,1.22)]
    for i,x,y,z,rx,rz,h in fans:
        tag=f"limb-{i}";bone="fol-"+tag
        if s=="500" and i in (5,6,7,8):continue
        k.cone("spur-"+str(i),tag,"black",k.frames[tag]["o"],(x,y+.10,z),.12,.038,z=0,material=M[1],role="body")
        k.loft("fan-"+str(i),bone,"black" if i in (2,3,7) else "white","y",[(x*.79,y-.53,z*.80,.13*rx,.18*rz),(x,y+.38*h,z,rx,rz),(x-.07,y+.80*h,z-.05,.89*rx,.84*rz),(x-.13,y+h,z-.08,.49*rx,.43*rz)],e=1.65,z=(z+rz,x+rx,y+h),material=M[2])
        if s=="500":continue
        k.loft("split-"+str(i),bone,"white" if i in (2,3,7) else "tone-light","y",[(x-.13,y+.09*h,z-.03,.17*rx,.17*rz),(x-.25*rx,y+.52*h,z+.03,.61*rx,.68*rz),(x-.28*rx,y+.88*h,z+.05,.45*rx,.49*rz),(x-.39*rx,y+h*1.03,z+.04,.20*rx,.23*rz)],e=1.62,z=(z+rz+.02,x+rx+.02,y+h+.02),material=M[3])
        if s in ("50","100"):
            for j,u in enumerate((-.54,.08,.53) if s=="50" else (-.48,.46)):
                k.loft(f"fanlet-{i}-{j}",bone,"white","y",[(x+u*.44*rx,y+.33*h,z+.15*rz,.09*rx,.08*rz),(x+u*rx,y+.72*h,z+.25*rz,.34*rx,.30*rz),(x+u*rx-.05,y+.94*h,z+.22*rz,.23*rx,.19*rz)],e=1.61,z=(z+rz+.04,x+rx+.04,y+h+.04),material=M[2])
def draw(a,s):
    figure(Kit("ginkgo",a,None),s)
def model(m,s):
    figure(Kit("ginkgo",None,m),s)
