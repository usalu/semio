"""🎨 A green concrete table balances on flared red feet; the chipped white court lines meet a yellow pierced net."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-concrete-table-tennis",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    for name,x in [("a",-.78),("b",.78)]:
        box("strip-"+name,"footing-"+name,"shade","concrete-footing",x,-.4,0,.203,.40,.65)
        k.egg("pedestal-"+name,"foot-"+name,"cherry","concrete-precast","y",[(.001,x,.095,.535),(.09,x,.088,.512),(.49,x,.060,.415),(.699,x,.070,.69)],exponent=7)
    box("apron","table","cream","concrete-precast",0,.726,0,1.37,.028,.7625)
    box("court","table","grass","coating-acrylic",0,.756,0,1.367,.004,.760)
    for j,z in enumerate([-.737,.737,0]):
        k.rope("long-line-"+str(j),"table","cream","paint-white",(-1.33,.761,z),(1.33,.761,z),.008 if z else .004,.008 if z else .004)
    for j,x in enumerate([-1.327,1.327]):k.rope("end-line-"+str(j),"table","cream","paint-white",(x,.7605,-.737),(x,.7605,.737),.007,.007)
    for j in range(pick(19,15,11,7)):
        z=-.767+1.534*j/(pick(19,15,11,7)-1)
        k.rope("picket-"+str(j),"net","sunflower","steel-net",(0,.761,z),(.002,.906,z),.007,.007)
    for j,y in enumerate([.781,.843,.903] if scale<=100 else [.78,.90]):
        k.rope("cross-wire-"+str(j),"net","sunflower","steel-net",(0,y,-.776),(.002,y,.776),.006,.006)
    for j,(x,z) in enumerate([(-1.34,.49),(1.33,-.28),(-1.36,-.57),(.57,.74)][:pick(4,3,2,1)]):
        k.bead("scar-"+str(j),"table","shade","concrete-precast",(x,.76,z),(.030,.003,.022))
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A green concrete table balances on flared red feet; the chipped white court lines meet a yellow pierced net.","Eine grüne Betonplatte ruht auf ausgestellten roten Füßen; die brüchigen weißen Spielfeldlinien treffen auf ein gelbes Lochgitter.")
    details=pick(text("Nineteen steel uprights and four chips.","Neunzehn Stahlstäbe und vier Abplatzungen."),text("Fifteen uprights, three chips.","Fünfzehn Stäbe und drei Abplatzungen."),text("Eleven uprights on two wires.","Elf Stäbe an zwei Drähten."),text("Seven yellow uprights and one chip.","Sieben gelbe Stäbe und eine Abplatzung."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
