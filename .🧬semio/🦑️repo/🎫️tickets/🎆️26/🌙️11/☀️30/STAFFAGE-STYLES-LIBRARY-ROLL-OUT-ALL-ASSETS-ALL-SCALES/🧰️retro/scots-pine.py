"""🌲 Russet upper bole and asymmetric parasol plates of Scots pine."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-26-study"
SLUG="scots-pine"
PLATES=[("w3",-2.7,13.3,1.64,2.38,1.64),("e3",3.0,14.3,-1.93,2.48,1.64),("w1",-2.90,16.9,-1.89,3.04,2.05),("e1",3.10,17.90,1.99,2.99,1.93),("w2",-1.41,19.0,1.70,2.55,1.78),("e2",1.59,19.9,-1.98,2.43,1.79),("top",-.09,20.4,0,2.17,1.85)]

def parasol(s,scales,fringes,cones):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.24,100:.20,200:.15,500:.10}[s])
    f.stack("ground-flare","trunk-1" if s==500 else "root-plate",[(0,0,.49,.42,4),(.17,.01,.37,.31,4),(.51,-.008,.29,.26,4)],"brown-black","pine-bark-lower",1)
    for b,a,end,rx,rt,tone,mat in [("trunk-1",.36,7.44,.32,.25,"brown-black","pine-bark-lower"),("trunk-2",7.36,13.45,.26,.18,"burnt-orange-flat","pine-bark-upper"),("trunk-3",13.36,17.65,.20,.14,"burnt-orange-flat","pine-bark-upper"),("leader",17.56,20.49,.15,.058,"mustard-flat","pine-bark-upper")]:
        f.stack("bole-"+b,b,[(a,-.015,rx,rx*.92,4),((a+end)*.5,-.097,rx*.86,rx*.82,4),(end,-.06,rt,rt*.94,4)],tone,mat,1.2)
    for j,y in enumerate(scales):
        x=-.09 if j%2 else .019;z=.21 if y<7.4 else .18
        f.slab("peeling-bark-"+str(j),"trunk-1" if y<7.4 else "trunk-2",[(x-.13,y),(x-.04,y+.44),(x+.11,y+.48),(x+.06,y+.18)],z-.053,z+.03,"burnt-orange-flat" if y<7.4 else "mustard-flat","pine-bark-upper",1.4)
    for b,x,y in [("stub-w",-.82,5.60),("stub-e",.74,6.6)]:
        f.path("broken-"+b,b,[(0,y,0,.12),(x*.55,y+.18,.08,.096),(x,y+.30,.02,.036)],"brown-black","pine-wood",1.4,slender=True)
    for i,(tag,x,y,z,rx,rz) in enumerate(PLATES):
        b="pl-"+tag
        if tag!="top":
            branch="limb-"+tag;foot=f.rest[branch]["o"]
            f.path("sweeping-arm-"+tag,branch,[(*foot,.184),(x*.49,foot[1]+.28,z*.43,.14),(x*.77,y-.51,z*.79,.09),(x,y,z,.052)],"burnt-orange-flat","pine-bark-upper",1.65,slender=True)
        f.stack("canopy-plate-"+tag,b,[(y-.59,x-.21,.43*rx,.39*rz,3),(y-.20,x-.12,.87*rx,.85*rz,4),(y+.39,x,rx,rz,4),(y+1.01,x+.09,.81*rx,.82*rz,3),(y+(1.77 if tag=="top" else 1.33),x+.17,.30*rx,.33*rz,3)],"teal-flat" if i%3!=1 else "mustard-flat","pine-needles-shade",2+i*.08,zc=z)
        if i in fringes:
            f.orb("sunward-pad-"+tag,b,(x-.28*rx,y+.82,z+.24*rz),(.67*rx,.58,.66*rz),"mustard-flat","pine-needles-sun",2.05+i*.08,steps=12 if s<=100 else 8)
        if i in cones:
            for j,dx in enumerate([-.30,.15,.37] if s==50 else [-.21,.22]):
                f.orb(f"needle-bud-{tag}-{j}",b,(x+dx*rx,y+.47+.13*j,z+.81*rz),(.12,.22,.11),"burnt-orange-flat","pine-needles-sun",3.1,steps=8)
    ch=decisions(("Scots pine with bare lower bole, orange upper bark and flat-topped foliage.","Waldkiefer mit kahlem Unterstamm, orangefarbener Rinde und flachen Kronentellern."),("Six sweeping limbs support staggered needle platforms.","Sechs geschwungene Äste tragen versetzte Nadelpolster."),(f"{len(scales)} bark scales and {len(fringes)} gold pads.",f"{len(scales)} Rindenschuppen und {len(fringes)} goldene Polster."),("Individual needle pairs are omitted.","Einzelne Nadelpaare entfallen."))
    f.write(ch,ch,{"en":"Scots pine with rusty shaft and asymmetric umbrella crown.","de":"Waldkiefer mit rostrotem Stamm und asymmetrischer Schirmkrone."} if s==50 else None)

if __name__=="__main__":
    parasol(50,[1.3,2.6,4.2,5.6,7.75,8.94,10.05,11.28,12.42],[0,1,2,3,4,5,6],[0,1,2,3,4,5,6])
    parasol(100,[2.1,4.4,6.2,8.5,10.3,12.12],[0,1,2,3,5,6],[0,2,4,6])
    parasol(200,[3.2,6.1,9.3,11.8],[1,2,4,6],[])
    parasol(500,[5.8,10.7],[2,5],[])
