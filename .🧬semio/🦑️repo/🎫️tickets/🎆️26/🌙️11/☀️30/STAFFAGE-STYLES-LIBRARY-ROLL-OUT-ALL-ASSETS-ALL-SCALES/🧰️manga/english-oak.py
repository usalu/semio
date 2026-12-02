"""🖋️ A broad, spreading oak carries heavy lobed foliage over low, crooked lateral boughs and a deeply furrowed trunk."""
import os,sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["A broad, spreading oak carries heavy lobed foliage over low, crooked lateral boughs and a deeply furrowed trunk.","Eine breit ausladende Eiche trägt schweres gelapptes Laub über tief ansetzenden krummen Ästen und gefurchtem Stamm."])
DECISIONS=bilingual_decisions([["Kneed limbs, broad lobes and black bark furrows.","Geknickte Äste, breite Lappen und schwarze Rindenfurchen."],["The scaffold remains visible under the overlapping crown.","Das Astgerüst bleibt unter dem überlappenden Kronendach sichtbar."],["The crown spreads well beyond the thick trunk.","Die Krone ragt weit über den kräftigen Stamm hinaus."],["Low fork and wide, irregular canopy.","Tiefe Gabel und breites unregelmäßiges Kronendach."]],["A broad, spreading oak carries heavy lobed foliage over low, crooked lateral boughs and a deeply furrowed trunk.","Eine breit ausladende Eiche trägt schweres gelapptes Laub über tief ansetzenden krummen Ästen und gefurchtem Stamm."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
def figure(k,s):
    for bone,x,y,t,r,q in (("root-plate",0,0,.49,.79,.55),("trunk",0,.44,3.46,.57,.45),("trunk-upper",.03,3.39,6.24,.45,.32),("leader",-.07,6.18,8.65,.32,.23),("leader-top",.07,8.59,14.12,.23,.076)):
        k.loft(bone,bone,"black","y",[(x,y,0,r,r*.91),(x+.05,t,0,q,q*.91)],e=2.2,z=0,material="oak-bark")
        if s!="500":
            k.loft("lit-bark-"+bone,bone,"white","y",[(x-r*.26,y,r*.25,r*.65,r*.66),(x+.05-q*.36,t,q*.20,q*.55,q*.61)],e=1.67,z=.2,material="oak-bark",role="texture")
    if s=="500":
        pads=[("w-low",-5.32,8.27,1.02,4.37,5.15,5.82),("e-low",4.66,8.89,-.62,4.50,5.02,5.29),("n-low",.58,9.78,4.10,5.33,4.08,4.79),("s-low",-.98,9.91,-3.78,5.84,3.92,4.63),("top",-.12,13.09,-.11,5.23,4.76,4.23)]
    else:
        pads=[("w-low",-7.32,7.77,2.0,2.37,2.18,2.32),("e-low",7.01,8.05,-.38,2.15,2.28,2.25),("n-low",2.63,8.58,5.92,2.52,2.25,2.41),("s-low",-3.30,8.53,-5.56,2.47,2.15,2.34),("w-mid",-5.65,11.44,-3.61,2.73,2.59,2.53),("e-mid",5.21,11.66,3.62,2.70,2.53,2.59),("nw-mid",-3.43,12.4,5.0,2.51,2.40,2.49),("se-mid",3.0,12.78,-4.88,2.46,2.37,2.27),("leader-s",-1.56,13.58,-3.39,2.72,2.42,2.45),("leader-w",-3.41,14.10,.61,2.52,2.45,2.34),("leader-e",3.31,14.41,.2,2.39,2.21,2.11),("leader-n",1.24,14.53,2.81,2.47,2.34,2.14),("top",.18,15.10,0,2.86,2.72,2.21)]
    for i,(tag,x,y,z,rx,rz,h) in enumerate(pads):
        bone="fol-"+tag
        if tag!="top" and not tag.startswith("leader"):
            limb="limb-"+tag;br="br-"+tag
            k.cone("elbow-"+tag,limb,"black",k.frames[limb]["o"],k.frames[br]["o"],.29,.17,z=0,material="oak-wood",role="body")
            if s!="500":k.cone("branch-"+tag,br,"black",k.frames[br]["o"],(x,y+.12,z),.17,.063,z=0,material="oak-wood",role="body")
        elif tag.startswith("leader"):
            br="br-"+tag;k.cone("spire-"+tag,br,"black",k.frames[br]["o"],(x,y+.1,z),.16,.045,z=0,material="oak-wood",role="body")
        k.loft("mass-"+tag,bone,"black" if s!="500" or i in (0,3) else "white","y",[(x+.10,y-.76*h,z+.03,.45*rx,.43*rz),(x,y,z,rx,rz),(x-.10,y+(.52 if s=="500" else .19)*h,z-.12,.87*rx,.85*rz),(x-.16,y+(h if s=="500" else .34*h),z-.13,.27*rx,.24*rz)],e=2.14,z=(z+rz,x+rx,y+h),material="oak-leaf-shade")
        if s=="500":continue
        k.loft("light-"+tag,bone,"white","y",[(x-.18,y-.4*h,z-.10,.51*rx,.54*rz),(x-.15,y+.06*h,z-.10,.88*rx,.89*rz),(x-.17,y+.58*h,z-.15,.77*rx,.74*rz),(x-.16,y+h,z-.13,.22*rx,.21*rz)],e=1.99,z=(z+rz+.02,x+rx+.02,y+h+.02),material="oak-leaf-sun")
        scallops=((-0.45,.31),(.37,.43),(.52,-.23),(-.27,-.49),(-.06,.53)) if s=="50" else ((-.44,.31),(.37,.42),(.43,-.26)) if s=="100" else ((-.43,.31),)
        for j,(u,v) in enumerate(scallops):
            k.loft(f"lobe-{tag}-{j}",bone,"tone-light" if j==1 else "white","y",[(x+rx*u,y+.10*h,z+rz*v,.31*rx,.30*rz),(x+rx*u,y+.37*h,z+rz*v,.42*rx,.40*rz),(x+rx*u-.09,y+.74*h,z+rz*v,.16*rx,.18*rz)],e=1.82,z=(z+rz+.04,x+rx+.04,y+h+.03),material="oak-leaf-sun")
def draw(a,s):
    figure(Kit("english-oak",a,None),s)
def model(m,s):
    figure(Kit("english-oak",None,m),s)
