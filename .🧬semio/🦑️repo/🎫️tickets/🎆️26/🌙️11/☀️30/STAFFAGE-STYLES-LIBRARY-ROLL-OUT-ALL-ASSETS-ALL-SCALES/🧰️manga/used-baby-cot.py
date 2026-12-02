"""🖋️ A sagging mattress sits inside a barred beech cot with a removable gate and mismatched castor."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["beech-lacquered-aged","beech-slat","pine-slat-replacement","mattress-cover","cold-foam","castor-polyamide","castor-polyamide-black","castor-rubber","steel-zinc"]
NOTES=text(*["A sagging mattress sits inside a barred beech cot with a removable gate and mismatched castor.","Eine durchgelegene Matratze liegt im Buchenbett mit Schlupfsprossen und abweichender Rolle."])
DECISIONS=bilingual_decisions([["Closely spaced spindles and dark replacement castor.","Dichte Sprossen und dunkle Ersatzrolle."],["Spindles, frame and mattress hollow.","Sprossen, Rahmen und Matratzenmulde."],["Grouped bars retain the gate opening.","Gruppierte Sprossen lassen die Öffnung erkennen."],["Open barred volume with clear mattress plane.","Offener Gitterkörper mit deutlicher Liegefläche."]],["A sagging mattress sits inside a barred beech cot with a removable gate and mismatched castor.","Eine durchgelegene Matratze liegt im Buchenbett mit Schlupfsprossen und abweichender Rolle."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all base base W y/14 1 645,415,0,600,300 645,443,0,600,300
all mattress mattress W x/6 3 045,504,0,030,289 170,508,0,039,297 590,499,0,033,299 1030,506,0,037,297 1245,502,0,031,288
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))
    for tag,z in (("left",.325),("right",-.325)):
        b="bars-"+tag
        for rail,y in (("upper",.86),("lower",.175)):
            k.loft(rail+"-"+tag,b,"white","x",[(.018,y,z,.020,.019),(1.272,y,z,.020,.019)],e=6,z=(z+.021,1.273,y+.021),material=M[0])
        xs={"50":[.095,.172,.249,.326,.403,.480,.557,.634,.711,.788,.865,.942,1.019,1.096,1.173],"100":[.095,.190,.284,.378,.472,.565,.658,.751,.844,.937,1.030,1.123,1.203],"200":[.1,.23,.36,.49,.62,.75,.88,1.01,1.14],"500":[.11,.29,.47,.65,.83,1.01,1.19]}[s]
        for j,x in enumerate(xs):
            bone="slip-bars" if tag=="right" and .50<x<.78 else b
            k.loft(f"spindle-{tag}-{j}",bone,"white","y",[(x,.188,z,.010,.010),(x,.840,z,.010,.010)],e=2,z=(z+.011,x+.011,.841),material=M[1])
    for end,x in (("head",.020),("foot",1.270)):
        for y in (.174,.858):
            k.loft(f"end-{end}-{int(y*1000)}","bars-"+end,"white","z",[(x,y,-.325,.019,.019),(x,y,.325,.019,.019)],e=5,z=(.346,x+.020,y+.020),material=M[0])
        for j,z in enumerate((-.24,-.16,-.08,0,.08,.16,.24) if s in ("50","100") else (-.22,-.11,0,.11,.22)):
            k.loft(f"end-bar-{end}-{j}","bars-"+end,"white","y",[(x,.189,z,.010,.010),(x,.84,z,.010,.010)],e=2,z=(z+.011,x+.011,.841),material=M[1])
        for side,z in (("l",.325),("r",-.325)):
            tag=end[0]+side
            k.loft("post-"+tag,"frame","white","y",[(x,.065,z,.019,.019),(x,.874,z,.020,.020)],e=7,z=(z+.021,x+.021,.876),material=M[0])
            cx=x+(.010 if end=="head" else -.010)
            k.loft("roller-"+tag,"wheel-"+tag,"black","z",[(cx,.025,z-.012,.025,.025),(cx,.025,z+.012,.025,.025)],e=2,z=(z+.013,cx+.026,.052),material=M[6 if tag=="fr" else 7])
            k.loft("fork-"+tag,"castor-"+tag,"white","y",[(cx,.029,z,.013,.012),(x,.073,z,.015,.013)],e=3,z=(z+.015,x+.025,.075),material=M[8])
def draw(a,s):
    figure(Kit("used-baby-cot",a,None),s)
def model(m,s):
    figure(Kit("used-baby-cot",None,m),s)
