"""🍂 Maidenhair tree with fan-shaped crown panels and a divided leaf print."""
import retro_c_kit as kit
from retro_c_kit import Fig,decisions
kit.STUDY=kit.TICKET/"🗑️generated/retro/retro-20-study"
SLUG="ginkgo"
FANS=[(3.28,(2.05,4.37,.65),(3.21,5.48,1.31),(.95,1.06,1.07)),(3.76,(-1.71,4.90,.91),(-2.51,5.92,1.66),(1.02,1.33,1.14)),(4.54,(-.32,5.73,-1.81),(-.28,6.70,-2.81),(1.25,1.47,.98)),(5.38,(.49,6.65,1.59),(.92,7.77,2.25),(1.26,1.44,1.02)),(6.45,(-1.18,7.63,-.64),(-1.78,8.48,-1.05),(1.24,1.46,1.12)),(7.35,(1.,8.47,-.83),(1.41,9.28,-1.32),(1.22,1.45,1.13)),(8.34,(-.31,9.39,.98),(-.57,10.09,1.40),(1.18,1.51,1.03)),(9.66,(.77,10.62,.37),(1.08,11.13,.45),(1.08,1.50,1.05)),(10.86,(-.37,11.71,-.45),(-.49,12.14,-.68),(.99,1.43,1.02))]
FAN=[(0,-.52),(-.045,-.49),(-.033,-.31),(-.44,.02),(-.42,.19),(-.26,.33),(-.083,.39),(.004,.24),(.08,.38),(.26,.34),(.43,.19),(.46,.018),(.04,-.30)]


def maidenhair(s,prints,panels):
    f=Fig(SLUG,"🌳️vegetation/"+SLUG,s,pen={50:.15,100:.127,200:.09,500:.063}[s])
    f.stack("basal-skirt","root-plate",[(0,0,.40,.39,3),(.46,.01,.238,.225,3)],"brown-black","ginkgo-bark",1)
    f.stack("clean-stem","trunk",[(.36,0,.24,.225,3),(1.56,-.01,.209,.198,3),(3.23,.02,.192,.18,3)],"burnt-orange-flat","ginkgo-bark",1.3)
    for i,(a,b,ra,rb) in enumerate([(3.2,6,.193,.157),(6,9,.157,.109),(9,12,.109,.079),(12,14.4,.079,.03)],1):
        f.path("upright-"+str(i),"leader-"+str(i),[(.021,a,.01,ra),(.04 if i%2 else -.04,b,.01,rb)],"burnt-orange-flat","ginkgo-bark-young",1.45,slender=True)
    for i,(h,kn,tip,r) in enumerate(FANS,1):
        k=str(i);x,y,z=tip;rx,ry,rz=r;outer="limb-"+k+"-2" if s==500 and i<8 else "fol-limb-"+k
        f.path("angled-bough-"+k,"limb-"+k,[(.04,h,0,.14 if i<5 else .088),(*kn,.078)],"brown-black","ginkgo-wood",1.52,slender=True)
        f.path("bough-tip-"+k,"limb-"+k+"-2",[(*kn,.078),(*tip,.034)],"burnt-orange-flat","ginkgo-bark-young",1.58,slender=True)
        f.stack("fan-crown-"+k,outer,[(y-.96*ry,x,.22*rx,.26*rz,3),(y-.38*ry,x,.68*rx,.76*rz,4),(y+.27*ry,x,rx,rz,4),(y+.69*ry,x+.023,.91*rx,.81*rz,4),(y+ry,x+.017,.46*rx,.42*rz,3)],"mustard-flat" if i%3 else "teal-flat","ginkgo-leaf-sun",2+i*.075,zc=z)
        if i in panels:
            f.orb("golden-sector-"+k,outer,(x+.18*rx,y+.4*ry,z+.43*rz),(.67*rx,.54*ry,.56*rz),"burnt-orange-flat" if i%3 else "mustard-flat","ginkgo-leaf-shade",2.08+i*.075,steps=8)
        if i in prints:
            f.slab("cleft-leaf-"+k,outer,[(x+u,y+.18+v) for u,v in FAN],z+.91*rz,z+.94*rz,"cream","ginkgo-leaf-sun",3.3)
    f.stack("tower-crown","leader-4",[(12.4,0,.44,.49,3),(13.23,-.025,.83,.88,3),(13.96,-.09,.73,.68,3),(14.63,-.07,.42,.41,3),(14.9,-.08,.12,.16,3)],"mustard-flat","ginkgo-leaf-sun",2.93,zc=.05)
    ch=decisions(("Autumn maidenhair with a pyramidal outline and divided fan leaves.","Herbstlicher Ginkgo mit pyramidalem Umriss und eingekerbten Fächerblättern."),("Nine rising boughs carry flared gold and teal crowns.","Neun ansteigende Äste tragen goldene und petrolfarbene Fächerkronen."),(f"{len(prints)} cleft leaves and {len(panels)} contrasting sectors.",f"{len(prints)} gekerbte Blätter und {len(panels)} abgesetzte Sektoren."),("Fine parallel veins are omitted.","Feine parallele Adern entfallen."))
    f.write(ch,ch,{"en":"Gold fans above a straight maidenhair trunk.","de":"Goldene Fächer über geradem Ginkgostamm."} if s==50 else None)


if __name__=="__main__":
    maidenhair(50,list(range(1,10)),[1,2,3,4,5,6,7,8,9])
    maidenhair(100,[1,3,4,6,8],[1,2,4,5,7,9])
    maidenhair(200,[2,5,8],[2,4,7])
    maidenhair(500,[],[3,8])
