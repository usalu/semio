"""🎨 Golden oak slats span two blue end frames with looped arms."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🛋️furniture/park-bench",scale,pen={50:.10,100:.075,200:.045,500:.028}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    for f,x in [("end-left",.12),("end-right",1.68)]:
        for i,z in enumerate([-.204,.204]):
            box(f+"-shoe-"+str(i),f,"ink","steel-painted",x,.019,z,.047,.019,.057)
            k.rope(f+"-leg-"+str(i),f,"sky","steel-painted",(x,.032,z),(x,.42,z*.77),.030,.029)
        k.rope(f+"-runner",f,"sky","steel-painted",(x,.403,-.233),(x,.403,.223),.028,.028)
        k.rope(f+"-stay",f,"sky","steel-painted",(x,.397,.179),(x,.826,.269),.027,.023)
        k.rope(f+"-arm-post",f,"sky","steel-painted",(x,.408,-.170),(x,.58,-.16),.022,.025)
        k.rope(f+"-arm",f,"sky","steel-painted",(x,.582,-.165),(x,.603,.205),.033,.031)
    for j,z in enumerate([-.219,-.109,.002,.112,.219]):
        box("seat-"+str(j),"seat","sunflower","oak-timber",.9,.441,z,.90,.026,.051)
    for j,(y,z) in enumerate([(.576,.210),(.691,.232),(.804,.254)]):
        box("back-"+str(j),"backrest","sunflower","oak-timber",.90,y,z,.90,.046,.030)
        if scale<=100:
            for i,x in enumerate([.12,1.68]):k.bead("bolt-"+str(j)+str(i),"backrest","ink","steel-painted",(x,y,z-.030),(.012,.012,.007))
    if scale==50:k.bead("knot","seat","shade","oak-timber",(1.09,.470,-.108),(.054,.004,.014))
    if scale==500:box("seat-under","seat","shade","oak-timber",.9,.413,0,.87,.018,.224)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("Golden oak slats span two blue end frames with looped arms.","Goldene Eichenlatten überspannen zwei blaue Endgestelle mit Bügelarmlehnen.")
    details=pick(text("Bolt heads and one oak knot.","Schraubenköpfe und ein Astauge."),text("Six backrest bolts.","Sechs Lehnenbolzen."),text("Clean slat silhouettes.","Klare Lattensilhouetten."),text("A dark underside unites the slats.","Eine dunkle Unterseite verbindet die Latten."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
