"""🖋️ Arching prickled canes end in nested rose cups above serrated leaflet sprays."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["rose-leaf","rose-petal","rose-cane","rose-wood"]
NOTES=text(*["Arching prickled canes end in nested rose cups above serrated leaflet sprays.","Überhängende stachelige Triebe enden über gesägten Fiederblättern in geschachtelten Rosenkelchen."])
DECISIONS=bilingual_decisions([["Open corolla whorls, folded leaflets and hooked prickles.","Offene Blütenquirle, gefaltete Blättchen und gekrümmte Stacheln."],["Double cupped flowers on ten radial canes.","Doppelte Blütenschalen auf zehn radialen Trieben."],["Eight broad rose cups.","Acht breite Rosenkelche."],["Five outer blooms and a central rose.","Fünf äußere Blüten und eine Mittelrose."]],["Arching prickled canes end in nested rose cups above serrated leaflet sprays.","Überhängende stachelige Triebe enden über gesägten Fiederblättern in geschachtelten Rosenkelchen."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all stool root-crown K y/1.76 3 0,0,0,88,83 0,260,0,49,48
all top-flower cane-c-3 W y/1.58 1 120,1300,0,45,45 130,1420,10,115,107 130,1490,10,89,84 130,1500,10,61,61
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    canes=[("c",.12,1.34,0),("1",.70,1.24,.21),("2",.41,1.22,.58),("3",.01,1.16,.71),("4",-.42,1.22,.58),("5",-.71,1.23,.22),("6",-.72,1.17,-.23),("7",-.43,1.16,-.58),("8",0,1.23,-.73),("9",.43,1.22,-.59),("10",.69,1.17,-.24)]
    for tag,x,y,z in canes:
        if s=="500" and tag not in ("c","1","3","5","8","10"):continue
        if s=="200" and tag in ("2","7"):continue
        b="cane-"+tag+"-";p0,p1,p2=(tuple(k.frames[b+str(j)]["o"]) for j in (1,2,3))
        for j,(a,d,r,t) in enumerate([(p0,p1,.026,.016),(p1,p2,.016,.011),(p2,(x,y,z),.012,.007)]):
            k.cone(f"cane-{tag}-{j}",b+str(j+1),"black",a,d,r,t,z=(max(d[2],a[2]),max(d[0],a[0]),d[1]),material=M[2])
        for j in range({"50":4,"100":3,"200":2,"500":2}[s]):
            frac=.27+j*.16;cx=p1[0]+(x-p1[0])*frac;cy=p1[1]+(y-p1[1])*frac;cz=p1[2]+(z-p1[2])*frac;side=1 if j%2 else -1
            k.loft(f"leaf-{tag}-{j}",b+"2","black" if j%2 else "white","y",[(cx,cy,cz,.012,.014),(cx+side*.07,cy+.025,cz+.036,.066,.059),(cx+side*.15,cy+.068,cz+.07,.007,.006)],e=1.36,z=(cz+.14,cx+.16,cy+.068),material=M[0])
            if s=="50":k.cone(f"prickle-{tag}-{j}",b+"2","black",(cx,cy,cz),(cx-side*.03,cy-.024,cz+.013),.009,.001,z=(cz+.15,cx+.18,cy+.08),material=M[2])
        if tag=="c":continue
        ww={"50":.123,"100":.127,"200":.129,"500":.137}[s]
        k.loft("bloom-"+tag,b+"3","white","y",[(x,y-.08,z,.030,.028),(x,y+.01,z,ww,ww),(x+.005,y+.055,z,ww*.91,ww*.88),(x+.005,y+.077,z,ww*.57,ww*.55)],e=1.63,z=(z+ww,x+ww,y+.077),material=M[1])
        if s in ("50","100"):
            for j in range(3 if s=="50" else 1):
                xx=x+(j-1)*.025;zz=z+(.013 if j%2 else -.009)
                k.loft(f"fold-{tag}-{j}",b+"3","black" if j==1 else "white","y",[(xx,y+.059,zz,.029,.026),(xx+.004,y+.086,zz+.003,.042,.034),(xx+.006,y+.098,zz+.006,.026,.022)],e=1.57,z=(z+ww+.02,x+ww+.02,y+.1),material=M[1])
def draw(a,s):
    figure(Kit("shrub-rose",a,None),s)
def model(m,s):
    figure(Kit("shrub-rose",None,m),s)
