"""🎨 A red-banded rising post shows its underground sleeve and blue hydraulic unit in section."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/retractable-bollard",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("bottom","sleeve","shade","steel-sleeve",0,-1.233,0,.149,.017,.149)
    for j,z in enumerate([-.141,.141]):
        box("guide-"+str(j),"sleeve","shade","steel-sleeve",0,-.631,z,.133,.603,.012)
    k.egg("frame","sleeve","ink","cast-iron-frame","y",[(-.022,0,.195,.195),(.002,0,.199,.199)])
    box("pump","hydraulic","sky","steel-hyd",.231,-.905,0,.127,.164,.083)
    k.egg("piston","hydraulic","sky","steel-hyd","y",[(-1.232,0,.042,.042),(-.272,0,.042,.042)])
    k.egg("post","shaft","cream","steel-grey","y",[(-1.145,0,.095,.095),(-1.10,0,.100,.100),(-.011,0,.100,.100),(.015,0,.091,.091)])
    for i,y in enumerate([-.225,-.113]):
        k.egg("band-"+str(i),"shaft","cherry","retro-film","y",[(y,0,.102,.102),(y+.047,0,.102,.102)])
    k.bead("cap-light","shaft","sunflower","pc-amber",(0,.013,0),(.071,.010,.071))
    for j in range(pick(5,4,2,0)):
        box("vent-"+str(j),"hydraulic","ink","steel-hyd",.249,-1.03+.048*j,-.085,.068,.005,.004)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A red-banded rising post shows its underground sleeve and blue hydraulic unit in section.","Ein Hubpoller mit roten Bändern zeigt im Schnitt seine unterirdische Hülse und blaue Hydraulik.")
    details=pick(text("Five pump slots.","Fünf Pumpenschlitze."),text("Four slots.","Vier Schlitze."),text("Two slots.","Zwei Schlitze."),text("Plain blue pump.","Glatte blaue Pumpe."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
