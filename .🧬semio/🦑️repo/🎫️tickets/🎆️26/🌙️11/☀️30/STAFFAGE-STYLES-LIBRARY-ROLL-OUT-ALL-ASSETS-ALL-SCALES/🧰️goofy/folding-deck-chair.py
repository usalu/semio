"""🎨 Red and cream canvas hangs in a blue scissor frame with gold pivot caps."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🛋️furniture/folding-deck-chair",scale,pen={50:.10,100:.075,200:.045,500:.028}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    for tag,z in [("near",-.265),("far",.265)]:
        for f,x,y,xx,yy in [("seat",.012,.025,.902,.416),("back",.929,.025,-.015,.910),("strut",.184,.032,.236,.585)]:
            k.rope(f+"-"+tag,f,"sky","beech-timber",(x,y,z),(xx,yy,z),.024,.025)
        k.bead("pin-"+tag,"back","sunflower","steel-hardware",(.519,.236,z*1.07),(.037,.037,.015))
    for f,x,y in [("seat",.903,.416),("back",-.016,.910),("strut",.184,.033)]:
        k.rope(f+"-rail",f,"sky","beech-timber",(x,y,-.269),(x,y,.269),.025,.025)
    bands=pick(7,5,3,3)
    for j in range(bands):
        z=-.239+(j+.5)*.478/bands
        sw="cherry" if j%2==0 else "cream"
        for f,rows in [("canvas-a",[(-.012,.897),(.104,.675),(.219,.473)]),("canvas-a2",[(.219,.473),(.305,.336),(.434,.278)]),("canvas-b2",[(.434,.278),(.538,.252),(.672,.275)]),("canvas-b",[(.672,.275),(.792,.320),(.903,.416)])]:
            k.egg(f+"-stripe-"+str(j),f,sw,"cotton-canvas","x",[(x,y,pick(.009,.011,.014,.017),.241/bands) for x,y in rows],exponent=7,cz=z)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("Red and cream canvas hangs in a blue scissor frame with gold pivot caps.","Rot-hell gestreiftes Segeltuch hängt in einem blauen Scherengestell mit goldenen Gelenkkappen.")
    details=pick(text("Seven narrow red and cream stripes.","Sieben schmale rot-helle Streifen."),text("Five canvas stripes.","Fünf Stoffstreifen."),text("Three bold stripes.","Drei kräftige Streifen."),text("Three thick cloth bands.","Drei dicke Stoffbahnen."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
