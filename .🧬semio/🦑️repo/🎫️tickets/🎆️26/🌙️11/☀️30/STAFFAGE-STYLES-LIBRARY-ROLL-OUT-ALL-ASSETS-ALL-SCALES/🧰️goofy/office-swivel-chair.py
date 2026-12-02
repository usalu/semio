"""🎨 A blue office chair rides five yellow spokes with dark wheels."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🛋️furniture/office-swivel-chair",scale,pen={50:.10,100:.075,200:.045,500:.028}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    for tag in ("front","side-a","side-b","back-a","back-b"):
        a="arm-"+tag;s="swivel-"+tag;c="castor-"+tag
        k.rope(a,a,"sunflower","pa-plastic",(0,.099,0),k.frame(s)[0],.035,.022)
        x,y,z=k.frame(c)[0]
        k.bead(c,c,"ink","rubber",(x,.028,z),(.042,.028,.032))
        if scale<=100:k.bead(c+"-hub",c,"cream","pa-plastic",(x,.028,z+.026),(.017,.015,.008))
    k.egg("sleeve","column-sleeve","ink","steel-painted","y",[(.079,0,.053,.053),(.164,0,.043,.043),(.268,0,.041,.041)])
    k.egg("piston","column","cream","steel-painted","y",[(.187,0,.033,.033),(.352,0,.035,.035)])
    box("pan","seat","ink","pa-plastic",0,.357,0,.204,.031,.216)
    k.bead("cushion","seat","sky","fabric-upholstery",(.005,.413,0),(.244,.063,.234))
    k.rope("back-stay","backrest","ink","steel-painted",(-.160,.378,0),(-.234,.644,0),.035,.03)
    k.egg("back","backrest","sky","fabric-upholstery","y",[(.490,-.225,.046,.16),(.603,-.235,.06,.212),(.854,-.251,.063,.217),(.981,-.26,.051,.172),(1.004,-.26,.033,.11)])
    for j in range(pick(3,2,1,0)):
        k.bead("tuft-"+str(j),"backrest","cream","fabric-upholstery",(-.189,.755,(j-1)*.088),(.012,.017,.021))
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A blue office chair rides five yellow spokes with dark wheels.","Ein blauer Bürostuhl fährt auf fünf gelben Speichen mit dunklen Rollen.")
    details=pick(text("Five wheel hubs and three back buttons.","Fünf Radnaben und drei Rückenknöpfe."),text("Hub caps and two back buttons.","Radkappen und zwei Rückenknöpfe."),text("One large back button.","Ein großer Rückenknopf."),text("A plain cushion over five blocks.","Ein glattes Polster über fünf Rollen."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
