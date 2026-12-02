"""🖋️ Six jointed canes fan out under sprays of narrow, pointed leaves."""
import os,sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["Six jointed canes fan out under sprays of narrow, pointed leaves.","Sechs gegliederte Halme fächern sich unter schmalen spitzen Blättern auf."])
DECISIONS=bilingual_decisions([["Pale internodes, black collars and overlapping leaf sprays.","Helle Internodien, schwarze Knoten und überlappende Blattschöpfe."],["Long lanceolate leaves surround the jointed stems.","Lange lanzettliche Blätter umgeben die gegliederten Halme."],["A few dark leaves counter the white lance shapes.","Einige dunkle Blätter heben sich von hellen Lanzetten ab."],["Six tapering canes and crown fans.","Sechs verjüngte Halme mit Blattfächern."]],["Six jointed canes fan out under sprays of narrow, pointed leaves.","Sechs gegliederte Halme fächern sich unter schmalen spitzen Blättern auf."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
def figure(k,s):
    stems=[(-.60,.25,-.66,1.04,.33,-.80,2.04,.40,-.98,2.87,.47,-.99,3.83,.49),(-.28,-.28,-.29,1.26,-.34,-.31,2.48,-.39,-.33,3.49,-.44,-.36,4.534,-.46),(.02,.12,.05,1.15,.16,.13,2.26,.21,.23,3.18,.24,.34,4.10,.29),(.32,-.22,.40,.98,-.28,.57,1.93,-.34,.80,2.71,-.39,.96,3.55,-.42),(.62,.20,.69,.81,.25,.84,1.59,.30,1.04,2.25,.34,1.27,2.94,.39),(-.82,-.10,-.86,.67,-.16,-.96,1.32,-.23,-1.08,1.86,-.28,-1.23,2.54,-.31)]
    if s=="500":
        for tag,x,z,tx,tz,foot,peak,l,r,n,f in ((1,-.60,.25,-.98,.47,2.86,3.83,-1.44,-.38,.885,.10),(2,-.28,-.28,-.33,-.44,3.49,4.54,-.84,.12,-.14,-.81),(3,.02,.12,.23,.24,3.18,4.11,-.26,.80,.69,-.13),(4,.32,-.22,.80,-.39,2.71,3.56,.38,1.34,.04,-.77),(5,.62,.20,1.04,.34,2.25,2.94,.56,1.50,.79,-.08),(6,-.82,-.10,-1.08,-.28,1.86,2.56,-1.43,-.54,-.03,-.64)):
            k.loft("wand"+str(tag),f"culm-{tag}-a","black","y",[(x,0,z,.037,.036),(tx,foot,tz,.018,.018)],e=2,z=0,material="bamboo-culm")
            k.loft("fan"+str(tag),f"fol-{tag}","white" if tag%2 else "black","y",[(tx,foot-.08,tz,.04,.05),((l+r)*.5,foot+.22,(n+f)*.5,(r-l)*.5,(n-f)*.5),(tx-.03,foot+.45,tz,.19,.15),(tx+.05,peak,tz,.004,.004)],e=1.15,z=(tz+.3,tx+.3,peak),material="bamboo-leaf")
        return
    for i,(x,z,b,h,q,c,j,r,d,t,u,e,peak,v) in enumerate(stems,1):
        for tag,(a,y0,z0),(f,y1,z1),w in zip(("a","b","c"),((x,0,z),(b,h,q),(c,j,r)),((b,h,q),(c,j,r),(d,t,u)),(.032,.025,.018)):
            bone=f"culm-{i}-{tag}"
            k.loft(bone,bone,"black" if s=="500" else "white","y",[(a,y0,z0,w,w),(f,y1,z1,w*.75,w*.75)],e=2,z=(z0,a,y1),material="bamboo-culm")
            if s in ("50","100"):
                k.loft("node-"+bone,bone,"black","y",[(f,y1-.045,z1,w*1.16,w*1.16),(f,y1+.007,z1,w*1.12,w*1.12)],e=2,z=(z1+.1,f+.1,y1+.01),material="bamboo-culm")
        bone=f"fol-{i}"
        k.cone("wand"+str(i),bone,"black",(d,t,u),(e,peak,v),.018,.002,z=t,material="bamboo-culm",role="body")
        left=(-1.475,-.80,-.39,.32,.50,-1.46)[i-1];right=(-.29,.23,.90,1.48,1.49,-.53)[i-1]
        near=(.881,-.05,.72,.01,.79,.07)[i-1];far=(.13,-.838,-.19,-.80,-.02,-.64)[i-1]
        fans=[(left,t+.29,u-.04),(right,t+.34,u+.04),(e,peak,v),(d-.09,t+.51,far),(d+.08,t+.38,near)]
        if s in ("50","100"):
            fans.extend([((left+d)*.5,t+.58,far+.06),((right+d)*.5,t+.65,near-.08),(d-.21,t+.16,near-.04)])
        if s=="50":
            fans.extend([(left+.05,t-.02,u-.08),(right-.03,t+.13,u+.13),(d-.17,t+.73,u-.09),(d+.14,t+.57,u+.13)])
        for kx,(tx,ty,tz) in enumerate(fans):
            h0=t+.07+(kx%3)*.10
            px=(d+tx)*.5;py=(h0+ty)*.5;pz=(u+tz)*.5
            w={"50":.067,"100":.077,"200":.089,"500":.104}[s]
            k.loft(f"lance-{i}-{kx}",bone,("white","black","white","tone-light","white")[kx%5],"y",[(d,h0,u,.014,.013),(px,py,pz,w,w*.49),(tx,ty,tz,.002,.002)],e=1.28,z=(max(u,tz)+w,max(d,tx)+w,ty),material="bamboo-leaf")
def draw(a,s):
    figure(Kit("bamboo-clump",a,None),s)
def model(m,s):
    figure(Kit("bamboo-clump",None,m),s)
