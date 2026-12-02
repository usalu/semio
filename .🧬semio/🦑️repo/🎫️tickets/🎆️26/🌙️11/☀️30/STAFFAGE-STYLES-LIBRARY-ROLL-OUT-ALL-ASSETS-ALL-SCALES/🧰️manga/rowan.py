"""🖋️ A slender rowan shows open sprays of pinnate leaves and dark hanging berry clusters."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["rowan-bark","rowan-bark-young","rowan-leaf-sun","rowan-leaf-shade","rowan-berry","rowan-wood"]
NOTES=text(*["A slender rowan shows open sprays of pinnate leaves and dark hanging berry clusters.","Eine schlanke Eberesche trägt offene Fiederblattsprays und dunkle hängende Beerenrispen."])
DECISIONS=bilingual_decisions([["Pinnate leaflets and separated berry clusters.","Gefiederte Blättchen und getrennte Beerendolden."],["Paired leaflets gathered along nine fine branches.","Blättchenpaare an neun feinen Ästen."],["Grouped leaf sprays and berry pendants.","Gebündelte Blattwedel und hängende Beeren."],["Five foliage sprays and a high crown.","Fünf Laubwedel und eine hohe Krone."]],["A slender rowan shows open sprays of pinnate leaves and dark hanging berry clusters.","Eine schlanke Eberesche trägt offene Fiederblattsprays und dunkle hängende Beerenrispen."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all foot root-plate K y/1.82 0 0,0,0,240,220 0,270,0,150,145
all bole trunk W y/1.8 0 0,190,0,160,150 10,2500,10,106,102
all mast leader K y/1.7 0 0,2400,0,119,113 10,6010,0,92,84
all crown fol-top W y/1.75 2 -20,8750,0,490,510 -40,9370,20,780,710 -90,9850,40,320,300 -100,10000,50,42,40
500 core fol-core W y/1.65 2 -10,3980,20,1080,1050 -30,6120,20,2340,2270 20,8160,-50,1660,1590 -60,9290,0,680,710
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    sprays=[(1,2.22,4.59,.91,.88,.79),(2,-2.14,4.53,.92,.96,.91),(3,-.19,5.36,-2.11,1.01,.80),(4,.56,5.86,1.99,1.13,.92),(5,-1.49,6.63,-.98,1.03,.96),(6,1.24,7.24,-.98,.96,1.01),(7,-.74,8.22,.93,.91,.86),(8,.91,8.71,.40,.73,.77),(9,-.33,9.10,-.66,.68,.64)]
    for i,x,y,z,w,d in sprays:
        if s=="500" and i not in (1,2,3,4,7):continue
        if s=="200" and i==8:continue
        a=f"limb-{i}";b=f"fol-{i}";p=tuple(k.frames[a]["o"])
        k.cone(f"bough-{i}",a,"black",p,(x,y+.16,z),.12 if i<5 else .088,.028,z=(z,x,y+.16),material=M[0])
        k.loft(f"fan-{i}",b,"white","y",[(x,y-.35,z,w*.23,d*.21),(x,y+.07,z,w,d),(x-.03,y+.43,z+.04,w*.78,d*.75),(x-.07,y+.80,z+.06,w*.16,d*.19)],e=1.42,z=(z+d,x+w,y+.80),material=M[2])
        if s!="500":
            for j in range({"50":4,"100":3,"200":2}[s]):
                fx=x+w*(-.68+j*.33);fy=y+.12+j*.026;fz=z+d*(.54-j*.12)
                k.loft(f"leaflet-{i}-{j}",b,"black","x",[(fx-.17,fy+.14,fz,.008,.009),(fx,fy+.035,fz+.04,.07,.07),(fx+.18,fy,fz+.09,.009,.009)],e=1.6,z=(z+d+.01,x+w+.01,y+.83),material=M[3])
        for j in range({"50":5,"100":3,"200":2,"500":1}[s]):
            fy=y-.37-(j%2)*.07;fx=x+(j-2)*.095;fz=z+.10+j*.03
            k.loft(f"berries-{i}-{j}",b,"black","y",[(fx,fy-.10,fz,.023,.023),(fx,fy,fz,.076,.068),(fx+.004,fy+.084,fz,.026,.027)],e=1.94,z=(z+d+.03,x+w+.03,y+.86),material=M[4])
def draw(a,s):
    figure(Kit("rowan",a,None),s)
def model(m,s):
    figure(Kit("rowan",None,m),s)
