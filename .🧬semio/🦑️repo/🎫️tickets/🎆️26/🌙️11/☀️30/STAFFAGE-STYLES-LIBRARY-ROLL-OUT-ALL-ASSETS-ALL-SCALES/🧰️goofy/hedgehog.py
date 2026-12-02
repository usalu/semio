"""🌿 A low spiny dome narrows to a long cream snout and button nose."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🐕️animals/hedgehog",scale,pen={50:.034,100:.022,200:.015,500:.010}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    k.bead("coat","trunk","shade","spines",(.054,.000,0),(.124,.056,.071))
    k.egg("snout","head","cream","face-fur","x",[(.132,-.010,.041,.046),(.166,-.014,.039,.037),(.204,-.023,.022,.024),(.225,-.024,.012,.012)])
    k.bead("nose","head","ink","bare-skin",(.226,-.024,0),(.015,.014,.016))
    for sg,side in [(-1,"n"),(1,"f")]:
        k.bead("eye-"+side,"head","ink","bare-skin",(.178,-.002,sg*.026),(.008,.009,.007))
        k.bead("ear-"+side,"head","shade","face-fur",(.153,.017,sg*.032),(.014,.017,.007))
        for name in ("forepaw","hindpaw"):
            shin=("forearm" if name=="forepaw" else "shank")+"-"+side
            x,y,z=k.frame(name+"-"+side)[0]
            k.rope(shin,shin,"shade","belly-fur",k.frame(shin)[0],(x,y+.004,z),.011,.006)
            f=name+"-"+side;x,y,z=k.frame(f)[0]
            k.bead(f,f,"shade","bare-skin",(x+.005,y+.0003,z),(.018,.006,.010))
    for j,(x,z) in enumerate([(-.040,0),(-.014,-.028),(-.010,.029),(.024,0),(.044,.045),(.046,-.042),(.077,-.02),(.084,.018),(.111,0)][:pick(9,6,4,3)]):
        f="trunk" if x<.060 else "chest"
        k.rope("quill-"+str(j),f,"cream","spines",(x,.034,z),(x-.014,.058,z*1.10),.004,.0015)
    if scale <= 100:
        k.carried()
        k.finish()
    story=text("A low spiny dome narrows to a long cream snout and button nose.","Eine niedrige Stachelkuppel verjüngt sich zu heller Schnauze und Knopfnase.")
    details=pick(text("Nine pale quills on a dark dome.","Neun helle Stacheln auf dunkler Kuppel."),text("Six pale quills.","Sechs helle Stacheln."),text("Four raised quills on the body.","Vier erhabene Stacheln am Körper."),text("Three light quills.","Drei helle Stacheln."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
