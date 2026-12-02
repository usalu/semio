"""🖋️ Seven upright stems bear heart-shaped leaf clumps and tall terminal lilac panicles."""
import os,sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["Seven upright stems bear heart-shaped leaf clumps and tall terminal lilac panicles.","Sieben aufrechte Triebe tragen herzförmige Blattbüschel und endständige hohe Blütenrispen."])
DECISIONS=bilingual_decisions([["Separate buds articulate the tapered flower clusters.","Einzelne Knospen gliedern die spitzen Blütenrispen."],["Panicles stand above paired leaves.","Rispen stehen über paarigen Blättern."],["Terminal flower cones keep the crown jagged.","Endständige Blütenkegel geben der Krone Zacken."],["Three white flower points rise over dark foliage.","Drei helle Blütenspitzen stehen über dunklem Laub."]],["Seven upright stems bear heart-shaped leaf clumps and tall terminal lilac panicles.","Sieben aufrechte Triebe tragen herzförmige Blattbüschel und endständige hohe Blütenrispen."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
def figure(k,s):
    branches=[(1,1.0,2.88,.60,.79,.78,.62),(2,-.73,2.78,1.04,.81,.72,.72),(3,-1.00,2.92,-.98,.80,.69,.66),(4,.74,2.80,-.69,.75,.70,.70),(5,.10,3.14,.11,.73,.77,.954),(6,1.01,2.62,.32,.78,.73,.69),(7,-1.07,2.61,-.30,.73,.74,.66)]
    if s=="500":
        profile(k,"stools","root-plate","K","y","lilac-bark","0,0,0,140,130 0,410,0,220,220 0,1560,0,510,490",exp=1.6)
        profile(k,"foliage","f-core-low","K","y","lilac-leaf-shade","0,680,0,310,350 -20,1600,25,1340,1260 -15,2350,40,1786,1710 -12,2850,30,1600,1550 0,3360,0,950,980",exp=1.9)
        profile(k,"light","f-core-up","W","y","lilac-leaf-sun","-130,1510,-110,910,840 -115,2300,-85,1510,1470 -90,2850,-80,1390,1320 -30,3470,-30,550,650",exp=1.94)
        for tag,x,y,z,w,h in ((1,.91,2.96,.68,.39,.66),(3,-1.02,2.94,-.93,.36,.63),(5,.10,3.12,.11,.42,.975)):
            k.loft("bloom"+str(tag),f"f-s{tag}-top","white","y",[(x,y,z,w*.63,w*.61),(x,y+.2*h,z,w,w*.90),(x+.07,y+h,z-.02,.02,.02)],e=1.8,z=5,material="lilac-flower")
        return
    for i,x,y,z,rx,rz,h in branches:
        a=f"s{i}-a";b=f"s{i}-b";bone=f"f-s{i}-top";ox,_,oz=k.frames[a]["o"];junction=k.frames[b]["o"]
        k.cone("cane-"+str(i),a,"black",(ox,.026,oz),junction,.035,.027,z=0,material="lilac-bark",role="body")
        k.cone("twig-"+str(i),b,"black",junction,(x,y+.15,z),.029,.013,z=0,material="lilac-wood",role="body")
        k.loft("heart-"+str(i),bone,"black","y",[(x*.68,y-1.11,z*.68,.25*rx,.26*rz),(x,y-.23,z,rx,rz),(x-.03,y+.03,z-.03,.57*rx,.55*rz),(x-.06,y+.14,z-.05,.21*rx,.23*rz)],e=1.77,z=(z+rz,x+rx,y+.5),material="lilac-leaf-shade")
        k.loft("leaves-"+str(i),bone,"white","y",[(x*.84-.09,y-.68,z*.85-.06,.43*rx,.40*rz),(x-.08,y-.17,z-.05,.79*rx,.80*rz),(x-.10,y+.21,z-.08,.66*rx,.63*rz),(x-.06,y+.45,z-.05,.22*rx,.24*rz)],e=1.58,z=(z+rz+.02,x+rx+.02,y+.51),material="lilac-leaf-sun")
        k.loft("panicle-"+str(i),bone,"tone-light","y",[(x,y+.12,z,.14,.12),(x+.01,y+.31,z,.24,.21),(x+.045,y+h*.76,z-.015,.14,.13),(x+.08,y+h,z-.023,.016,.018)],e=1.82,z=(z+rz+.03,x+rx+.03,y+h),material="lilac-flower")
        for j,(u,v) in enumerate(((-.16,.06),(.11,.12),(.01,-.16),(.12,-.07),(-.07,.14),(.02,.07)) if s=="50" else ((-.15,.06),(.10,.12),(.01,-.16)) if s=="100" else ()):
            yy=y+.24+j*.043
            k.loft(f"floret-{i}-{j}",bone,"white","y",[(x+u,yy,z+v,.07,.07),(x+u,yy+.072,z+v,.105,.094),(x+u+.02,yy+.161,z+v-.01,.018,.02)],e=1.71,z=(z+rz+.04,x+rx+.04,y+h+.01),material="lilac-flower")
def draw(a,s):
    figure(Kit("common-lilac",a,None),s)
def model(m,s):
    figure(Kit("common-lilac",None,m),s)
