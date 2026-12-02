"""🎨 A bright blue swinging bin hangs below a yellow rain hat; a russet ring and two labels mark its dented foot."""
import sys
from e_kit import Carry,text


def build(scale):
    k=Carry("🪑️objects/used-litter-bin-post",scale,pen={50:.095,100:.068,200:.042,500:.026}[scale])
    def pick(*v):return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    box("plinth","footing","shade","concrete-weathered",0,-.29,0,.149,.31,.149)
    k.rope("pole","post","cream","zinc-weathered",(0,-.475,0),(0,1.228,0),.031,.030)
    k.rope("cradle","carrier","shade","steel-rusted",(.012,.43,0),(.435,.43,0),.025,.018)
    k.egg("pail","liner-body","sky","zinc-weathered","y",[(.417,.247,.157,.15),(.449,.25,.185,.182),(.531,.239,.169,.173),(.869,.25,.195,.198),(1.014,.25,.191,.196),(1.033,.25,.190,.195)])
    k.egg("foot-ring","liner-body","shade","steel-rusted","y",[(.418,.251,.161,.157),(.438,.25,.183,.182),(.455,.25,.181,.18)])
    k.bead("dark-mouth","liner-body","ink","zinc-weathered",(.25,1.032,0),(.178,.005,.178))
    k.egg("canopy","hood","sunflower","zinc-weathered","y",[(1.151,.25,.213,.214),(1.168,.25,.213,.214),(1.215,.242,.118,.116),(1.278,.234,.019,.018)])
    for j,(y,z) in enumerate([(.752,-.073),(.644,.049)][:pick(2,2,1,1)]):
        k.bead("paper-"+str(j),"liner-body","cream","paperboard",(.425,y,z),(.009,.042,.034))
    for j,dx in enumerate([-.065,.003,.055][:pick(3,2,1,0)]):
        k.bead("litter-"+str(j),"litter","cream","paperboard",(.249+dx,.966,dx),(.041,.045,.036))
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A bright blue swinging bin hangs below a yellow rain hat; a russet ring and two labels mark its dented foot.","Ein blauer Schwenkeimer hängt unter gelbem Regendach; ein rostfarbener Ring und zwei Etiketten markieren seinen verbeulten Fuß.")
    details=pick(text("Two paper scraps and three litter pieces.","Zwei Papierflecken und drei Abfallstücke."),text("Two labels and a rust band.","Zwei Etiketten und ein Rostband."),text("A single label and dark opening.","Ein Etikett und eine dunkle Öffnung."),text("The conical hat shades the bin mouth.","Das Kegeldach beschattet die Eimeröffnung."))
    decisions=dict(essence=story,proportions=story,simplified=details,omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions,decisions,story,created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
