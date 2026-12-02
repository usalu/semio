"""🖋️ Scissoring beech rails support a striped canvas sling whose four panels follow the folding frame."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["beech-timber","cotton-canvas","steel-hardware"]
NOTES=text(*["Scissoring beech rails support a striped canvas sling whose four panels follow the folding frame.","Gekreuzte Buchenschienen tragen eine gestreifte Stoffbahn, deren vier Felder dem Klappgestell folgen."])
DECISIONS=bilingual_decisions([["Striped cloth, hinge washers and four prop notches.","Gestreifter Stoff, Gelenkscheiben und vier Rastkerben."],["Three canvas stripes and visible hinge pins.","Drei Stoffstreifen und sichtbare Gelenkbolzen."],["Two wide stripes and exposed prop.","Zwei breite Streifen und sichtbare Stütze."],["One dark canvas stripe and crossed side rails.","Ein dunkler Stoffstreifen und gekreuzte Seitenholme."]],["Scissoring beech rails support a striped canvas sling whose four panels follow the folding frame.","Gekreuzte Buchenschienen tragen eine gestreifte Stoffbahn, deren vier Felder dem Klappgestell folgen."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all head-rail back W z/6 0 -007,898,-288,018,018 -007,898,288,018,018
all knee-rail seat W z/6 0 899,416,-284,018,018 899,416,284,018,018
all stay strut K z/5 0 170,098,-271,014,014 170,098,271,014,014
all rear-tie seat W z/6 0 033,027,-271,014,013 033,027,271,014,013
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))
    for tag,sg in (("l",-1),("r",1)):
        z=.280*sg
        k.loft("seat-"+tag,"seat","white","x",[(0,.012,z,.012,.014),(.21,.103,z,.014,.014),(.949,.421,z,.014,.014),(.956,.425,z,.009,.012)],e=6,z=(z+.015,.957,.443),material=M[0])
        k.loft("back-"+tag,"back","white","x",[(-.060,.930,z*.92,.006,.014),(-.035,.905,z*.92,.014,.014),(.519,.236,z*.92,.015,.014),(.702,.013,z*.92,.013,.014)],e=6,z=(z+.017,.713,.938),material=M[0])
        k.loft("prop-"+tag,"strut","white","y",[(.170,.096,z*.84,.014,.012),(.196,.312,z*.84,.013,.012),(.233,.584,z*.84,.014,.013)],e=6,z=(z+.012,.249,.60),material=M[0])
        if s in ("50","100"):
            for j,(b,x,y) in enumerate([("back",.519,.236),("strut",.233,.584)]):
                zs=sorted([.289*sg,.298*sg])
                k.loft(f"pin-{tag}-{j}",b,"black","z",[(x,y,zs[0],.014,.014),(x,y,zs[1],.014,.014)],e=2,z=(.301,x+.018,y+.018),material=M[2])
        if s=="50":
            for j in range(4):
                x=.144+j*.044;y=.07+j*.019
                k.cone(f"notch-{tag}-{j}","seat","black",(x,y,z),(x+.012,y+.004,z),.004,.003,z=(.30,x+.02,y+.02),material=M[0])
    spans=[("canvas-a",-.007,.898,.219,.473),("canvas-a2",.219,.473,.446,.292),("canvas-b2",.446,.292,.672,.275),("canvas-b",.672,.275,.899,.416)]
    for b,x,y,tx,ty in spans:
        k.loft("cloth-"+b,b,"white","x",[(x,y,0,.004,.238),(tx,ty,0,.004,.238)],e=16,z=(.239,tx+.001,max(y,ty)+.003),material=M[1])
        stripes={"50":[(-.202,.013),(-.146,.017),(-.081,.018),(0,.018),(.081,.018),(.146,.017),(.202,.013)],"100":[(-.144,.026),(0,.028),(.144,.026)],"200":[(-.103,.040),(.103,.040)],"500":[(0,.063)]}[s]
        for j,(z,w) in enumerate(stripes):
            k.loft(f"stripe-{b}-{j}",b,"black","x",[(x,y+.004,z,.001,w),(tx,ty+.004,z,.001,w)],e=12,z=(.242,tx+.003,max(y,ty)+.006),material=M[1])
def draw(a,s):
    figure(Kit("folding-deck-chair",a,None),s)
def model(m,s):
    figure(Kit("folding-deck-chair",None,m),s)
