"""🖋️ Five rolling spokes hold a gas lift, a dished seat and a reclining upholstered back."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["pa-plastic","steel-painted","fabric-upholstery","rubber"]
NOTES=text(*["Five rolling spokes hold a gas lift, a dished seat and a reclining upholstered back.","Fünf rollende Ausleger tragen Gasfeder, Sitzmulde und eine neigbare Polsterlehne."])
DECISIONS=bilingual_decisions([["Double castors, lift lever and upholstered seams.","Doppelrollen, Gasfederhebel und Polsternähte."],["Castor forks and a crescent back cushion.","Rollengabeln und leicht gebogenes Lehnenpolster."],["Five rolling feet and dark lift column.","Fünf Rollenfüße und dunkle Hubsäule."],["Broad upholstered back and five dark castors.","Breite Polsterlehne und fünf dunkle Rollen."]],["Five rolling spokes hold a gas lift, a dished seat and a reclining upholstered back.","Fünf rollende Ausleger tragen Gasfeder, Sitzmulde und eine neigbare Polsterlehne."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all hub base K y/2 0 0,065,0,049,049 0,109,0,053,053
all sleeve column-sleeve K y/2 1 0,089,0,034,034 0,278,0,034,034
all piston column W y/2 1 0,110,0,024,024 0,352,0,024,024
all pan seat K y/3.3 0 0,330,0,198,200 0,352,0,229,224 013,371,0,241,231
all cushion seat W y/3.4 2 009,360,0,230,221 014,380,0,245,233 013,419,0,239,227 004,433,0,207,204
all spine backrest K y/3 1 -188,362,0,025,043 -215,488,0,023,036 -260,693,0,022,038
all back backrest W y/3.1 2 -234,526,0,031,177 -249,595,0,042,218 -277,785,0,044,235 -303,952,0,038,219 -305,1003,0,026,171
50/100 rim seat K y/3.5 0 011,365,0,239,228 013,372,0,243,232
50/100/200 back-seam backrest K y/3.2 2 -262,659,0,041,215 -264,668,0,042,217
"""
def figure(k,s):
    for row in PLATES.strip().splitlines():
        scales,id,bone,ink,axis,slot,sections=row.strip().split(maxsplit=6)
        if scales!="all" and s not in scales.split("/"):continue
        ax,_,e=axis.partition("/")
        for suffix,sign in ((("n",-1),("f",1)) if "%" in bone else (("",1),)):
            profile(k,id+("-"+suffix if suffix else ""),bone.replace("%",suffix),ink if ink!="B" else ("W" if sign>0 else "K"),ax,M[int(slot)],sections,sign,exp=float(e or 2))
    spokes=[("front",.300,0),("side-a",.093,.285),("side-b",.093,-.285),("back-a",-.243,.176),("back-b",-.243,-.176)]
    for tag,x,z in spokes:
        b="arm-"+tag;f="swivel-"+tag;c="castor-"+tag;ax="x" if abs(x)>abs(z) else "z";idx=0 if ax=="x" else 2
        pts=[(0,.095,0,.026,.031),(x*.65,.070,z*.65,.018,.024),(x,.048,z,.014,.020)]
        k.loft("spoke-"+tag,b,"black",ax,sorted(pts,key=lambda v:v[idx]),e=2.2,z=(max(z,0)+.03,max(x,0)+.03,.12),material=M[0])
        k.loft("fork-"+tag,f,"white","y",[(x-.012,.023,z,.021,.015),(x,.051,z,.017,.016)],e=2.5,z=(z+.02,x+.021,.055),material=M[1])
        for j,dz in enumerate((-.018,.018) if s in ("50","100") else (0,)):
            w=.009 if s in ("50","100") else .020;zc=z+dz
            k.loft(f"roller-{tag}-{j}",c,"black","z",[(x-.02,.025,zc-w,.022,.023),(x-.02,.025,zc,.025,.025),(x-.02,.025,zc+w,.022,.023)],e=1.94,z=(zc+w,x+.008,.051),material=M[3])
    for tag,sg in (("l",-1),("r",1)):
        k.loft("rest-post-"+tag,"seat","black","y",[(.002,.363,.217*sg,.024,.016),(-.016,.581,.277*sg,.021,.014)],e=2.5,z=(.28*sg,.034,.59),material=M[0])
        k.loft("armrest-"+tag,"seat","white","x",[(-.124,.590,.291*sg,.015,.029),(-.08,.601,.295*sg,.020,.035),(.112,.599,.295*sg,.019,.035),(.157,.592,.290*sg,.013,.026)],e=2.6,z=(.331,.159,.622),material=M[0])
    if s=="50":
        k.cone("lever","seat","black",(.023,.333,-.13),(.132,.319,-.23),.009,.013,z=(.34,.17,.35),material=M[1],role="body")
def draw(a,s):
    figure(Kit("office-swivel-chair",a,None),s)
def model(m,s):
    figure(Kit("office-swivel-chair",None,m),s)
