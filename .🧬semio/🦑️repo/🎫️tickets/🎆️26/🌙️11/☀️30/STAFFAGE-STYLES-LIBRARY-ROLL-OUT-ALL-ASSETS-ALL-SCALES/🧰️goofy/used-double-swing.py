"""🎨 Two pine A-frames carry a yellow plank and a red cradle above a worn gravel patch."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-double-swing",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("gravel-bed","surfacing","cream","gravel-round-2-8",0,-.076,0,1.05,.074,1.67)
    k.bead("heel-hollow","surfacing","shade","gravel-round-2-8",(.08,-.003,-.68),(.44,.004,.30))
    for j,z in enumerate([-1.49,1.49]):
        for i,(bone,x) in enumerate([("leg-front",.85),("leg-back",-.85)]):
            k.rope("pine-"+str(j)+str(i),bone,"shade","pine-weathered",(x,.068,z),(0,2.426,z),.066,.061)
            k.rope("anchor-"+str(j)+str(i),bone,"sky","steel-galvanised-weathered",(x,.010,z),(x*.944,.18,z),.072,.066)
        k.rope("cross-tie-"+str(j),"tie","sunflower","pine-weathered",(-.515,.991,z),(.515,.991,z),.041,.041)
    k.rope("lintel","beam","grass","pine-weathered",(0,2.427,-1.647),(0,2.427,1.647),.073,.073)
    for family,c,y,sw in [("flat",-.71,.46,"sunflower"),("cradle",.69,.815,"cherry")]:
        seat="seat-"+family
        box(family+"-seat",seat,sw,"epdm-seat-black" if family=="flat" else "epdm-cradle-faded",0,y,c,.092,.026,.228)
        for j,(lr,d) in enumerate([("l",-1),("r",1)]):
            b="chain-"+family+"-"+lr
            up=(0,2.297,c+d*.295);base=(0,y+.024,c+d*.205)
            k.rope(family+"-chain-"+lr,b,"ink","steel-chain-worn",base,up,pick(.012,.014,.017,.021),pick(.012,.014,.017,.021))
            k.bead(family+"-shackle-"+lr,b,"cream","steel-galvanised-weathered",up,(.037,.041,.031))
            if family=="cradle":
                for h,x in enumerate([-.073,.073]):
                    k.rope("cage-"+lr+str(h),seat,"cherry","epdm-cradle-faded",(x,y,c+d*.180),(x,1.014,c+d*.202),.014,.016)
                k.rope("handrail-"+lr,seat,"cherry","epdm-cradle-faded",(-.082,1.014,c+d*.205),(.082,1.014,c+d*.205),.018,.018)
        if family=="cradle":
            for j,x in enumerate([-.079,.079]):k.rope("rail-"+str(j),seat,"cherry","epdm-cradle-faded",(x,1.014,c-.21),(x,1.014,c+.21),.018,.018)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("Two pine A-frames carry a yellow plank and a red cradle above a worn gravel patch.","Zwei kieferne A-Böcke tragen ein gelbes Brett und einen roten Korbsitz über einer ausgetretenen Kiesfläche.")
    details=pick(text("Four shackles and a full cradle rail.","Vier Schäkel und ein umlaufender Korbrand."),text("Clear chain anchors and brace bars.","Deutliche Kettenhalter und Querstreben."),text("Broader chain silhouettes.","Kräftigere Kettensilhouetten."),text("Bold chains and a bright cradle.","Kräftige Ketten und ein leuchtender Korbsitz."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
