"""🎨 A stepped high chair perches on a blue mat with a red tray and a soft replacement glide."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🛋️furniture/used-high-chair",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("tile","mat","sky","eva-foam",-.010,.006,0,.300,.006,.300)
    for side,z in [("r",-.221),("l",.221)]:
        f="runner-"+side
        box(f,f,"shade","beech-lacquered",0,.050,z,.268,.028,.023)
        for i,x in enumerate([-.229,.219]):box(f+"-pad-"+str(i),f,"cream" if i==0 and side=="l" else "ink","wool-felt" if i==0 and side=="l" else "pp-glide",x,.018,z,.023,.006,.019)
        f="upright-"+side
        k.rope(f,f,"sunflower","beech-lacquered",(.096,.048,z),(-.199,.773,z),.032,.029)
        for j in range(pick(6,4,2,0)):
            y=.198+j*.061;x=.096-(y-.048)*.406
            box(f+"-groove-"+str(j),f,"shade","beech-lacquered",x,y,z*1.110,.022,.003,.003)
    for j,y in enumerate([.627,.753]):box("back-"+str(j),"backrest","sunflower","beech-plywood",-.152-(y-.627)*.31,y,0,.021,.047,.212)
    box("seat","seat","cherry","beech-plywood",.010,.464,0,.159,.010,.221)
    box("foot","footplate","sunflower","beech-plywood",.080,.244,0,.166,.012,.225)
    box("tray","bow","cherry","polypropylene",.163,.595,0,.063,.017,.238)
    for j,z in enumerate([-.211,.211]):k.rope("tray-arm-"+str(j),"bow","cherry","polypropylene",(-.114,.554,z),(.168,.594,z),.018,.016)
    k.rope("stretcher","stretcher","shade","beech-lacquered",(.056,.114,-.208),(.056,.114,.208),.021,.021)
    if scale<=200:
        k.carried()
        k.finish()
    story=text("A stepped high chair perches on a blue mat with a red tray and a soft replacement glide.","Ein Treppenhochstuhl steht auf blauer Matte mit rotem Bügel und weichem Ersatzgleiter.")
    details=pick(text("Six dark groove mouths.","Sechs dunkle Nutöffnungen."),text("Four groove mouths.","Vier Nutöffnungen."),text("Two broad grooves.","Zwei breite Nuten."),text("Plain uprights.","Glatte Holme."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
