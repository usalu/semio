"""🎨 A squat blue case hugs the amber cello, with a red lid, a crooked scroll and a long bow."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-cello",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    outline=[(.010,.060),(.055,.170),(.20,.232),(.40,.225),(.53,.165),(.64,.204),(.79,.179),(.89,.092),(1.21,.087),(1.32,.081),(1.353,.046)]
    if scale>=200:outline=[outline[j] for j in (0,1,2,4,5,7,9,10)]
    for name,bone,sw,x,depth in [("trunk","case","sky",-.068,.092),("bonnet","case-lid","cherry",.079,.066)]:
        k.egg(name,bone,sw,"abs-eps","y",[(y,x,depth,w) for y,w in outline],exponent=3.6)
    for j,z in enumerate([-.153,.153]):
        k.bead("wheel-"+str(j),"case-wheels","ink","pu-wheel",(-.109,.032,z),(.032,.032,.017))
        k.rope("strap-"+str(j),"case","shade","webbing",(-.149,.27,z*.60),(-.149,.84,z*.42),.013,.018)
    k.egg("bouts","cello","sunflower","spruce-varnish","y",[(.070,-.03,.024,.094),(.13,-.029,.056,.183),(.26,-.033,.057,.218),(.40,-.036,.051,.157),(.49,-.038,.052,.120),(.62,-.04,.054,.177),(.72,-.04,.052,.157),(.81,-.042,.029,.045)])
    k.rope("neck","cello","shade","maple-varnish",(-.045,.72,0),(-.055,1.215,0),.043,.023)
    k.rope("fingerboard","cello","ink","ebony",(.018,.54,0),(-.025,1.21,0),.027,.017)
    k.bead("snail","cello","sunflower","maple-varnish",(-.062,1.251,.009),(.049,.047,.034))
    k.bead("bridge","cello","cream","maple-bridge",(.034,.362,0),(.018,.027,.063))
    for j in range(pick(4,4,2,1)):
        z=(j-(pick(4,4,2,1)-1)/2)*.009
        k.rope("string-"+str(j),"cello","cream","steel-string",(.042,.27,z),(-.011,1.211,z*.60),.0018,.0014)
    k.rope("endpin","endpin","cream","endpin-steel",(-.048,.033,0),(-.048,.111,0),.006,.009)
    k.bead("floor-stop","stopper","shade","rosewood",(-.048,.027,0),(.027,.013,.027))
    k.rope("bow-stick","bow","shade","pernambuco",(.082,.22,.094),(.078,.97,.081),.007,.004)
    k.rope("bow-hair","bow","cream","horsehair",(.084,.24,.080),(.081,.97,.078),.003,.002)
    for j,(y,z,sw) in enumerate([(.53,.047,"sunflower"),(.78,-.040,"grass")][:pick(2,2,2,1)]):
        k.bead("sticker-"+str(j),"case-lid",sw,"abs-eps",(.144,y,z),(.001,.036,.046))
    if scale<=500:
        k.carried()
        k.near["bonnet"].update(f=3,p=3)
        for part in k.near:
            if part.startswith("sticker-"):k.near[part].update(f=4,p=4)
        k.finish()
    story=text("A squat blue case hugs the amber cello, with a red lid, a crooked scroll and a long bow.","Ein gedrungener blauer Koffer umschließt das bernsteinfarbene Cello mit rotem Deckel, krummer Schnecke und langem Bogen.")
    details=pick(text("Four strings and two case stickers.","Vier Saiten und zwei Kofferaufkleber."),text("Two stickers flank the waist.","Zwei Aufkleber flankieren die Taille."),text("Paired strings and simplified bouts.","Saitenpaar und vereinfachte Rundungen."),text("A single bold string and badge.","Eine kräftige Saite und ein Abzeichen."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
