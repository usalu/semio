"""🪴 Six close-clipped hornbeams with a shared shadow and serrated leaf prints."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-21-study"
SLUG="hornbeam-hedge"


def pleached(s,faces,leaves):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.026,100:.021,200:.016,500:.012}[s])
    f.stack("mulch-band","root-plate",[(0,0,1.56,.31,12),(.037,0,1.53,.306,12)],"brown-black","bark-mulch",1)
    for i,(x,h,foot,offset) in enumerate([(-1.25,1.82,.31,-.033),(-.75,1.842,.27,.005),(-.25,1.85,.30,-.015),(.25,1.827,.28,.009),(.75,1.86,.31,-.004),(1.25,1.831,.27,.027)],1):
        k=str(i);b="block-"+k
        f.stack("hedge-stool-"+k,"stem-"+k,[(.027,x,.045,.04,3),(.19,x+offset,.038,.033,3),(.432,x,.022,.023,3)],"burnt-orange-flat","hornbeam-bark",1.3)
        f.stack("clipped-bay-"+k,b,[(foot,x,.228,.226,8),(.42,x,.281,.279,8),(.86,x+offset,.301,.348,8),(h-.13,x+offset,.288,.333,8),(h,x,.252,.289,8)],"teal-flat" if i%3 else "mustard-flat","hornbeam-leaf",2+i*.041)
        if i in faces:
            f.slab("hedge-facet-"+k,b,[(x-.228,.62),(x-.254,1.67),(x-.13,h-.061),(x+.139,h-.088),(x+.098,1.49),(x-.031,1.34),(x-.016,1.06)],.306,.327,"mustard-flat" if i%3 else "burnt-orange-flat","hornbeam-leaf",2.4+i*.04)
        for j,(u,v) in enumerate(leaves):
            px=x+u;py=v+.25*offset
            leaf=[(-.046,-.057),(-.055,-.008),(-.044,-.001),(-.049,.021),(-.028,.018),(-.021,.052),(.037,.081),(.046,.025),(.027,.015),(.031,-.001),(.011,-.013),(.013,-.024)]
            f.slab(f"toothed-leaf-{i}-{j}",b,[(px+a,py+c) for a,c in leaf],.334,.344,"cream" if j%3==0 else "burnt-orange-flat","hornbeam-leaf",3.1)
    ch=decisions(("Six close-clipped hornbeams in a narrow rectangular hedge.","Sechs dicht geschnittene Hainbuchen als schmale Rechteckhecke."),("Six exposed stems divide the base below the continuous crown.","Sechs freiliegende Stämme teilen den Sockel unter dem geschlossenen Kronendach."),(f"{len(faces)} highlighted faces and {len(leaves)} leaf prints per bay.",f"{len(faces)} belichtete Flächen und {len(leaves)} Blattdrucke je Abschnitt."),("Individual bark scales are omitted.","Einzelne Borkenschuppen entfallen."))
    f.write(ch,ch,{"en":"Clipped hornbeam with serrated stencil leaves.","de":"Geschnittene Hainbuche mit gezähnten Schablonenblättern."} if s==50 else None)


if __name__=="__main__":
    pleached(50,[1,2,3,4,5,6],[(-.12,.87),(.105,1.13),(-.052,1.41),(.135,1.65)])
    pleached(100,[1,3,4,6],[(-.11,.94),(.105,1.44)])
    pleached(200,[2,4,6],[(.04,1.32)])
    pleached(500,[1,4],[])
