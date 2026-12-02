"""🖋️ Five padded sections tilt above a mobile pedestal beside an articulated surgical lamp."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["pad-foam","stainless-steel","powder-coated-steel","rubber-castor","light-aluminium","light-lens-glass"]
NOTES=text(*["Five padded sections tilt above a mobile pedestal beside an articulated surgical lamp.","Fünf Polstersegmente neigen sich auf einer rollbaren Säule neben einer Gelenk-OP-Leuchte."])
DECISIONS=bilingual_decisions([["Castors, twin accessory rails and individual lamp lenses.","Rollen, zwei Zubehörschienen und einzelne Lampenlinsen."],["Five cushions and three visible lamp lenses.","Fünf Polster und drei erkennbare Linsen."],["Segmented top and pale lamp reflector.","Segmentierte Platte und heller Lampenreflektor."],["Five pad silhouettes and a single lamp lens.","Fünf Polsterkonturen und eine Lampenlinse."]],["Five padded sections tilt above a mobile pedestal beside an articulated surgical lamp.","Fünf Polstersegmente neigen sich auf einer rollbaren Säule neben einer Gelenk-OP-Leuchte."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all sill base W x/10 2 -425,115,0,037,064 425,115,0,037,064
all lift column W y/8 2 0,147,0,140,130 0,550,0,140,130
all piston column K y/8 1 0,519,0,101,098 0,742,0,101,098
all head-stock top W y/9 1 0,720,0,178,143 0,785,0,260,184
all deck top W y/16 1 0,782,0,962,230 0,811,0,962,230
all lamp-foot stand-base K x/8 2 890,091,0,020,043 1450,091,0,020,043
all mast stand-column W y/2 4 1170,103,0,030,030 1170,1734,0,030,030 1170,1933,0,028,028
all arm stand-arm W x/3 4 371,1688,0,022,023 558,1798,0,022,023 836,1890,0,020,020 1170,1920,0,027,024
all pivot stand-arm K z/2 2 1170,1920,-031,040,040 1170,1920,031,040,040
all shade light-head W y/2 4 370,1590,0,238,238 370,1607,0,250,250 370,1661,0,197,197 370,1694,0,082,082
all optic light-head K y/2 5 370,1582,0,206,206 370,1590,0,231,231
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))
    for tag,x in (("l",-.40),("r",.40)):
        k.loft("chassis-"+tag,"base","white","z",[(x,.107,-.24,.037,.039),(x,.107,.24,.037,.039)],e=6,z=(.24,x+.04,.15),material=M[2])
        for j,z in enumerate((-.210,.210)):
            k.loft(f"wheel-{tag}-{j}","base","black","z",[(x,.05,z-.017,.043,.05),(x,.05,z+.017,.043,.05)],e=2,z=(z+.018,x+.044,.1),material=M[3])
    for j,(cx,w) in enumerate([(-.851,.149),(-.50,.190),(-.061,.240),(.383,.193),(.795,.205)]):
        k.loft(f"pad-{j}","top","white","y",[(cx,.803,0,w*.96,.235),(cx,.824,0,w,.250),(cx,.882,0,w,.248),(cx,.900,0,w*.965,.238)],e=8,z=(.251,cx+w,.901),material=M[0])
    for tag,z in (("near",.274),("far",-.274)):
        k.loft("rail-"+tag,"top","black","x",[(-.845,.802,z,.012,.006),(.871,.802,z,.012,.006)],e=8,z=(z+.007,.873,.818),material=M[1])
    for i,(dx,dz) in enumerate([(-.125,-.03),(-.055,.108),(.054,-.114),(.119,.038),(0,0)][:{"50":5,"100":3,"200":2,"500":1}[s]]):
        k.loft(f"lens-{i}","light-head","white","y",[(.370+dx,1.574,dz,.043,.043),(.370+dx,1.583,dz,.053,.053)],e=2,z=(dz+.055,.674,1.590),material=M[5])
    if s in ("50","100"):
        for j,x in enumerate((-.74,-.32,.32,.76)):
            k.loft(f"rail-clamp-{j}","top","white","z",[(x,.804,.233,.018,.020),(x,.804,.277,.018,.020)],e=5,z=(.279,x+.021,.825),material=M[1])
    for i,x in enumerate((.950,1.390)):
        k.loft(f"stand-axle-{i}","stand-base","white","z",[(x,.080,-.202,.028,.021),(x,.080,.202,.028,.021)],e=6,z=(.203,x+.029,.102),material=M[2])
        for j,z in enumerate((-.195,.195)):
            k.loft(f"stand-wheel-{i}-{j}","stand-base","black","z",[(x,.039,z-.014,.038,.039),(x,.039,z+.014,.038,.039)],e=2,z=(z+.016,x+.039,.080),material=M[3])
def draw(a,s):
    figure(Kit("operating-table",a,None),s)
def model(m,s):
    figure(Kit("operating-table",None,m),s)
