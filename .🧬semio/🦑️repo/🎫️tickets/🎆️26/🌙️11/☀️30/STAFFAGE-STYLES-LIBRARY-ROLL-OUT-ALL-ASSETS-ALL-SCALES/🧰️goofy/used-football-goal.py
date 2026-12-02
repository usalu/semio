"""🎨 A sagging cream crossbar spans a blue wire cage, with rusty post feet and a patched ball on the bare goalmouth."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-football-goal",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("scuffed-mouth","goal-mouth","shade","soil-compacted",-.20,-.041,0,1.45,.035,2.50)
    for i,(tag,z) in enumerate([("left",2.54),("right",-2.54)]):
        box("sleeve-"+tag,"ground","shade","concrete-c20",0,-.30,z,.18,.30,.20)
        box("post-"+tag,"post-"+tag,"cream","steel-white-coated",0,.799,z,.041,1.241,.041)
        box("rust-"+tag,"post-"+tag,"cherry","steel-rusted",0,.100,z,.043,.082,.043)
        for j,(a,b) in enumerate([((0,.042,z),(-1.50,.042,z)),((-1.50,.042,z),(-.80,1.976,z)),((-.80,1.976,z),(0,2.04,z))]):
            k.rope(tag+"-bow-"+str(j),"side-"+tag,"sky","steel-galvanised-weathered",a,b,.027,.027)
    for j,(a,b) in enumerate([(-2.54,0),(0,2.54)]):
        k.rope("bar-"+str(j),"crossbar","cream","steel-white-coated",(0,2.009+.030*abs(a)/2.54,a),(0,2.009+.030*abs(b)/2.54,b),.041,.041)
    for y,x,b in [(.041,-1.50,"rear-bottom"),(1.976,-.80,"rear-top")]:k.rope(b,b,"sky","steel-galvanised-weathered",(x,y,-2.54),(x,y,2.54),.026,.026)
    rows=pick(9,7,5,4);cols=pick(21,17,13,9)
    for i in range(cols):
        z=-2.51+5.02*i/(cols-1);r=pick(.009,.013,.017,.024)
        k.rope("mesh-u-"+str(i),"mesh","sky","steel-mesh-galvanised",(-1.50,.046,z),(-.80,1.97,z),r,r)
    for i in range(1,rows):
        f=i/rows;x=-1.50+.70*f;y=.046+1.924*f
        k.rope("mesh-w-"+str(i),"mesh","sky","steel-mesh-galvanised",(x,y,-2.54),(x,y,2.54),r,r)
    k.bead("ball","ball","sunflower","football-pu",(-.90,.11,1.60),(.109,.11,.11))
    for j,z in enumerate([-.049,.061][:pick(2,2,1,1)]):k.bead("patch-"+str(j),"ball","ink","football-pu",(-.817,.129,1.60+z),(.025,.027,.024))
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A sagging cream crossbar spans a blue wire cage, with rusty post feet and a patched ball on the bare goalmouth.","Eine durchhängende helle Latte überspannt einen blauen Drahtkäfig mit rostigen Pfostenfüßen und geflicktem Ball im kahlen Torraum.")
    details=pick(text("Twenty-one mesh uprights and nine tiers.","Einundzwanzig Gitterstäbe und neun Ebenen."),text("Seventeen uprights and seven tiers.","Siebzehn Stäbe und sieben Ebenen."),text("Thirteen uprights and a ball patch.","Dreizehn Stäbe und ein Ballfleck."),text("Nine broad bars in the rear cage.","Neun breite Stäbe im hinteren Käfig."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
