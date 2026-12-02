"""🌲 Veteran yew with a hollow-looking fluted bole and heavy evergreen domes."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-19-study"
SLUG="english-yew"
ARMS=[(1,2.14,1.94,3.47,.52,3.23,4.52,.79,2.34,2.26,2.29),
      (2,2.29,.12,3.82,1.39,.39,4.20,3.13,2.36,2.48,2.16),
      (3,1.94,-2.13,3.19,.77,-2.88,4.19,1.16,2.30,2.34,2.20),
      (4,2.24,-1.03,3.73,-1.22,-2.10,4.65,-2.76,2.22,2.37,2.39),
      (5,2.09,.90,3.51,-1.56,1.35,4.08,-2.63,2.42,2.19,2.21)]


def yew(s,grooves,sun,streaks):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.17,100:.14,200:.1,500:.065}[s])
    f.stack("buttress","trunk" if s==500 else "root-plate",[(0,0,.79,.69,3),(.28,.03,.69,.59,3),(.59,.014,.49,.45,3)],"brown-black","yew-bark",1)
    f.stack("old-bole","trunk",[(.32,.014,.56,.47,3),(1.06,-.07,.46,.41,3),(1.69,-.04,.49,.44,3),(2.47,.04,.43,.38,3)],"burnt-orange-flat","yew-bark",1.3)
    for i,(x,z) in enumerate(grooves):
        f.path("trunk-flute-"+str(i),"trunk",[(x*1.5,.09,z*1.4,.079),(x,.77,z,.059),(x*.83,1.63,z*.91,.049),(x*.93,2.22,z*.8,.031)],"brown-black","yew-bark",1.45,slender=True)
    f.stack("central-leader","leader",[(2.17,.03,.39,.33,3),(4.08,.04,.28,.24,3),(6.16,.09,.16,.14,3),(7.98,.1,.077,.068,3)],"brown-black","yew-wood",1.4)
    for i,y0,mx,my,mz,x,y,z,rx,rz,ry in ARMS:
        b="limb-"+str(i);upper="branch-"+str(i) if s<=100 else b
        f.path("sweep-"+str(i),b,[(0,y0,0,.25),(mx*.51,y0+.26,mz*.53,.18),(mx,my,mz,.123)],"burnt-orange-flat","yew-wood",1.6,slender=True)
        f.path("rising-bough-"+str(i),upper,[(mx,my,mz,.126),(x,y+.56,z,.055)],"brown-black","yew-wood",1.65,slender=True)
        for tier,cx,cy,cz,ax,az,ay in [("outer",x,y,z,rx,rz,ry),("upper",x*.57,6.98+(i%3)*.21,z*.57,rx*1.05,rz*1.02,ry*1.11)]:
            bone=f"mass-{i}-{tier}";rank=2.15+i*.08+(.46 if tier=="upper" else 0)
            f.stack("needles-"+bone,bone,[(cy-ay,cx-.08,.21*ax,.24*az,2),(cy-.64*ay,cx-.05,.72*ax,.76*az,3),(cy-.08*ay,cx,ax,az,3),(cy+.51*ay,cx+.06,.84*ax,.81*az,3),(cy+ay,cx+.12,.27*ax,.24*az,2)],"teal-flat","yew-needles-shade",rank,zc=cz)
            if i in sun and tier=="upper":
                f.orb("gold-spray-"+str(i),bone,(cx-.19*ax,cy+.27*ay,cz+.18*az),(.61*ax,.6*ay,.61*az),"mustard-flat","yew-needles-sun",rank+.04,steps=9)
            if i in streaks and tier=="outer":
                f.orb("low-spray-"+str(i),bone,(cx+.25*ax,cy+.2*ay,cz-.16*az),(.52*ax,.42*ay,.52*az),"mustard-flat","yew-needles-sun",rank+.04,steps=8)
    f.stack("top-dome","mass-top",[(7.81,.20,.71,.67,2),(8.64,.24,2.01,1.89,3),(9.94,.27,2.74,2.38,3),(11.35,.31,1.94,1.67,3),(12.23,.33,.51,.47,2)],"teal-flat","yew-needles-sun",3.1)
    ch=decisions(("Veteran English yew with heavy dark cushions over a fluted red bole.","Alte Eibe mit schweren dunklen Nadelpolstern über einem gerippten roten Stamm."),("Low arms spread into five outer masses beneath a rounded evergreen dome.","Tiefe Äste tragen fünf Aussenpolster unter einer gerundeten immergrünen Kuppel."),(f"{len(grooves)} bole flutes and {len(sun)+len(streaks)} light sprays remain.",f"{len(grooves)} Stammrippen und {len(sun)+len(streaks)} Lichtbüschel bleiben sichtbar."),("Individual needles and fine fissures are omitted.","Einzelne Nadeln und feine Rindenrisse entfallen."))
    f.write(ch,ch,{"en":"Veteran yew rendered with a copper trunk and deep petrol foliage.","de":"Alte Eibe mit kupferfarbenem Stamm und tief petrolfarbenem Laub."} if s==50 else None)


if __name__=="__main__":
    yew(50,[(.34,.22),(.16,.39),(-.29,.29),(-.32,-.21),(.13,-.39)],[1,2,3,4,5],[1,2,3,4,5])
    yew(100,[(.34,.22),(-.29,.29),(.13,-.39)],[1,2,4,5],[1,3,4])
    yew(200,[(.34,.22),(-.29,.29)],[2,4],[1,3])
    yew(500,[],[4],[1])
