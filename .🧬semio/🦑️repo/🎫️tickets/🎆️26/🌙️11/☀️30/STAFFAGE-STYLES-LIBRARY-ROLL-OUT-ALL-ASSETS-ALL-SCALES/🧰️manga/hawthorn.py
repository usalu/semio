"""🖋️ A low, gnarled hawthorn opens into seven angled limbs below a compact, rough-edged crown."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["hawthorn-bark","hawthorn-bark-young","hawthorn-leaf-sun","hawthorn-leaf-shade","hawthorn-wood"]
NOTES=text(*["A low, gnarled hawthorn opens into seven angled limbs below a compact, rough-edged crown.","Ein niedriger knorriger Weißdorn verzweigt sich in sieben abgewinkelte Äste unter einer gedrungenen rauen Krone."])
DECISIONS=bilingual_decisions([["Kinked wood and irregular coronets of foliage.","Geknicktes Holz und unregelmäßige Laubkränze."],["Cropped scallops on a broad crown.","Stumpfe Kerben an der breiten Krone."],["The irregular forks stay visible.","Die unregelmäßigen Gabeln bleiben sichtbar."],["A broad dark skirt and white crown.","Ein breiter dunkler Saum und eine helle Krone."]],["A low, gnarled hawthorn opens into seven angled limbs below a compact, rough-edged crown.","Ein niedriger knorriger Weißdorn verzweigt sich in sieben abgewinkelte Äste unter einer gedrungenen rauen Krone."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot root-plate K y/2 0 0,-15,0,250,230 35,350,10,170,160
all bole trunk W y/1.82 0 35,300,10,180,170 120,740,-30,150,150 110,1400,0,130,120
50/100 score trunk K y/1.42 0 100,340,90,70,70 190,760,50,60,60 160,1340,40,50,50
all crest fol-7 W y/1.88 2 -150,4140,910,670,700 -180,4860,980,990,940 -220,5510,940,710,670 -270,6000,900,200,210
200/500 body fol-core K y/2 3 0,1790,0,1060,1070 40,2880,-20,2540,2520 10,3530,-10,2360,2270
500 hood fol-core W y/1.94 2 0,2810,0,2010,2000 -20,3670,-50,2760,2600 -110,4780,-30,1930,1820 -150,5520,-30,730,770
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    pads=[(1,2.24,3.55,.74,.96,1.01,1.06),(2,1.03,3.70,1.98,1.01,1.02,1.10),(3,-1.89,3.31,1.55,1.23,1.06,1.08),(4,-2.16,3.74,-.29,1.04,1.18,1.09),(5,-.13,3.43,-2.11,1.09,.90,1.15),(6,1.39,3.69,-1.57,1.17,1.02,1.12)]
    for i,x,y,z,rx,rz,h in pads:
        a=f"limb-{i}";bone=f"fol-{i}";root=k.frames[a]["o"];elbow=(x*.57,root[1]+.53,z*.45)
        if s=="500":k.cone("arm-"+str(i),a,"black",root,(x,y-.16,z),.107,.046,z=0,role="body",material=M[4])
        else:
            k.cone("knuckle-"+str(i),a,"black",root,elbow,.12,.086,z=0,role="body",material=M[4])
            k.cone("arm-"+str(i),a,"black",elbow,(x,y-.16,z),.086,.034,z=0,role="body",material=M[4])
        k.loft("bush-"+str(i),bone,"black" if i%2==0 or s!="500" else "white","y",[(x,y-.78*h,z,.41*rx,.46*rz),(x,y,z,rx,rz),(x-.04,y+.29*h,z-.06,.75*rx,.78*rz),(x-.10,y+(.42 if s!="500" else 1)*h,z-.09,.25*rx,.23*rz)],e=1.83,z=(z+rz,x+rx,y+h),material=M[3])
        if s!="500":
            k.loft("light-"+str(i),bone,"white","y",[(x-.13,y-.24*h,z-.09,.61*rx,.60*rz),(x-.11,y+.17*h,z-.09,.83*rx,.84*rz),(x-.13,y+.69*h,z-.12,.62*rx,.65*rz),(x-.10,y+h,z-.09,.21*rx,.22*rz)],e=1.70,z=(z+rz+.02,x+rx+.02,y+h+.02),material=M[2])
        for j,(u,v) in enumerate(((-.43,.30),(.33,.46),(.37,-.40)) if s=="50" else ((-.43,.30),) if s=="100" else ()):
            k.loft(f"notch-{i}-{j}",bone,"tone-light" if j==1 else "white","y",[(x+u*rx,y+.11*h,z+v*rz,.23*rx,.25*rz),(x+u*rx,y+.38*h,z+v*rz,.38*rx,.35*rz),(x+u*rx-.09,y+.74*h,z+v*rz,.13*rx,.10*rz)],e=1.56,z=(z+rz+.04,x+rx+.04,y+h+.04),material=M[2])
def draw(a,s):
    figure(Kit("hawthorn",a,None),s)
def model(m,s):
    figure(Kit("hawthorn",None,m),s)
