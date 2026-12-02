"""🖋️ A high pine headboard frames a three-part mattress on articulated birch slats."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["pine-timber","birch-slat","quilted-cover","cold-foam","cap-rubber","steel-fitting"]
NOTES=text(*["A high pine headboard frames a three-part mattress on articulated birch slats.","Ein hohes Kiefernkopfteil fasst eine dreiteilige Matratze auf beweglichen Birkenlatten."])
DECISIONS=bilingual_decisions([["Separate quilt piping, channels and cross slats.","Einzelne Keder, Steppbahnen und Querlatten."],["Mattress piping and three section hinges.","Matratzenkeder und drei bewegliche Segmente."],["Three rounded cushions above the exposed rails.","Drei abgerundete Polster über den sichtbaren Zargen."],["High headboard, low footboard and mattress sections.","Hohes Kopfteil, niedriges Fußteil und Matratzenabschnitte."]],["A high pine headboard frames a three-part mattress on articulated birch slats.","Ein hohes Kiefernkopfteil fasst eine dreiteilige Matratze auf beweglichen Birkenlatten."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all head-panel frame W y/14 0 031,307,0,022,460 031,901,0,022,460 031,924,0,019,460
all foot-panel frame W y/14 0 2088,234,0,022,460 2088,468,0,022,460
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))
    for tag,z in (("l",-.475),("r",.475)):
        k.loft("rail-"+tag,"frame","white","y",[(1.06,.175,z,1.016,.016),(1.06,.316,z,1.016,.016)],e=16,z=(z+.018,2.079,.317),material=M[0])
        for end,x,h in (("head",.030,.950),("foot",2.09,.500)):
            k.loft(f"post-{end}-{tag}","frame","white","y",[(x,.009,z,.030,.030),(x,h-.008,z,.030,.030),(x,h,z,.024,.024)],e=8,z=(z+.031,x+.031,h+.001),material=M[0])
            k.loft(f"cap-{end}-{tag}","frame","black","y",[(x,0,z,.029,.029),(x,.012,z,.029,.029)],e=7,z=(z+.030,x+.030,.013),material=M[4])
    for tag,lo,hi in (("head",.060,.777),("mid",.781,1.377),("foot",1.381,2.060)):
        x=(lo+hi)/2;w=(hi-lo)/2
        k.loft("foam-"+tag,"mat-"+tag,"white","y",[(x,.276,0,w-.008,.437),(x,.292,0,w,.450),(x,.435,0,w,.450),(x,.455,0,w-.009,.439)],e=10,z=(.451,hi,.456),material=M[3])
        k.loft("cover-"+tag,"mat-"+tag,"white","y",[(x,.436,0,w,.450),(x,.451,0,w,.449),(x,.464,0,w-.011,.438)],e=10,z=(.452,hi+.001,.465),material=M[2])
        count={"50":5,"100":4,"200":3,"500":2}[s]
        for j in range(count):
            px=lo+(j+.5)*(hi-lo)/count
            k.loft(f"slat-{tag}-{j}","slat-"+tag,"white","z",[(px,.246,-.449,.031,.013),(px,.256,0,.031,.013),(px,.246,.449,.031,.013)],e=8,z=(.45,px+.032,.27),material=M[1])
        if s in ("50","100"):
            k.loft("welt-"+tag,"mat-"+tag,"black","y",[(x,.426,0,w,.450),(x,.431,0,w+.001,.451)],e=10,z=(.453,hi+.002,.432),material=M[2])
        if s=="50":
            for side,j in (("l",-1),("r",1)):
                k.loft(f"quilt-{tag}-{side}","mat-"+tag,"black","x",[(x-w*.77,.463,j*.215,.001,.002),(x,.464,j*.218,.001,.003),(x+w*.74,.463,j*.215,.001,.002)],e=2,z=(j*.215+.008,hi,.469),material=M[2])
def draw(a,s):
    figure(Kit("single-bed",a,None),s)
def model(m,s):
    figure(Kit("single-bed",None,m),s)
