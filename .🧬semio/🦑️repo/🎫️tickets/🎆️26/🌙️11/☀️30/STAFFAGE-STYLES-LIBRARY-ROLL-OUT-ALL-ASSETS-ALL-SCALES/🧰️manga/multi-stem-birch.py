"""🖋️ Three white birch stems splay out from one stool, each carrying a loose crown and dark lenticels."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["birch-bark","birch-bark-base","birch-leaf","birch-wood"]
NOTES=text(*["Three white birch stems splay out from one stool, each carrying a loose crown and dark lenticels.","Drei helle Birkenstämme fächern sich aus einer Basis auf und tragen lockere Kronen und dunkle Lenticellen."])
DECISIONS=bilingual_decisions([["Paper bark, transverse dark marks and trailing leaves.","Papierartige Rinde, dunkle Querstriche und hängende Blätter."],["Three white stems remain separate under the canopy.","Drei helle Stämme bleiben unter der Krone getrennt."],["Broad canopy clumps and short bark bands.","Breite Kronengruppen und kurze Rindenbänder."],["Three white poles fan beneath a light crown.","Drei helle Stämme fächern unter einer lichten Krone auf."]],["Three white birch stems splay out from one stool, each carrying a loose crown and dark lenticels.","Drei helle Birkenstämme fächern sich aus einer Basis auf und tragen lockere Kronen und dunkle Lenticellen."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all stool root-plate K y/2 1 0,-6,0,400,340 -10,190,10,320,280 0,390,10,210,230
all summit fol-c-top W y/1.94 2 -300,10060,1310,770,880 -350,11060,1400,1370,1480 -420,12120,1330,1050,1060 -450,13020,1250,250,300
500 core fol-c-a W y/1.9 2 -440,6350,200,1320,1610 -250,8350,170,3550,2630 -240,10480,290,2670,2210 -350,11930,440,1190,1300
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    poles=[("l",(-.11,.29,-.07),(-1.32,5.15,-.49),(-1.79,9.78,-.82)),("c",(0,.29,.13),(-.10,5.80,.85),(-.35,10.76,1.4)),("r",(.11,.29,-.06),(1.49,5.11,-.44),(1.96,9.74,-.74))]
    for tag,a,b,c in poles:
        for i,(start,end,r0,r1) in enumerate(((a,b,.172,.111),(b,c,.114,.052)),1):
            bone=f"stem-{tag}-{i}"
            k.loft(bone,bone,"white","y",[(*start,r0,r0*.92),(*end,r1,r1*.93)],e=2,z=(max(start[2],end[2])+r0,max(start[0],end[0])+r0,end[1]),material=M[0])
            bands=(.07,.15,.24,.34,.51,.63,.74,.89) if s=="50" else (.14,.33,.62,.86) if s=="100" else (.21,.62) if s=="200" else (.27,)
            for j,u in enumerate(bands):
                x,y,z=[v+(w-v)*u for v,w in zip(start,end)];r=r0+(r1-r0)*u
                k.loft(f"mark-{tag}-{i}-{j}",bone,"black","y",[(x+.024,y,z+r*.32,r*.77,r*.67),(x+.019,y+.047,z+r*.36,r*.62,r*.63)],e=1.57,z=(z+r+.02,x+r+.02,y+.05),material=M[0],role="texture")
    sprays=[("l-a",-3.31,8.51,-1.03,1.29,1.45,1.79),("l-b",-2.74,5.44,.08,1.27,1.33,1.84),("c-a",-1.92,8.92,1.42,1.42,1.64,1.91),("c-b",1.33,10.62,1.52,1.36,1.91,1.78),("r-a",3.42,8.47,-.15,1.18,1.56,1.81),("r-b",2.80,5.53,-.90,1.34,1.49,1.84),("l-top",-1.78,10.17,-.87,1.43,2.49,1.89),("r-top",1.94,10.23,-.76,1.43,1.74,1.98)]
    for i,(tag,x,y,z,w,d,h) in enumerate(sprays):
        b="fol-"+tag
        if not tag.endswith("top"):
            arm="br-"+tag;k.cone("twig-"+tag,arm,"black",k.frames[arm]["o"],(x,y+.10,z),.084,.03,z=0,material=M[3],role="body")
        k.loft("pendant-"+tag,b,"black" if i%3==1 else "white","y",[(x+.10,y-.76*h,z+.03,.23*w,.30*d),(x,y,z,w,d),(x-.05,y+.62*h,z-.06,.82*w,.79*d),(x-.12,y+h,z-.12,.23*w,.24*d)],e=1.83,z=(z+d,x+w,y+h),material=M[2])
        for j,(u,v) in enumerate(((-.48,.25),(.32,.44),(.35,-.34)) if s=="50" else ((-.43,.31),(.36,.40)) if s=="100" else ((-.41,.27),) if s=="200" and i%2==0 else ()):
            xx=x+w*u;zz=z+d*v
            k.loft(f"catkin-{tag}-{j}",b,"white","y",[(xx,y-.24*h,zz,.13*w,.14*d),(xx,y+.10*h,zz,.39*w,.38*d),(xx-.06,y+.48*h,zz-.05,.32*w,.29*d),(xx-.08,y+.70*h,zz-.07,.09*w,.11*d)],e=1.71,z=(z+d+.02,x+w+.02,y+h+.02),material=M[2])
def draw(a,s):
    figure(Kit("multi-stem-birch",a,None),s)
def model(m,s):
    figure(Kit("multi-stem-birch",None,m),s)
