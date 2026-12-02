"""🌳 English oak with a broad foot, knotted spreading arms and billowing leaf lobes."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-18-study"
SLUG="english-oak"
ARMS=[
    ("w-low",3.3,(-4.69,4.85,.94),(-7.48,6.58,2.1),2.21,2.11,2.26),
    ("e-low",3.6,(4.49,5.38,-.56),(7.22,7.14,-.43),1.95,2.23,2.19),
    ("n-low",3.9,(1.69,5.8,3.71),(2.7,7.50,6.01),2.31,2.15,2.23),
    ("s-low",4.2,(-2.08,5.99,-3.44),(-3.39,7.7,-5.51),2.40,2.20,2.25),
    ("w-mid",5.6,(-3.58,8.23,-2.22),(-5.84,10.25,-3.69),2.44,2.22,2.38),
    ("e-mid",6.1,(3.14,8.79,2.28),(5.27,10.8,3.73),2.34,2.20,2.32),
    ("nw-mid",6.6,(-2.13,9.3,3.12),(-3.54,11.31,5.1),2.33,2.22,2.46),
    ("se-mid",7.0,(1.94,9.6,-2.85),(3.10,11.75,-5.02),2.28,2.23,2.41),
    ("leader-s",8.0,(-.71,10.14,-2.17),(-1.65,12.58,-3.47),2.05,2.03,2.19),
    ("leader-w",8.6,(-1.98,10.47,.38),(-3.55,13.13,.64),2.18,2.01,2.04),
    ("leader-e",9.1,(1.92,10.77,.08),(3.42,13.4,.17),2.09,2.08,2.19),
    ("leader-n",9.5,(.63,11.36,1.56),(1.34,13.6,2.86),2.08,2.17,2.22)]


def veteran(s,knots,scallops):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.18,100:.14,200:.1,500:.065}[s])
    f.stack("buttressed-foot","root-plate",[(0,0,.98,.85,3),(.22,.015,.83,.76,3),(.49,.02,.66,.59,3)],"brown-black","oak-bark",1)
    f.stack("trunk","trunk",[(.36,.017,.71,.62,3),(1.14,-.035,.62,.56,3),(2.32,.051,.56,.52,3),(3.45,.02,.52,.49,3)],"brown-black","oak-bark",1.3)
    f.stack("knotty-rise","trunk-upper",[(3.34,.02,.54,.49,3),(4.36,-.12,.47,.42,3),(5.48,-.17,.41,.38,3),(6.28,-.12,.36,.33,3)],"burnt-orange-flat","oak-bark",1.3)
    f.path("centre-leader","leader",[(-.12,6.13,0,.36),(-.079,7.43,.04,.27),(.05,8.64,0,.22)],"brown-black","oak-wood",1.4,slender=True)
    f.path("crown-leader","leader-top",[(.05,8.55,0,.23),(.12,11.32,-.06,.15),(.22,14.18,0,.085)],"burnt-orange-flat","oak-wood",1.4,slender=True)
    for i,(tag,y0,elbow,tip,rx,rz,ry) in enumerate(ARMS):
        x,y,z=tip;mx,my,mz=elbow;bone="fol-"+tag
        f.path("old-limb-"+tag,("br-"+tag+"-collar") if tag.startswith("leader") else ("limb-"+tag),[(0,y0,0,.39 if i<4 else .28),(mx*.39,y0+.17,mz*.39,.28 if i<4 else .2),(mx,my,mz,.186)],"brown-black","oak-wood",1.55,slender=True)
        f.path("knuckle-"+tag,"br-"+tag,[(mx,my,mz,.19),(mx*.4+x*.6,my*.49+y*.51,mz*.4+z*.6,.121),(x,y,z,.077)],"burnt-orange-flat","oak-wood",1.6,slender=True)
        if i in knots:
            f.orb("branch-knot-"+tag,"br-"+tag,(mx,my,mz),(.24,.23,.22),"mustard-flat","oak-bark",1.7,steps=6)
        f.orb("oak-billow-"+tag,bone,(x,y,z),(rx,ry,rz),"teal-flat" if i%4!=3 else "mustard-flat","oak-leaf-shade",2+i*.08,steps=12 if s<200 else 8)
        if i in scallops:
            f.orb("sun-lobe-"+tag,bone,(x-.28*rx,y+.28*ry,z+.18*rz),(.67*rx,.67*ry,.66*rz),"mustard-flat","oak-leaf-sun",2.05+i*.08,steps=9)
            if s<=100:
                f.orb("second-lobe-"+tag,bone,(x+.25*rx,y+.31*ry,z-.21*rz),(.56*rx,.64*ry,.57*rz),"teal-flat","oak-leaf-sun",2.07+i*.08,steps=8)
    f.stack("high-dome","fol-top",[(12.84,.17,1.53,1.38,2),(14.28,.2,2.45,2.35,3),(15.4,.23,2.7,2.52,3),(16.64,.24,1.77,1.76,3),(17.30,.26,.45,.42,2)],"teal-flat","oak-leaf-sun",3.2)
    ch=decisions(("Veteran English oak with a knotted bole and long spreading boughs.","Alte Stieleiche mit knorrigem Stamm und weit ausladenden Ästen."),("Four low arms anchor the broad silhouette below a broken dome of foliage.","Vier untere Äste tragen den breiten Umriss unter einer gegliederten Laubkuppel."),(f"{len(knots)} knuckles and {len(scallops)} sunlit crown lobes remain.",f"{len(knots)} Astknoten und {len(scallops)} belichtete Kronenlappen bleiben sichtbar."),("Fine twigs, veins and insect galls are omitted.","Feinzweige, Adern und Galläpfel entfallen."))
    f.write(ch,ch,{"en":"Veteran oak in dark wood, rust branches and broad petrol billows.","de":"Alte Eiche mit dunklem Holz, rostroten Ästen und breiten petrolfarbenen Laubwolken."} if s==50 else None)


if __name__=="__main__":
    veteran(50,[0,1,2,3,4,5,6,7],list(range(12)))
    veteran(100,[0,2,4,5],[0,1,2,3,4,5,7,9,10])
    veteran(200,[0,3],[0,2,4,6,9,11])
    veteran(500,[],[1,4,7])
