"""🖋️ Bentwood feet and upward-curled hooks surround a turned pole, with one metal replacement below the broken stub."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["beech-stained","beech-worn","chrome-zinc","blanket-polyester","paper-label"]
NOTES=text(*["Bentwood feet and upward-curled hooks surround a turned pole, with one metal replacement below the broken stub.","Gebogene Füße und aufgerollte Haken umgeben eine gedrechselte Stange mit Metallersatz unter dem abgebrochenen Stumpf."])
DECISIONS=bilingual_decisions([["Scuffed tips, lot label and a chrome replacement hook.","Abgestoßene Spitzen, Losetikett und verchromter Ersatzhaken."],["Turned finial, umbrella ring and two hook tiers.","Gedrechselter Knauf, Schirmring und zwei Hakenebenen."],["Open umbrella ring and large upper curls.","Offener Schirmring und große obere Haken."],["Four feet and curved hooks surround the stem.","Vier Füße und geschwungene Haken umgeben den Schaft."]],["Bentwood feet and upward-curled hooks surround a turned pole, with one metal replacement below the broken stub.","Gebogene Füße und aufgerollte Haken umgeben eine gedrechselte Stange mit Metallersatz unter dem abgebrochenen Stumpf."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all blanket blanket W y/13 3 0,0,0,350,291 0,045,0,350,291
all mast stand W y/2 0 0,127,0,029,029 0,258,0,032,032 0,498,0,024,024 0,1450,0,023,023 0,1734,0,023,023
all crown stand W y/2 0 0,1685,0,036,036 0,1735,0,039,039 0,1774,0,018,018 0,1810,0,018,018 0,1837,0,032,032 0,1870,0,025,025 0,1892,0,006,006
50/100 label stand W z/6 4 0,1140,020,020,032 0,1140,026,018,032
50/100/200 collar stand K y/2 0 0,1687,0,036,036 0,1694,0,037,037
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))
    def twig(id,pts,radii,mat,ink):
        for i,(a,b) in enumerate(zip(pts,pts[1:])):
            r=radii[i];t=radii[i+1];k.cone(f"{id}-{i}","stand",ink,a,b,r,t,z=(max(a[2],b[2])+max(r,t),max(a[0],b[0])+max(r,t),max(a[1],b[1])+max(r,t)),material=M[mat],role="body")
    for j,(cx,cz) in enumerate(((1,0),(0,1),(-1,0),(0,-1))):
        def radial(seq):return [(cx*r,y,cz*r) for r,y in seq]
        twig(f"foot-{j}",radial([(.02,.292),(.050,.212),(.113,.143),(.219,.121),(.269,.089),(.277,.059)]),[.019,.019,.018,.017,.016,.015],0,"white")
        twig(f"hook-{j}",radial([(.017,1.661),(.065,1.636),(.150,1.566),(.228,1.581),(.277,1.642),(.282,1.716),(.258,1.744)]),[.014,.016,.016,.016,.015,.015,.019],0,"white")
        if j==3:
            twig("chrome",radial([(.022,1.382),(.062,1.348),(.105,1.352),(.128,1.389)]),[.008,.007,.007,.009],2,"black")
        else:
            twig(f"lower-{j}",radial([(.019,1.446),(.069,1.416),(.125,1.402),(.154,1.443)]),[.012,.013,.012,.014],0,"white")
        if s=="50":
            twig(f"tip-{j}",radial([(.274,.063),(.277,.056)]),[.017,.014],1,"black")
    pieces={"50":20,"100":16,"200":12,"500":8}[s]
    circle=[(.193*math.cos(2*math.pi*j/pieces),.442,.193*math.sin(2*math.pi*j/pieces)) for j in range(pieces+1)]
    twig("umbrella-ring",circle,[.008]*(pieces+1),0,"white")
    for j,(x,z) in enumerate(((.193,0),(-.193,0),(0,.193),(0,-.193))):
        twig(f"support-{j}",[(0,.393,0),(x,.442,z)],[.006,.006],0,"black")
def draw(a,s):
    figure(Kit("used-coat-stand",a,None),s)
def model(m,s):
    figure(Kit("used-coat-stand",None,m),s)
