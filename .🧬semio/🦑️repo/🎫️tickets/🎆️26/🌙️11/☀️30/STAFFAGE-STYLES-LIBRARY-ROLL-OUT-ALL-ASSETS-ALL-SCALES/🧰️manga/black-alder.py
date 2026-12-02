"""🖋️ A narrow conical alder rises on a forked wetland trunk, with scalloped white sunlit foliage over black lower lobes."""
import os,sys
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
NOTES=text(*["A narrow conical alder rises on a forked wetland trunk, with scalloped white sunlit foliage over black lower lobes.","Eine schmal kegelförmige Erle trägt über ihrem gegliederten Stamm helle gekerbte Blattmassen mit schwarzen Unterseiten."])
DECISIONS=bilingual_decisions([["Individual scallops, ribbed bark and broken underside.","Einzelne Kerben, gerippte Rinde und gebrochene Unterseiten."],["The tapered side clusters keep their dark undersides.","Die spitz zulaufenden Seitenpolster behalten dunkle Unterseiten."],["White crown lobes surround a dark central stem.","Helle Kronenlappen umgeben einen dunklen Mittelstamm."],["A tapered black trunk supports the slender closed crown.","Ein schlanker schwarzer Stamm trägt die geschlossene Krone."]],["A narrow conical alder rises on a forked wetland trunk, with scalloped white sunlit foliage over black lower lobes.","Eine schmal kegelförmige Erle trägt über ihrem gegliederten Stamm helle gekerbte Blattmassen mit schwarzen Unterseiten."],["Fine surface grain.","Feine Oberflächenstruktur."])
VOLUME_DECISIONS=DECISIONS
def figure(k,s):
    for bone,y,t,r0,r1 in (("root-plate",0,.54,.39,.24),("stem-1",.49,5.55,.25,.20),("stem-2",5.45,11.05,.20,.14),("stem-3",10.95,16.05,.144,.085),("leader",15.95,19.5,.09,.024)):
        k.loft("bark-"+bone,bone,"black","y",[(0,y,0,r0,r0),(-.016,t,0,r1,r1)],z=0,material="alder-bark")
        if s in ("50","100"):
            k.loft("bark-light-"+bone,bone,"white","y",[(-r0*.38,y,.03,r0*.65,r0*.82),(-r1*.51,t,.019,r1*.53,r1*.71)],e=1.8,z=.1,material="alder-bark-young",role="texture")
    lobes=[("1",2.45,5.4,1.08,1.52,1.62,2.0),("2",-2.54,6.14,1.13,1.44,1.64,1.92),("3",.65,7.19,-2.67,1.56,1.07,1.86),("4",1.94,8.05,2.11,1.62,1.63,1.85),("5",-2.75,9.34,-.67,1.23,1.59,1.82),("6",1.72,10.17,-2.27,1.57,1.43,1.82),("7",.06,11.15,2.63,1.63,1.11,1.83),("8",-1.84,12.34,-1.69,1.42,1.46,1.76),("9",2.04,13.43,-.45,1.39,1.35,1.60),("10",-.84,14.61,1.61,1.29,1.26,1.48),("11",-.32,15.77,-1.47,1.22,1.31,1.41),("12",.95,17.74,.50,1.06,1.16,1.22),("13",-.76,18.55,.11,.94,.98,1.12),("top",.01,19.37,0,.73,.77,.63)]
    if s=="500":
        k.loft("under","fol-core","black","y",[(0,4.0,0,.43,.45),(0,5.9,0,3.8,3.43),(0,8.8,0,3.98,3.74),(0,13.6,0,3.10,3.21),(0,18.5,0,1.23,1.35),(0,20,0,.05,.06)],e=1.9,z=1,material="alder-leaf-shade")
        k.loft("lit","fol-top","white","y",[(-.2,5.53,-.14,1.75,1.58),(-.20,7.03,-.12,3.65,3.36),(-.18,10.69,-.12,3.66,3.44),(-.14,14.89,-.1,2.50,2.54),(0,20,0,.04,.05)],e=1.92,z=2,material="alder-leaf-sun")
        return
    for tag,x,y,z,rx,rz,h in lobes:
        bone="fol-"+tag
        if tag!="top":
            branch="limb-"+tag
            k.cone("twig-"+tag,branch,"black",k.frames[branch]["o"],(x,y+.16,z),.095,.035,z=.2,material="alder-wood",role="body")
        k.loft("shadow-"+tag,bone,"black","y",[(x+.05,y-h*.60,z,rx*.26,rz*.25),(x,y,z,rx,rz),(x,y+h*.32,z,rx*.78,rz*.78)],e=1.97,z=(z+rz,x+rx,y+.1),material="alder-leaf-shade")
        k.loft("puff-"+tag,bone,"white","y",[(x-.10,y-.25*h,z-.07,.60*rx,.61*rz),(x-.13,y+.16*h,z-.09,.85*rx,.87*rz),(x-.11,y+.67*h,z-.07,.66*rx,.65*rz),(x-.03,y+h,z-.02,.13*rx,.16*rz)],e=2.1,z=(z+rz+.02,x+rx+.02,y+h),material="alder-leaf-sun")
        for j,(u,v) in enumerate(((-.46,.33),(.37,.40),(.43,-.33),(-.33,-.40)) if s=="50" else ((-.40,.30),(.36,.36)) if s=="100" else ((-.41,.19),)):
            k.loft(f"lobe-{tag}-{j}",bone,"tone-light" if j==1 else "white","y",[(x+u*rx,y+.16*h,z+v*rz,.30*rx,.31*rz),(x+u*rx,y+.42*h,z+v*rz,.46*rx,.44*rz),(x+u*rx-.03,y+.78*h,z+v*rz,.12*rx,.14*rz)],e=1.9,z=(z+rz+.04,x+rx+.04,y+h+.02),material="alder-leaf-sun")
def draw(a,s):
    figure(Kit("black-alder",a,None),s)
def model(m,s):
    figure(Kit("black-alder",None,m),s)
