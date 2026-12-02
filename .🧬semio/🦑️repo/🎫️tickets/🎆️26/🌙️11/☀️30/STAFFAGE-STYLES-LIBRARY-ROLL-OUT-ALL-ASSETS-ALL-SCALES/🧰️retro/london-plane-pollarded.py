"""🪵 Pollard plane with mottled bark, six pruning heads and straight new wand growth."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-23-study"
SLUG="london-plane-pollarded"
KNUCKLES=[("e",(.98,4.81,-.17),(1.56,6.43,-.28),(2.14,8.0,-.39)),("ne",(.35,4.88,.65),(.57,6.46,1.07),(.81,7.99,1.52)),("nw",(-.65,4.78,.83),(-1.05,6.43,1.35),(-1.48,8.04,1.86)),("w",(-.78,4.86,-.17),(-1.28,6.46,-.27),(-1.81,8.02,-.38)),("s",(-.03,4.83,-.93),(-.05,6.48,-1.50),(-.08,8.07,-2.05)),("c",(.03,4.88,.02),(.11,6.68,.09),(.18,8.42,.16))]


def pollard(s,scars,leaves):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.106,100:.088,200:.061,500:.045}[s])
    f.stack("basal-flare","root-plate",[(0,0,.60,.52,3),(.45,.01,.38,.35,3)],"brown-black","plane-bark",1)
    f.stack("tall-bole","trunk",[(.36,.008,.38,.35,3),(1.74,-.03,.32,.305,3),(3.62,.02,.28,.27,3),(3.91,.02,.34,.31,3)],"mustard-flat","plane-bark",1.3)
    for i,(x,y) in enumerate(scars):
        f.slab("peeling-bark-"+str(i),"trunk",[(x-.09,y),(x-.12,y+.23),(x-.054,y+.36),(x+.062,y+.32),(x+.092,y+.19),(x+.04,y-.045)],.232,.266,"cream" if i%2 else "burnt-orange-flat","plane-bark-scarred",1.5)
    f.orb("pollard-head","head",(.005,4.0,0),(.61,.49,.59),"brown-black","plane-bark-scarred",1.67,steps=12 if s<=100 else 8)
    for i,(tag,kn,mid,tip) in enumerate(KNUCKLES):
        x,y,z=kn;u,v,w=tip
        f.path("pruning-arm-"+tag,"k-"+tag,[(0,4.04,0,.261),(*kn,.211)],"burnt-orange-flat","plane-wood",1.78,slender=True)
        f.orb("cropped-knuckle-"+tag,"k-"+tag,kn,(.309,.27,.273),"brown-black","plane-bark-scarred",1.85,steps=8)
        f.path("wand-low-"+tag,"s-"+tag+"a",[(*kn,.106),(*mid,.071)],"burnt-orange-flat","plane-twig",1.94,slender=True)
        f.path("wand-high-"+tag,"s-"+tag+"b",[(*mid,.072),(*tip,.032)],"brown-black","plane-twig",1.96,slender=True)
        f.orb("foliage-fan-"+tag,"s-"+tag+"b",(u*.92,v-.44,w*.92),(.89,.71,.83),"teal-flat" if i%3 else "mustard-flat","plane-leaf-shade",2+i*.091,steps=12 if s<=100 else 8)
        for j,(dx,dy) in enumerate(leaves):
            px=u*.92+dx;py=v-.38+dy
            f.slab(f"plane-leaf-{i}-{j}","s-"+tag+"b",[(px-.18,py-.07),(px-.21,py+.088),(px-.11,py+.063),(px-.13,py+.23),(px-.027,py+.135),(px+.031,py+.322),(px+.091,py+.147),(px+.213,py+.197),(px+.16,py+.077),(px+.236,py+.050),(px+.113,py-.018),(px+.028,py-.061)],w*.92+.19,w*.92+.67,"mustard-flat" if i%3 else "cream","plane-leaf-sun",3.1)
    ch=decisions(("Pollarded plane with peeling cream bark and dark pruning heads.","Kopfplatane mit cremefarbener Schuppenborke und dunklen Schnittköpfen."),("Six knuckles carry long straight new wands.","Sechs knorrige Köpfe tragen gerade Neutriebe."),(f"{len(scars)} bark patches and {len(leaves)} leaf prints per wand.",f"{len(scars)} Borkenflecken und {len(leaves)} Blattdrucke je Rute."),("Fine twigs at pruning scars are omitted.","Feine Zweigspitzen an Schnittnarben entfallen."))
    f.write(ch,ch,{"en":"Mottled pollard plane with six dark pruning heads.","de":"Gefleckte Kopfplatane mit sechs dunklen Schnittköpfen."} if s==50 else None)


if __name__=="__main__":
    pollard(50,[(-.13,.53),(.12,1.13),(-.09,1.61),(.10,2.18),(-.14,2.75),(.04,3.18)],[(-.30,.07),(.14,.20),(.29,-.09)])
    pollard(100,[(-.12,.60),(.09,1.39),(-.11,2.19),(.11,2.86)],[(-.23,.08),(.20,.15)])
    pollard(200,[(-.10,1.07),(.09,2.55)],[(.06,.12)])
    pollard(500,[(.03,1.85)],[])
