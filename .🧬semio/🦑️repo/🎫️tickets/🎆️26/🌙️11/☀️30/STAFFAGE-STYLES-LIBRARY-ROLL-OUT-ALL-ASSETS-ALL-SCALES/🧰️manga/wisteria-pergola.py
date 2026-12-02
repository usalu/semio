"""🖋️ A twisting vine wraps the front post and drops racemes through the pergola rafters."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["timber-c24","wisteria-wood","wisteria-leaf","wisteria-flower"]
NOTES=text(*["A twisting vine wraps the front post and drops racemes through the pergola rafters.","Eine gedrehte Ranke umschlingt den vorderen Pfosten und lässt Blütentrauben durch die Sparren hängen."])
DECISIONS=bilingual_decisions([["Open rafters, spiralling vine and thirteen flower clusters.","Offene Sparren, gewundene Ranke und dreizehn Blütentrauben."],["Nine separate hanging racemes.","Neun einzelne hängende Trauben."],["Seven flower pendants below leaf panels.","Sieben Blütentrauben unter Laubflächen."],["Four flower pendants below the roof.","Vier Blütentrauben unter dem Dach."]],["A twisting vine wraps the front post and drops racemes through the pergola rafters.","Eine gedrehte Ranke umschlingt den vorderen Pfosten und lässt Blütentrauben durch die Sparren hängen."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all stem trunk K y/1.76 1 1300,0,-820,86,79 1450,660,-880,61,55 1360,1120,-1040,54,51 1470,1800,-1110,49,45 1580,2180,-970,44,41 1460,2920,-960,36,33
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    for tag,x,z in [("fl",1.5,1),("fr",1.5,-1),("bl",-1.5,1),("br",-1.5,-1)]:
        k.loft("post-"+tag,"post-"+tag,"white","y",[(x,0,z,.075,.075),(x,2.60,z,.075,.075)],e=16,z=(z+.075,x+.075,2.60),material=M[0])
    for tag,z in (("l",1),("r",-1)):
        k.loft("beam-"+tag,"beam-"+tag,"white","x",[(-1.80,2.59,z,.105,.079),(1.80,2.59,z,.105,.079)],e=16,z=(z+.08,1.8,2.70),material=M[0])
    for j,x in enumerate({"50":[-1.5,-1.0,-.5,0,.5,1,1.5],"100":[-1.5,-.75,0,.75,1.5],"200":[-1.5,-.5,.5,1.5],"500":[-1.5,0,1.5]}[s]):
        k.loft(f"rafter-{j}","rafters","white","z",[(x,2.76,-1.40,.065,.09),(x,2.76,1.40,.065,.09)],e=16,z=(1.40,x+.065,2.85),material=M[0])
    for i,x in enumerate([-1.30,-.435,.435,1.30]):
        b=f"canopy-{i+1}";w=.48 if i in (0,3) else .52
        k.loft(f"leaves-{i}",b,"white" if i%2 else "black","y",[(x,2.80,0,w*.71,1.03),(x,2.92,0,w,1.36),(x+.012,3.075,0,w*.81,1.25),(x+.02,3.099,0,w*.48,.86)],e=3.0,z=(1.37,x+w,3.099),material=M[2])
    if s in ("50","100"):
        vines=[(-1.43,-.86,.52,.24),(-1.18,.32,.49,.30),(-.86,.89,.47,-.25),(-.51,-.71,.56,.27),(-.29,.21,.53,-.27),(.17,.79,.53,.27),(.44,-.92,.56,.25),(.67,.05,.55,.31),(.98,.88,.53,-.25),(1.19,-.80,.46,.31)]
        for vi,(x,z,dx,dz) in enumerate(vines[::1 if s=="50" else 2]):
            b=f"canopy-{min(4,1+int((x+1.75)/.875))}"
            k.cone(f"runner-{vi}",b,"black",(x,3.073,z),(x+dx,3.051,z+dz),.015,.007,z=(1.42,1.81,3.11),material=M[1])
            for j in range(3 if s=="50" else 2):
                t=.20+j*.21;cx=x+t*dx;cz=z+t*dz;side=-1 if j%2 else 1
                k.loft(f"leaflet-{vi}-{j}",b,"white","x",[(cx,3.059,cz,.012,.014),(cx+.065,3.071,cz+side*.113,.025,.053),(cx+.13,3.057,cz+side*.212,.003,.004)],e=1.48,z=(1.43,1.82,3.12),material=M[2])
    pendants=[(-1.2,-1.2,.60),(-1.2,.15,.46),(-1.2,.78,.54),(-.60,-.74,.44),(-.60,.45,.58),(-.60,1.2,.49),(0,-.74,.62),(0,.15,.46),(.6,-.30,.53),(.6,.78,.66),(1.2,-1.20,.49),(1.2,.15,.58),(1.2,1.20,.56)]
    keep={"50":range(1,14),"100":(1,3,4,6,7,9,10,11,13),"200":(1,3,6,7,10,11,13),"500":(1,6,10,13)}[s]
    for i,(x,z,h) in enumerate(pendants,1):
        if i not in keep:continue
        b=f"raceme-{i}";y=2.86-h
        k.loft(f"raceme-{i}",b,"white","y",[(x+.025,y,z,.009,.009),(x+.016,y+h*.32,z+.006,.057,.052),(x,y+h*.75,z,.105,.091),(x,2.875,z,.043,.039)],e=1.6,z=(z+.12,x+.12,2.875),material=M[3])
        if s=="50":
            for j in range(3):
                cx=x+.039*(-1 if j%2 else 1);cy=y+h*(.34+.16*j)
                k.loft(f"floret-{i}-{j}",b,"black","y",[(cx,cy,z+.036,.013,.012),(cx,cy+.024,z+.043,.035,.030),(cx,cy+.041,z+.044,.022,.021)],e=1.56,z=(z+.13,x+.13,2.89),material=M[3])
def draw(a,s):
    figure(Kit("wisteria-pergola",a,None),s)
def model(m,s):
    figure(Kit("wisteria-pergola",None,m),s)
