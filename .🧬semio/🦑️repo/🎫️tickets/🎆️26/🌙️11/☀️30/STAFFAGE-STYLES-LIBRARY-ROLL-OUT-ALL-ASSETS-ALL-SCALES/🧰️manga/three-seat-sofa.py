"""🖋️ Three soft seat cushions settle independently between deep box arms."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["beech-timber","birch-plywood","upholstery-fabric","hr-foam","polyester-batting"]
NOTES=text(*["Three soft seat cushions settle independently between deep box arms.","Drei weiche Sitzpolster sinken einzeln zwischen tiefen Kastenlehnen ein."])
DECISIONS=bilingual_decisions([["Cushion welts and turned feet.","Polsterkeder und gedrechselte Füße."],["Visible plinth and cushion seams.","Sockel und Polsternähte."],["Broad rolled back and separate cushions.","Gerundeter Rücken und einzelne Kissen."],["Three seat bays retained.","Drei Sitzplätze bleiben sichtbar."]],["Three soft seat cushions settle independently between deep box arms.","Drei weiche Sitzpolster sinken einzeln zwischen tiefen Kastenlehnen ein."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all plinth frame K y/8 1 1000,093,0,932,370 1000,160,0,968,399
all apron frame W y/8 2 1000,149,0,966,395 1000,235,0,977,415
all roll frame W y/6 2 1000,210,-334,899,081 1000,699,-365,916,085 1000,820,-366,904,072
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))
    for tag,x in (("left",.104),("right",1.896)):
        k.loft("arm-"+tag,"arm-"+tag,"white","y",[(x,.130,0,.09,.400),(x,.215,0,.104,.445),(x,.563,0,.103,.450),(x,.611,0,.088,.424)],e=6,z=(.451,x+.105,.613),material=M[2])
        for iz,z in enumerate((-.337,.337)):
            k.loft(f"foot-{tag}-{iz}","frame","black","y",[(x,0,z,.027,.027),(x,.056,z,.038,.038),(x,.090,z,.032,.032),(x,.106,z,.036,.036)],e=2,z=(z+.04,x+.04,.107),material=M[0])
    for j,x in enumerate((.466,.999,1.533),1):
        ss="seat-"+str(j);bb="back-"+str(j)
        k.loft(ss,ss,"white","y",[(x,.225,.075,.252,.342),(x,.259,.074,.266,.362),(x,.388,.086,.265,.359),(x,.414,.073,.245,.339)],e=5,z=(.448,x+.269,.415),material=M[3])
        k.loft(bb,bb,"white","y",[(x,.379,-.215,.250,.097),(x,.473,-.227,.265,.112),(x,.768,-.303,.267,.120),(x,.850,-.331,.244,.092)],e=4.5,z=(-.094,x+.268,.852),material=M[2])
        if s in ("50","100"):
            k.loft("welt-"+str(j),ss,"black","y",[(x,.380,.085,.265,.36),(x,.384,.085,.265,.36)],e=5,z=(.448,x+.268,.386),material=M[2])
        if s=="50":
            k.cone("crease-"+str(j),bb,"black",(x-.112,.590,-.141),(x-.043,.610,-.146),.004,.001,z=(0,x+.27,.851),material=M[2])
        if s=="200":
            k.loft("lip-"+str(j),ss,"white","x",[(x-.22,.306,.436,.004,.004),(x+.22,.307,.439,.004,.003)],e=2,z=(.450,x+.266,.409),material=M[2])
def draw(a,s):
    figure(Kit("three-seat-sofa",a,None),s)
def model(m,s):
    figure(Kit("three-seat-sofa",None,m),s)
