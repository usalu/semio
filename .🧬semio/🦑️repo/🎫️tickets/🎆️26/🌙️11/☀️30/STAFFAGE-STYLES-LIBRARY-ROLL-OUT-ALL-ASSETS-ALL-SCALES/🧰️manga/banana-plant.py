"""🖋️ White paddle leaves split into black-backed streamers over sheathed stems and two suckers."""
import os,sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["White paddle leaves split into black-backed streamers over sheathed stems and two suckers.","Helle Paddelblätter teilen sich in schwarz hinterlegte Fahnen über Scheinstamm und zwei Schösslingen."])
DECISIONS=bilingual_decisions([["Ragged blades, hard midribs and overlapping stem sheaths.","Zerfetzte Blattflächen, harte Mittelrippen und überlappende Scheiden."],["Wide leaf paddles with a single dark rib.","Breite Blattpaddel mit einer dunklen Rippe."],["Bright paddles against the hanging dead leaf.","Helle Paddel vor dem hängenden Totblatt."],["Black stem and open fan with two small basal shoots.","Schwarzer Stamm und offener Fächer mit zwei Basistrieben."]],["White paddle leaves split into black-backed streamers over sheathed stems and two suckers.","Helle Paddelblätter teilen sich in schwarz hinterlegte Fahnen über Scheinstamm und zwei Schösslingen."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
def figure(k,s):
    for bone,x,y,z,xt,yt,zt,r,t in (("root-plate",0,-.013,0,0,.26,0,.20,.16),("pstem-1",0,.23,0,0,1.87,0,.17,.13),("pstem-2",0,1.83,0,-.02,3.23,0,.134,.102),("crown",-.02,3.17,0,-.02,3.65,0,.11,.075),("sk1-stem",.36,.02,-.20,.50,1.36,-.30,.105,.07),("sk2-stem",-.30,.02,.24,-.39,.66,.29,.085,.047)):
        k.loft(bone,bone,"black" if s=="500" else "white","y",[(x,y,z,r,r*.86),(xt,yt,zt,t,t*.87)],e=2.1,z=(z+r,x+r,yt),material="banana-pseudostem")
        if s in ("50","100"):
            k.loft("sheath-"+bone,bone,"black","y",[(x+r*.45,y,z+r*.39,r*.42,r*.45),(xt+t*.52,yt-.08,zt+t*.36,t*.16,t*.25)],e=1.6,z=(z+r+.01,x+r+.01,yt+.01),role="texture",material="banana-pseudostem")
    leaves=[("lf-r1",1,1.42,.366),("lf-r2",1,1.42,.365),("lf-l1",1,1.43,.373),("lf-r3",1,1.39,.365),("lf-l2",1,1.39,.354),("lf-r4",1,1.39,.330),("lf-l3",.95,1.29,.336),("lf-l4",.95,1.29,.318),("lf-r5",.90,1.09,.289),("dl-r1",.55,.74,.180),("dl-l1",.55,.74,.162),("sa-l1",.42,.61,.143),("sa-r1",.42,.61,.143),("sa-l2",.42,.61,.146),("sb-r1",.28,.39,.093),("sb-l1",.28,.39,.10)]
    for i,(tag,l,t,w) in enumerate(leaves):
        dead=tag.startswith("dl");ink="black" if dead else "tone-light" if i in (0,3,7,12) else "white"
        mat="dead-banana-leaf" if dead else "banana-leaf"
        k.limb(tag+"-rib",tag+"a","black",[(0,0,0,.032,w*.07),(l,0,0,.019,w*.07)],z=(.01*i,.01*i,3),material=mat)
        k.limb(tag+"-heel",tag+"a",ink,[(l*.38,0,0,.022,w*.07),(l*.78,.025,0,.037,w*.60),(l,0,0,.030,w*.76)],z=(.01*i+.001,.01*i+.001,3.1),e=1.52,material=mat)
        if s=="50":
            shape=[(0,0,0,.03,w*.76),(.22*t,.035,0,.038,w),(.31*t,.028,.018,.033,w*.78),(.36*t,.02,.01,.031,w*.94),(.65*t,.016,0,.026,w*.82),(.72*t,.012,-.015,.02,w*.55),(.78*t,.005,0,.019,w*.65),(t,0,0,.002,.003)]
        elif s=="100":
            shape=[(0,0,0,.034,w*.76),(.25*t,.035,0,.043,w),(.54*t,.017,0,.029,w*.75),(.60*t,.013,0,.026,w*.83),(t,0,0,.002,.003)]
        elif s=="200":
            shape=[(0,0,0,.036,w*.76),(.27*t,.032,0,.044,w),(.67*t,.010,0,.022,w*.73),(t,0,0,.003,.004)]
        else:
            shape=[(0,0,0,.038,w*.76),(.30*t,.03,0,.046,w),(t,0,0,.005,.006)]
        k.limb(tag+"-flag",tag+"b",ink,shape,z=(.01*i+.002,.01*i+.002,3.2),e=1.45,material=mat)
        if s=="50" and not dead:
            k.limb(tag+"-spine",tag+"b","black",[(0,.031,0,.007,.013),(.32*t,.045,0,.004,.007),(.87*t,.010,0,.001,.002)],z=8,role="texture",material=mat)
def draw(a,s):
    figure(Kit("banana-plant",a,None),s)
def model(m,s):
    figure(Kit("banana-plant",None,m),s)
