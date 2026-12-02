"""🎨 A golden sand biscuit is tied with four cherry tapes."""
import sys
from objects_board import Board, cos, sin, pi


def build(scale):
    k = Board("🪑️objects/beach-volleyball-court", scale)
    box, bead, bar, pick = k.box, k.bead, k.bar, k.pick
    box("sand-biscuit","sand","sunflower","sand-quartz",0,-.201,0,13,.199,9)
    for sign in (-1,1):
        box("end-tape"+str(sign),"sand","cherry","tape-webbing",sign*8,-.003,0,pick(.052,.063,.085,.12),.005,4.075)
        box("side-tape"+str(sign),"sand","cherry","tape-webbing",0,-.003,sign*4,8.05,.005,pick(.052,.063,.085,.12))
    for i,(x,z) in enumerate([(-2.2,-1.47),(-1.75,-1.23),(-1.35,-1.53),(6.1,5.32),(6.54,5.45)][:pick(5,3,2,0)]):
        bead("scallop"+str(i),"ripples","cream","sand-quartz",(x,-.013,z),(.23,.018,.12))
    if scale<=100:
        bead("heelprint","tread","shade","sand-quartz",(-2.7,.0,-1.30),(.15,.006,.105))
        bead("sand-lip","rims","sunflower","sand-quartz",(-2.71,-.033,-1.17),(.17,.004,.046))
    k.publish("A golden sand biscuit is tied with four cherry tapes", "Ein goldener Sandkeks trägt vier kirschrote Bänder", [["Four tapes and five little sand scallops","Vier Bänder und fünf Sandmuscheln"],["Four tapes and three scallops","Vier Bänder und drei Sandmuscheln"],["Two big sand scallops","Zwei große Sandmuscheln"],["Only the sand cushion and stout perimeter tapes","Sandkissen und kräftige Randbänder"]])


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
