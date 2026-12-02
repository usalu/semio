"""🖋️ Four cane heads carry stiff, sword-like pointed yucca rosettes at staggered heights."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
VOLUME_ONLY=["50","100","200","500"]
M=["yucca-leaf","yucca-stem"]
NOTES=text(*["Four cane heads carry stiff, sword-like pointed yucca rosettes at staggered heights.","Vier Schöpfe tragen steife schwertförmige Yuccarosetten auf gestaffelten Stämmen."])
DECISIONS=bilingual_decisions([["Ribbed outer swords and narrow upright hearts.","Gerippte äußere Schwerter und schmale aufrechte Herzen."],["Eight major swords per crown.","Acht große Schwerter je Krone."],["Six strong blades and a central spear.","Sechs kräftige Blätter und ein Mittelspeer."],["Four primary swords and a spear.","Vier Hauptblätter und ein Speer."]],["Four cane heads carry stiff, sword-like pointed yucca rosettes at staggered heights.","Vier Schöpfe tragen steife schwertförmige Yuccarosetten auf gestaffelten Stämmen."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
all basal foot K y/1.76 1 0,0,0,151,140 0,190,0,122,110 0,520,0,96,92
all bole trunk W y/1.83 1 0,460,0,107,99 0,1100,0,084,080 0,1200,0,071,067
"""
def figure(k,s):
    plates(k,s,M,PLATES)
    tips={"a":[(1,1.005,2.01,.22),(2,-.25,2.08,.60),(3,.34,2.04,-.48),(4,.55,2.09,.882),(5,-.31,2.17,.08),(6,.81,2.23,-.16),(7,-.02,2.40,.61),(8,.16,2.48,-.29),(9,.60,2.55,.55),(10,-.04,2.64,.27)],"b":[(1,-.28,1.83,.77),(2,-.977,1.88,-.04),(3,.44,1.85,-.13),(4,-.68,1.93,.55),(5,-.27,1.94,-.61),(6,.31,2.11,.48),(7,-.71,2.13,.14),(8,.08,2.24,-.36),(9,-.30,2.34,.40),(10,-.44,2.40,-.20)],"c":[(1,-.46,1.65,.18),(2,.09,1.62,-.932),(3,.56,1.67,.11),(4,-.59,1.77,-.32),(5,.53,1.85,-.55),(6,-.18,1.96,.21),(7,-.10,2.02,-.66),(8,.44,2.04,-.09),(9,-.39,2.09,-.16),(10,.25,2.17,-.53)],"d":[(1,-.57,2.18,-.21),(2,.64,2.24,-.30),(3,-.13,2.27,.62),(4,-.28,2.32,-.58),(5,.61,2.42,.28),(6,-.43,2.49,.12),(7,.31,2.57,-.39),(8,.11,2.66,.35),(9,-.18,2.71,-.21),(10,.24,2.75,.13)]}
    for tag,leaves in tips.items():
        a="stem-"+tag;b="head-"+tag;x,y,z=k.frames[b]["o"]
        k.cone("cane-"+tag,a,"black",tuple(k.frames[a]["o"]),(x,y+.05,z),.084,.062,z=(z+.08,x+.08,y+.05),material=M[1])
        hi={"a":2.71,"b":2.47,"c":2.24,"d":2.862}[tag]
        k.loft("spear-"+tag,b,"white","y",[(x,y,z,.044,.035),(x+.012,y+.24,z+.016,.061,.041),(x+.043,hi,z+.051,.002,.002)],e=1.38,z=(z+.09,x+.09,hi),material=M[0])
        for i,tx,ty,tz in leaves[:{"50":10,"100":8,"200":6,"500":4}[s]]:
            bone=f"leaf-{tag}-{i:02}";bx,by,bz=k.frames[bone]["o"]
            w={"50":.045,"100":.050,"200":.055,"500":.069}[s];pts=[(bx,by,bz,.021,.022),(bx+.29*(tx-bx),by+.114+(ty-by)*.32,bz+.29*(tz-bz),w,w*.71),(bx+.66*(tx-bx),by+.093+(ty-by)*.69,bz+.66*(tz-bz),w*.70,w*.43),(tx,ty,tz,.002,.002)]
            ax="x" if abs(tx-bx)>abs(tz-bz) else "z";idx=0 if ax=="x" else 2
            k.loft(f"blade-{tag}-{i}",bone,"white" if i%3 else "black",ax,sorted(pts,key=lambda v:v[idx]),e=1.44,z=(max(bz,tz)+w,max(bx,tx)+w,max(by,ty)+.11),material=M[0])
            if s=="50":
                k.cone(f"rib-{tag}-{i}",bone,"black",pts[1][:3],pts[2][:3],.009,.003,z=(max(bz,tz)+w+.01,max(bx,tx)+w+.01,max(by,ty)+.12),material=M[0])
def draw(a,s):
    figure(Kit("yucca",a,None),s)
def model(m,s):
    figure(Kit("yucca",None,m),s)
