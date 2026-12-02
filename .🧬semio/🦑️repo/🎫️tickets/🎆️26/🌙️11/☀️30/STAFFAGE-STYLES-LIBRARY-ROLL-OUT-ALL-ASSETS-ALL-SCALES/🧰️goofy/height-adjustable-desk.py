"""🎨 A blue sit-stand desk lifts a yellow top, red laptop and bright screen."""
import sys
from e_kit import Carry, text


def build(scale):
    k = Carry("🛋️furniture/height-adjustable-desk",scale,pen={50:.10,100:.075,200:.045,500:.028}[scale])
    def pick(*v):
        return v[(50,100,200,500).index(scale)]
    def box(part,bone,sw,mat,x,y,z,rx,ry,rz):
        k.egg(part,bone,sw,mat,"y",[(y-ry,x,rx*.97,rz*.97),(y-ry*.68,x,rx,rz),(y+ry*.68,x,rx,rz),(y+ry,x,rx*.97,rz*.97)],exponent=7,cz=z)
    for side,x in [("left",.25),("right",1.35)]:
        foot="foot-"+side;stage="stage-"+side;col="column-"+side
        box(foot,foot,"sky","steel-desk",x,.024,0,.071,.024,.338)
        box("lower-"+side,foot,"sky","steel-desk",x,.225,0,.061,.192,.055)
        box(stage,stage,"cream","steel-desk",x,.40,0,.047,.165,.044)
        box(col,col,"sky","steel-desk",x,.548,0,.035,.15,.035)
        box("motor-"+side,"top","ink","equipment-housing",x,.668,0,.10,.043,.073)
    box("top","top","sunflower","particleboard-laminate",.8,.714,0,.8,.024,.400)
    box("crossbar","top","sky","steel-desk",.80,.645,.045,.58,.036,.027)
    box("monitor-foot","top","ink","equipment-housing",.80,.754,.175,.155,.014,.085)
    box("monitor-post","top","sky","steel-desk",.80,.874,.181,.035,.118,.023)
    box("monitor","screen-tilt","ink","equipment-housing",.80,1.008,.182,.306,.17,.020)
    box("glass","screen-tilt","sky","display-glass",.80,1.010,.161,pick(.288,.283,.277,.266),.15,.003)
    box("laptop","top","cherry","equipment-housing",.353,.757,-.153,.173,.013,.117)
    if scale<=100:k.bead("badge","top","cream","equipment-housing",(.353,.771,-.153),(.040,.004,.024))
    if scale==50:box("controller","top","ink","equipment-housing",1.27,.684,-.369,.086,.016,.034)
    if scale<=500:
        k.carried()
        k.finish()
    story=text("A blue sit-stand desk lifts a yellow top, red laptop and bright screen.","Ein blauer Sitz-Steh-Tisch hebt eine gelbe Platte mit rotem Laptop und hellem Bildschirm.")
    details=pick(text("Controller, logo and narrow screen rim.","Bedienfeld, Logo und schmaler Bildschirmrand."),text("Laptop badge and blue glass.","Laptopzeichen und blaues Glas."),text("Plain laptop and wide bezel.","Glatter Laptop und breiter Rand."),text("Thick monitor rim and red laptop.","Dicker Bildschirmrand und roter Laptop."))
    decisions=dict(essence=story, proportions=story, simplified=details, omitted=text("Fine surface textures.","Feine Oberflächentexturen."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
