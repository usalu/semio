"""🖋️ Two seat-on-seat pairs show the curved beech loops around four woven cane seats."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["bentwood-beech","rattan-cane","moving-blanket"]
NOTES=text(*["Two seat-on-seat pairs show the curved beech loops around four woven cane seats.","Zwei Sitz-auf-Sitz-Paare zeigen gebogene Buchenbügel um vier Rohrgeflechtsitze."])
DECISIONS=bilingual_decisions([["Cane hatch, bowed back and leg ring.","Geflechtschraffur, Rückenbogen und Fußring."],["Inner back loops and paired cane inserts.","Innere Lehnenbögen und Geflechteinsätze."],["Outer and inner loops stay open.","Äußere und innere Bögen bleiben offen."],["Paired chair silhouettes retain each seat.","Stuhlpaare lassen jeden Sitz erkennen."]],["Two seat-on-seat pairs show the curved beech loops around four woven cane seats.","Zwei Sitz-auf-Sitz-Paare zeigen gebogene Buchenbügel um vier Rohrgeflechtsitze."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all blanket blanket W y/13 2 0,0,0,450,500 0,016,0,450,500
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))
    for name,z,sy,dir in (("a",.27,.457,1),("b",.27,.495,-1),("c",-.27,.457,1),("d",-.27,.495,-1)):
        def xyz(x,h,d):return (x*dir,sy+h*dir,z+d)
        def tube(label,bone,pts,r):
            for i,(a,b) in enumerate(zip(pts,pts[1:])):
                a=xyz(*a);b=xyz(*b);k.cone(f"{name}-{label}-{i}",bone+"-"+name,"white",a,b,r,r,z=(max(a[2],b[2])+r,max(a[0],b[0])+r,max(a[1],b[1])+r),material=M[0],role="body")
        b="seat-"+name
        k.loft("rim-"+name,b,"black","y",sorted([(*xyz(0,-.019,0),.216,.223),(*xyz(0,.015,0),.215,.222)],key=lambda p:p[1]),e=2.2,z=(z+.225,.220,sy+.021),material=M[0])
        k.loft("cane-"+name,b,"white","y",sorted([(*xyz(.005,.011,0),.194,.197),(*xyz(.005,.018,0),.192,.195)],key=lambda p:p[1]),e=2.1,z=(z+.224,.221,sy+.025),material=M[1])
        for side,sg in (("l",-1),("r",1)):
            for typ,x1,x2 in (("front",.189,.137),("rear",-.215,-.153)):
                tube(typ+"-"+side,typ+"-legs",[(x1,-.441,sg*.165),(x2,-.164,sg*.147),(x2,0,sg*.154)],.014)
        tube("back","back",[(-.154,-.025,-.155),(-.182,.135,-.186),(-.211,.299,-.170),(-.219,.367,-.115),(-.222,.395,0),(-.219,.367,.115),(-.211,.299,.170),(-.182,.135,.186),(-.154,-.025,.155)],.015)
        if s!="500":
            tube("inner","back",[(-.168,.017,-.143),(-.183,.195,-.108),(-.198,.287,0),(-.183,.195,.108),(-.168,.017,.143)],.012)
        circle=[(.174*math.cos(j*math.pi/6),-.241,.163*math.sin(j*math.pi/6)) for j in range(13)]
        tube("ring","leg-ring",circle,.010)
        if s in ("50","100"):
            ds=(-.09,-.045,0,.045,.09) if s=="50" else (-.065,.065)
            for i,dz in enumerate(ds):
                a=xyz(-.10,.020,dz);c=xyz(.10,.020,dz+.018)
                k.cone(f"weave-{name}-{i}",b,"black",a,c,.001,.001,z=(z+.225,.222,sy+.026),material=M[1])
def draw(a,s):
    figure(Kit("used-bentwood-dining-chairs",a,None),s)
def model(m,s):
    figure(Kit("used-bentwood-dining-chairs",None,m),s)
