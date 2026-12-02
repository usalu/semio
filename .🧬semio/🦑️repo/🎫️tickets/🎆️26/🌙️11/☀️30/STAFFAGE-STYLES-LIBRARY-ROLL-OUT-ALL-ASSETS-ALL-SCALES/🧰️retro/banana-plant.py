"""🍌 Banana stool with split paddles, two suckers and hanging spent leaves."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-16-study"
SLUG="banana-plant"
PADDLES=[
    ("lf-r1",1,1.44,.36),("lf-r2",1,1.44,.39),("lf-l1",1,1.45,.38),("lf-r3",1,1.39,.38),
    ("lf-l2",1,1.39,.36),("lf-r4",1,1.39,.35),("lf-l3",.95,1.29,.37),("lf-l4",.95,1.29,.34),
    ("lf-r5",.90,1.10,.29),("dl-r1",.55,.75,.19),("dl-l1",.55,.75,.18),
    ("sa-l1",.42,.62,.135),("sa-r1",.42,.62,.14),("sa-l2",.42,.62,.13),("sb-r1",.28,.4,.094),("sb-l1",.28,.4,.091)]


def stool(s,cuts,midribs,kept):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.17,100:.14,200:.1,500:.065}[s])
    f.stack("basal-corm","root-plate",[(0,0,.225,.21,3),(.22,0,.2,.17,3),(.39,0,.168,.146,3)],"burnt-orange-flat","banana-pseudostem",1)
    f.stack("lower-sheath","pstem-1",[(.18,0,.177,.16,3),(.49,.012,.162,.148,3),(1.35,.007,.138,.126,3),(1.88,0,.119,.109,3)],"mustard-flat","banana-pseudostem",1.3)
    f.stack("upper-sheath","pstem-2",[(1.81,0,.119,.111,3),(2.54,-.003,.104,.099,3),(3.23,-.019,.083,.086,3)],"teal-flat","banana-pseudostem",1.4)
    for k,end,rad in (("sk1-stem",1.4,.077),("sk2-stem",.7,.053)):
        f.limb("sucker-"+k,k,[(0,0,rad,rad,3),(end*.5,0,.8*rad,.79*rad,3),(end,0,.56*rad,.54*rad,3)],"mustard-flat","banana-pseudostem",2)
    for i,(tag,a,b,w) in enumerate(PADDLES):
        if i not in kept:continue
        dry=tag.startswith("dl");mat="dead-banana-leaf" if dry else "banana-leaf"
        ink="burnt-orange-flat" if dry else ("mustard-flat" if i%4==2 else "teal-flat")
        rank=2.2+i*.09
        f.limb("petiole-"+tag,tag+"a",[(0,0,.024,.027,3),(.46*a,0,.024,.039,3),(.68*a,.009,.021,w*.42,3),(a,.025,.02,w*.88,3)],ink,mat,rank)
        f.limb("mid-blade-"+tag,tag+"b",[(0,.025,.018,w*.89,3),(.26*b,.038,.023,w,3),(.47*b,.05,.021,w*.89,3),(.66*b,.047,.016,w*.71,3),(.86*b,.024,.011,w*.37,3),(b,0,.005,.006,2)],ink,mat,rank+.02)
        if i in midribs:
            f.limb("midrib-"+tag,tag+"b",[(0,.049,.008,.012,3),(.46*b,.075,.007,.009,3),(.9*b,.028,.004,.005,3)],"mustard-flat",mat,rank+.03)
        if not dry and i<9:
            for j,t in enumerate(cuts):
                width=w*(.94 if t<.49 else .75)
                side=-1 if (i+j)%2 else 1
                f.limb("split-"+tag+str(j),tag+"b",[(t*b,.063,.003,.012,3,side*.022),((t+.07)*b,.065,.003,.012,3,side*width*.51),((t+.12)*b,.055,.002,.006,3,side*width*.85)],"brown-black",mat,rank+.04,slender=True)
    ch=decisions(("Banana stool with split blue-green paddles and rust-coloured spent leaves.","Bananenstaude mit geschlitzten blaugrünen Spreiten und rostrotem Altlaub."),("Two suckers flank the sheathed pseudostem beneath the broad canopy.","Zwei Schösslinge flankieren den umhüllten Scheinstamm unter den breiten Blättern."),(f"{len(kept)} paddles retain {len(cuts)} split marks on each mature blade.",f"{len(kept)} Spreiten behalten {len(cuts)} Schlitzmarken je ausgewachsenem Blatt."),("Fibre strands and minor leaf corrugations are omitted.","Faserstränge und feine Blattwellungen entfallen."))
    f.write(ch,ch,{"en":"Tropical banana paddles in petrol, ochre and rust.","de":"Tropische Bananenspreiten in Petrol, Ocker und Rost."} if s==50 else None)


if __name__=="__main__":
    stool(50,[.17,.35,.55,.69],list(range(9)),list(range(16)))
    stool(100,[.22,.47,.66],[0,1,2,3,4,6],list(range(16)))
    stool(200,[.35,.62],[0,2,3],[0,1,2,3,4,5,6,7,8,9,10,11,12,14,15])
    stool(500,[],[],[0,1,2,3,4,5,6,7,8,9,10,11,12,14])
