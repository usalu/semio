"""🌲 European larch with bare lower bole, swept boughs and fine hanging sprays."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-19-study"
SLUG="european-larch"
SHELVES=[(1,6.1,4.61,3.88,1.30),(2,8.55,4.21,3.61,1.31),(3,10.98,3.99,3.47,1.32),
         (4,13.37,3.62,3.16,1.29),(5,15.73,3.29,2.88,1.23),(6,18.05,2.88,2.49,1.19),
         (7,20.32,2.52,2.19,1.15),(8,22.54,2.10,1.86,1.05),(9,24.69,1.64,1.48,.99),(10,26.72,1.15,1.06,.91)]


def larch(s,pendants,accent):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.18,100:.14,200:.1,500:.065}[s])
    f.stack("root-bulge","root-plate" if s<=100 else "trunk-1",[(0,.02,.66,.59,3),(.28,.019,.55,.49,3),(.82,.01,.42,.38,3)],"brown-black","larch-bark",1)
    for k,y0,y1,r0,r1 in [(1,.69,8.72,.44,.316),(2,8.48,15.52,.321,.23),(3,15.3,21.32,.236,.153),(4,21.11,26.13,.157,.088)]:
        bone="trunk-2" if s==500 and k>2 else "trunk-"+str(k)
        f.stack("scaly-trunk-"+str(k),bone,[(y0,.014,r0,r0*.92,3),(y1,.008,r1,r1*.92,3)],"burnt-orange-flat","larch-bark-young",1.3)
    f.stack("bare-leader","trunk-2" if s==500 else "leader",[(25.92,0,.091,.081,3),(28.25,.04,.055,.048,3),(30,.02,.016,.014,2)],"brown-black","larch-wood",1.4)
    for i,y,r,d,h in SHELVES:
        whorl=f"whorl-{i:02}" if s<500 else ("trunk-1" if i<3 else "trunk-2")
        if s>=200:
            f.stack("whorl-"+str(i),whorl,[(y-.35,.15,r*.84,d*.86,3),(y+.21,.16,r,d,3),(y+.69*h,.10,r*.69,d*.64,3),(y+1.65*h,.07,r*.23,d*.22,2)],"mustard-flat" if i%3 else "teal-flat","larch-needles-shade",2+i*.08,zc=.07)
        else:
            for side,sign in (("w",-1),("e",1)):
                bone=f"spray-{side}-{i:02}";x=.15+sign*.52*r
                f.path(f"branch-{side}-{i}",bone,[(.012,y,0,.118),(sign*.39*r,y-.26,.05,.083),(sign*.78*r,y-.1,.09,.047),(sign*.94*r,y+.27,.06,.021)],"brown-black","larch-wood",1.55,slender=True)
                f.stack(f"needle-bough-{side}-{i}",bone,[(y-.45,x, r*.34,d*.71,2),(y+.12,x,r*.5,d,3),(y+.69*h,x-sign*.12*r,r*.43,d*.74,3),(y+1.38*h,x-sign*.23*r,r*.17,d*.29,2)],"mustard-flat" if (i+sign)%3 else "teal-flat","larch-needles-shade",2+i*.09,zc=.07)
                for j,t in enumerate(pendants):
                    dx=.15+sign*r*t
                    f.stack(f"hanging-spray-{side}-{i}-{j}",bone,[(y-.81*h,dx,.05*r,.05*d,2),(y-.5*h,dx,.1*r,.09*d,2),(y+.2,dx,.16*r,.16*d,2)],"teal-flat","larch-needles-shade",2.02+i*.09,zc=(j-.8)*.21*d)
        if i in accent:
            f.orb("sunward-tip-"+str(i),whorl,(.15+.28*r,y+.61*h,.12*d),(.45*r,.48*h,.44*d),"mustard-flat","larch-needles-sun",2.07+i*.09,steps=8)
    f.stack("upper-tuft","trunk-2" if s==500 else "leader",[(27.62,.02,.77,.71,2),(28.42,.03,.69,.63,2),(29.29,.02,.37,.31,2),(29.96,.02,.05,.045,2)],"mustard-flat","larch-needles-sun",3.3)
    ch=decisions(("Open European larch with golden whorls and hanging needle sprays.","Lichte Europäische Lärche mit goldenen Quirlen und hängenden Nadelbüscheln."),("Bare lower trunk and upswept bough ends distinguish the light deciduous crown.","Freier Unterstamm und aufwärts gerichtete Astenden kennzeichnen die lichte Krone."),(f"{len(pendants)} hanging sprays per fine bough and {len(accent)} light tips remain.",f"{len(pendants)} hängende Büschel je feinem Ast und {len(accent)} Lichtspitzen bleiben sichtbar."),("Separate needle fascicles and fine bark scales are omitted.","Einzelne Nadelrosetten und feine Rindenschuppen entfallen."))
    f.write(ch,ch,{"en":"Golden larch with hanging sprays beneath curved boughs.","de":"Goldene Lärche mit hängenden Büscheln unter gebogenen Ästen."} if s==50 else None)


if __name__=="__main__":
    larch(50,[.32,.57,.82],list(range(1,11)))
    larch(100,[.45,.76],[1,2,4,6,8,10])
    larch(200,[],[1,3,6,9])
    larch(500,[],[2,6])
