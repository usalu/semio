"""🖋️ Four bright splayed legs and a circular footrest support a revolving upholstered seat with a low crescent back."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["chrome-steel","pu-leatherette","hr-foam","birch-plywood","rubber"]
NOTES=text(*["Four bright splayed legs and a circular footrest support a revolving upholstered seat with a low crescent back.","Vier gespreizte Chrombeine und ein runder Fußring tragen einen drehbaren Polstersitz mit niedriger Sichellehne."])
DECISIONS=bilingual_decisions([["Foot caps, chrome highlights, pad seam and curved back.","Fußkappen, Chromlichter, Polsternaht und gebogene Lehne."],["Chrome ring and a double-edge upholstered pad.","Chromring und doppelt gesäumtes Polster."],["Eight-sided ring and low crescent back.","Achteckiger Fußring und niedrige Sichellehne."],["Six ring segments and heavy seat outline.","Sechs Ringsegmente und kräftige Sitzkontur."]],["Four bright splayed legs and a circular footrest support a revolving upholstered seat with a low crescent back.","Vier gespreizte Chrombeine und ein runder Fußring tragen einen drehbaren Polstersitz mit niedriger Sichellehne."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all mount frame K y/2 0 0,642,0,081,081 0,686,0,086,086
all board seat W y/2 3 0,686,0,195,195 0,703,0,200,200
all pad pad W y/2 1 0,698,0,195,195 0,717,0,207,207 0,742,0,199,199 0,750,0,175,175
50/100 piping pad K y/2 1 0,710,0,208,208 0,717,0,209,209
50 underpad seat L y/2 2 0,693,0,200,200 0,699,0,201,201
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))
    for tag,x,z in [("fl",.177,.172),("fr",.177,-.172),("bl",-.177,.172),("br",-.177,-.172)]:
        k.cone("leg-"+tag,"frame","white",(x,.015,z),(x*.59,.674,z*.59),.014,.011,z=(z+.015,x+.015,.674),material=M[0],role="body")
        if s in ("50","100"):k.cone("cap-"+tag,"frame","black",(x,.014,z),(x,.034,z),.014,.014,z=(z+.018,x+.018,.035),material=M[4],role="body")
    count={"50":20,"100":14,"200":8,"500":6}[s];radius=.236
    for i in range(count):
        angles=[0,.79,math.pi/2,math.pi,3.93,3*math.pi/2] if s=="500" else [2*math.pi*j/count for j in range(count)];a=angles[i];b=angles[(i+1)%count]
        k.cone(f"ring-{i}","frame","white",(radius*math.cos(a),.265,radius*math.sin(a)),(radius*math.cos(b),.265,radius*math.sin(b)),.013,.013,z=(radius*max(math.sin(a),math.sin(b))+.013,radius*max(math.cos(a),math.cos(b))+.013,.279),material=M[0],role="body")
    for j,(x,z) in enumerate(((.168,.166),(-.168,.166),(.168,-.166),(-.168,-.166))):
        k.cone(f"stay-{j}","frame","black",(x*.86,.265,z*.86),(x,.265,z),.008,.008,z=(z+.01,x+.01,.276),material=M[0],role="body")
    for j,(x,z) in enumerate(((-.141,-.109),(-.141,.109))):
        k.cone(f"back-post-{j}","backrest","black",(x,.700,z),(x-.019,.831,z),.010,.010,z=(z+.011,x+.011,.84),material=M[0],role="body")
    k.loft("crescent","backrest","white","z",[(-.143,.803,-.155,.014,.025),(-.178,.817,-.100,.018,.048),(-.188,.819,0,.020,.051),(-.178,.817,.100,.018,.048),(-.143,.803,.155,.014,.025)],e=2.65,z=(.156,-.122,.87),material=M[1])
def draw(a,s):
    figure(Kit("bar-stool",a,None),s)
def model(m,s):
    figure(Kit("bar-stool",None,m),s)
