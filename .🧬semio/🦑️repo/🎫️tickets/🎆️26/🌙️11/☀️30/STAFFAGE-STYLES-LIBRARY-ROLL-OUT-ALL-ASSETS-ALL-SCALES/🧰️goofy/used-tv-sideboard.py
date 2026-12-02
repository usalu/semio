"""🎨 A yellowed TV cabinet holds two taped flaps and a central red drawer with a beech button."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🛋️furniture/used-tv-sideboard",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    for i,x in enumerate([.056,.342]):
        for j,z in enumerate([-.80,0,.80]):box("glide-"+str(i)+str(j),"carcass","ink","pp-feet",x,.014,z,.031,.014,.032)
    box("bottom","carcass","shade","chipboard-white-foil",.192,.037,0,.192,.012,.896)
    for i,z in enumerate([-.889,-.297,.297,.889]):box("wall-"+str(i),"carcass","cream","chipboard-white-foil",.192,.236,z,.192,.196,.010)
    box("back","carcass","shade","hdf-back",.005,.244,0,.005,.190,.887)
    box("shelf","carcass","cream","chipboard-white-foil",.193,.194,0,.190,.009,.290)
    k.bead("cable","carcass","ink","hdf-back",(.011,.313,.026),(.006,.026,.026))
    box("top","carcass","sunflower","chipboard-yellowed-foil",.200,.440,0,.200,.010,.9)
    box("shadow","carcass","cream","chipboard-white-foil",.21,.451,0,.108,.001,.244)
    for f,z in [("flap-l",.596),("flap-r",-.596)]:
        box(f,f,"cream","chipboard-white-foil",.389,.235,z,.009,.192,.293)
        box(f+"-pull",f,"shade","aluminium-handle",.415,.365,z,.013,.012,.067)
        box(f+"-tape",f,"sunflower","packing-tape",.400,.390,z*1.28,.002,.035,.021)
    box("drawer","drawer","cherry","chipboard-white-foil",.387,.114,0,.011,.068,.287)
    k.bead("knob","drawer","sunflower","beech-knob",(.410,.122,0),(.018,.021,.022))
    if scale<=200:box("price","carcass","cream","paper-label",.329,.452,.451,.034,.001,.051)
    for i in range(pick(3,2,0,0)):box("label-line-"+str(i),"carcass","ink","paper-label",.319+.010*i,.454,.451,.002,.001,.028)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A yellowed TV cabinet holds two taped flaps and a central red drawer with a beech button.","Ein vergilbtes TV-Sideboard trägt zwei zugeklebte Klappen und eine rote Mittelschublade mit Buchenknopf.")
    details=pick(text("Three price-label lines.","Drei Zeilen am Preisetikett."),text("Two label lines.","Zwei Etikettzeilen."),text("Blank price label.","Leeres Preisetikett."),text("Pale TV footprint.","Helle TV-Standspur."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
