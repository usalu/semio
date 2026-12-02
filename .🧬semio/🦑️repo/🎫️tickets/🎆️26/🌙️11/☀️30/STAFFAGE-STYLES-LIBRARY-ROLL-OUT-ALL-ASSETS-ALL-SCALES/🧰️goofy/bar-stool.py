"""🎨 A cherry swivel cushion sits above splayed blue legs and a yellow foot hoop."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🛋️furniture/bar-stool",scale,pen={50:.10,100:.075,200:.045,500:.028}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    from math import cos,sin,tau
    for i,(dx,dz) in enumerate([(-1,-1),(-1,1),(1,-1),(1,1)]):
        x,z=dx*.164,dz*.164
        k.egg("shoe-"+str(i),"frame","ink","rubber","y",[(0,x,.029,.029),(.034,x,.028,.028)],cz=z)
        k.rope("leg-"+str(i),"frame","sky","chrome-steel",(x,.032,z),(dx*.079,.677,dz*.079),.023,.024)
    n=pick(16,12,10,8)
    for i in range(n):
        a,b=i*tau/n,(i+1)*tau/n
        k.rope("rest-"+str(i),"frame","sunflower","chrome-steel",(.204*cos(a),.266,.204*sin(a)),(.204*cos(b),.266,.204*sin(b)),.015,.015)
    k.bead("bearing","seat","ink","birch-plywood",(0,.690,0),(.205,.033,.206))
    k.bead("cushion","pad","cherry","pu-leatherette",(0,.730,0),(.238,.052,.240))
    k.egg("back","backrest","cherry","pu-leatherette","y",[(.698,-.153,.029,.148),(.742,-.172,.043,.167),(.836,-.186,.042,.165),(.870,-.189,.031,.12)])
    if scale<=100:
        for i,z in enumerate([-.081,.081]):k.bead("button-"+str(i),"backrest","sunflower","pu-leatherette",(-.152,.815,z),(.014,.019,.018))
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A cherry swivel cushion sits above splayed blue legs and a yellow foot hoop.","Ein rotes Drehpolster sitzt über ausgestellten blauen Beinen und gelbem Fußring.")
    details=pick(text("Sixteen foot-hoop segments and two yellow buttons.","Sechzehn Ringsegmente und zwei gelbe Knöpfe."),text("Twelve hoop segments.","Zwölf Ringsegmente."),text("Ten hoop segments and a plain back.","Zehn Ringsegmente und glatte Lehne."),text("An eight-sided yellow hoop.","Ein achteckiger gelber Ring."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
