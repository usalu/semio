"""🖋️ Six maize plants rise from a single ridge with jointed stalks, folded blades, wrapped ears and fine tassels."""
import sys,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["500"]
M=["maize-leaf","maize-stalk","maize-husk","maize-tassel","ridge-soil"]
NOTES=text(*["Six maize plants rise from a single ridge with jointed stalks, folded blades, wrapped ears and fine tassels.","Sechs Maispflanzen stehen auf einem Damm mit gegliederten Halmen, gefalteten Blättern, umhüllten Kolben und Rispen."])
DECISIONS=bilingual_decisions([["Folded blade ribs, ears and branched tassels.","Gefaltete Blattrippen, Kolben und verzweigte Rispen."],["Long blades alternate around the stalks.","Lange Blätter wechseln um die Halme."],["Distinct ears and fewer leaves per plant.","Deutliche Kolben und weniger Blätter je Pflanze."],["Six stalks above a single dark ridge.","Sechs Halme über einem dunklen Damm."]],["Six maize plants rise from a single ridge with jointed stalks, folded blades, wrapped ears and fine tassels.","Sechs Maispflanzen stehen auf einem Damm mit gegliederten Halmen, gefalteten Blättern, umhüllten Kolben und Rispen."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all ridge ridge K y/3.2 4 0,0,0,620,176 0,41,0,630,183 0,84,0,560,110
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    stalks=[(-.50,-.83,.56,.12),(-.30,-.69,-.74,-.08),(-.10,.65,.83,.09),(.10,-.62,-.815,-.06),(.30,.72,.73,.11),(.50,.525,-.62,-.11)]
    for i,(x,reach,depth,lean) in enumerate(stalks,1):
        a=f"stalk-{i}-lo";b=f"stalk-{i}-hi";t=f"tassel-{i}"
        k.loft("shaft-"+str(i),a,"black","y",[(x,.015,0,.023,.023),(x,1.22,0,.017,.017)],e=2,z=(.03,x+.03,1.22),material=M[1])
        k.loft("tip-"+str(i),b,"white","y",[(x,1.19,0,.018,.018),(x,2.18,0,.010,.010)],e=2,z=(.03,x+.03,2.18),material=M[1])
        k.cone("tassel-"+str(i),t,"black",(x,2.14,0),(x+lean*.24,2.49,.018),.010,.007,z=2.5,material=M[3],role="body")
        for j,(sx,sz) in enumerate(((-.084,-.044),(.068,.053),(.042,-.067)) if s in ("50","100") else ((-.064,-.037),)):
            k.cone(f"anther-{i}-{j}",t,"black",(x,2.21,0),(x+sx,2.41,sz),.009,.003,z=2.49,material=M[3],role="body")
        k.loft("ear-"+str(i),f"ear-{i}","white","y",[(x,.97,.014,.025,.02),(x+.037,1.06,.062,.047,.046),(x+.066,1.23,.093,.041,.039),(x+.071,1.33,.12,.011,.010)],e=1.65,z=(.18,x+.14,1.34),material=M[2])
        blades=[(1,reach,lean*.41,.32), (2,-reach*.50,depth*.62,.52),(3,reach*.24,depth,.72),(4,-reach*.53,-depth*.55,.95),(5,reach*.77,-depth*.29,1.20),(6,-reach*.53,depth*.55,1.45),(7,reach*.41,depth*.48,1.70),(8,-reach*.26,-depth*.32,1.93)]
        keep={"50":(1,2,3,4,5,6,7,8),"100":(1,2,3,4,5,7,8),"200":(1,3,4,5,7),"500":(1,3,5,7)}
        for j,dx,dz,yy in blades:
            if j not in keep[s]:continue
            bone=f"leaf-{i}-{j}";axis="x" if abs(dx)>=abs(dz) else "z";w=.064 if j<6 else .037;h=.19 if j<6 else .15
            def station(t,up,f):
                return (x+dx*t,yy+up,dz*t,.010*f,w*f) if axis=="x" else (x+dx*t,yy+up,dz*t,w*f,.010*f)
            pts=[station(.015,0,.15),station(.30,h*.69,.92),station(.56,h,1),station(.80,h*.74,.70),station(1,h*.31,.018)] if s in ("50","100") else [station(.015,0,.17),station(.44,h*.92,1),station(.73,h*.82,.79),station(1,h*.31,.024)]
            k.loft(f"blade-{i}-{j}",bone,"black" if j%3==0 else "white",axis,pts,e=1.29,z=(max(0,dz)+w,max(x,x+dx)+w,yy+h),material=M[0])
def draw(a,s):
    figure(Kit("maize-row",a,None),s)
def model(m,s):
    figure(Kit("maize-row",None,m),s)
