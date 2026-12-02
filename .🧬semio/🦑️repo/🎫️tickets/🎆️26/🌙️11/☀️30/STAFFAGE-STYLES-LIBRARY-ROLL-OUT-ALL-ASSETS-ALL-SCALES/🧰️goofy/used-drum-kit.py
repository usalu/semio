"""🎨 Five bright drums nest inside brown road cases on a blue platform, alongside the bronze cymbals and red throne."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-drum-kit",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("rolled-rug","rug","shade","carpet",.265,.004,-.34,.941,.004,.90)
    box("cart-deck","trolley","sky","plywood",-.05,.165,.91,.60,.030,.347)
    for bone,x in [("trolley-wheels-front",.43),("trolley-wheels-rear",-.53)]:
        for i,z in enumerate([.643,1.169]):k.bead(bone+str(i),bone,"ink","tpr-wheel",(x,.063,z),(.062,.063,.029))
    for name,bone,x,z,y,h,r,sw in [("kick","kick",.215,.91,.195,.55,.336,"cherry"),("floor","floor-tom",-.385,.91,.195,.44,.255,"grass"),("tom12","tom12",.215,.91,.745,.270,.20,"sky"),("tom10","tom10",.215,.91,1.015,.25,.173,"sunflower"),("snare","snare",-.385,.91,.635,.193,.206,"cream")]:
        b="case-"+name
        k.egg("shell-"+name,b,"shade","pe-case","y",[(y,x,r*.95,r*.95),(y+.022,x,r,r),(y+h-.023,x,r,r),(y+h,x,r*.95,r*.95)],cz=z)
        k.egg("barrel-"+name,bone,sw,"birch-ply","y",[(y+.025,x,r*.82,r*.82),(y+h*.85,x,r*.84,r*.84)],cz=z)
        k.bead("skin-"+name,bone,"cream","pet-head",(x,y+h*.855,z),(r*.84,.007,r*.84))
        k.bead("grip-"+name,b,"ink","rubber",(x,y+h*.48,z+r*.96),(r*.35,.016,.018))
        if scale<=100:k.bead("label-"+name,b,"sunflower","pe-case",(x+r*.94,y+h*.55,z),(.012,.029,.052))
    for name,x,z,y,r in [("crash",.95,.28,1.10,.248),("ride",.95,-1,1.10,.26),("hihat",.38,.12,.58,.178),("snare",.30,-.22,.32,.107)]:
        bone=name+"-stand"
        for j,(dx,dz) in enumerate([(-.16,-.075),(.154,-.075),(0,.160)]):
            k.rope(name+"-foot"+str(j),bone,"ink","chrome-steel",(x,.154,z),(x+dx,.007,z+dz),.012,.008)
        k.rope(name+"-post",bone,"cream","chrome-steel",(x,.024,z),(x,y,z),.015,.010)
        if name!="snare":
            cym=name+"-cymbal" if name!="hihat" else "hihat-upper"
            k.egg(name+"-dish",cym,"sunflower","bronze-b20","y",[(y-.013,x,r,r),(y,x,r*.98,r*.98),(y+.019,x,.039,.039)],cz=z)
    k.rope("throne-post","throne","ink","chrome-steel",(0,.031,-.34),(0,.36,-.34),.03,.024)
    k.bead("pillow","throne-seat","cherry","vinyl-seat",(0,.40,-.34),(.168,.040,.142))
    box("pedal","kick-footboard","sky","alu-cast",.414,.027,-.34,.125,.02,.055)
    k.rope("beater","kick-beater","cream","felt",(.55,.143,-.34),(.613,.33,-.34),.012,.031)
    if scale<=500:
        k.carried()
        for part in k.near:
            if part.startswith("shell-"):k.near[part].update(e=3,f=3,p=3)
            if part.startswith(("grip-","label-")):k.near[part].update(e=4,f=4,p=4)
        k.finish()
    story=text("Five bright drums nest inside brown road cases on a blue platform, alongside the bronze cymbals and red throne.","Fünf bunte Trommeln stecken in braunen Transportkoffern auf einem blauen Wagen neben bronzenen Becken und rotem Hocker.")
    details=pick(text("Case handles, labels and bronze dishes.","Koffergriffe, Schilder und Bronzebecken."),text("Labelled stack and tucked-in stands.","Beschrifteter Stapel und eingeklappte Ständer."),text("Five broad cases with dark handles.","Fünf breite Koffer mit dunklen Griffen."),text("Two stacks beside the cymbal stands.","Zwei Stapel neben den Beckenständern."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
