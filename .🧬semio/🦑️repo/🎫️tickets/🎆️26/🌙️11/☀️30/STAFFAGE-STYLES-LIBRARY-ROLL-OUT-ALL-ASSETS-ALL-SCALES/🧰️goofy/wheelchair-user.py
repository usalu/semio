"""🎨 A red-fleeced wheelchair user pushes a blue chair with open wheels and gold hubs."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/wheelchair-user", scale, pen={500:.04}.get(scale))
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    b("jeans-seat","pelvis","sky","denim",(-.027,.007,0),(.142,.133,.153))
    b("fleece","lumbar","cherry","fleece",(.133,.008,0),(.213,.135,.158))
    b("shoulders","torso","cherry","fleece",(.139,.004,0),(.193,.14,.167))
    b("cheeks","head","cream","skin",(-.041,-.006,0),(.156,.141,.15))
    b("beanie","head","grass","knit-wool",(.068,.015,0),(.095,.144,.158))
    b("nose","head","sunflower","skin",(-.047,-.145,0),(.044,.045,.047))
    b("seat-cushion","frame","shade","foam",(.151,.192,0),(.232,.052,.224))
    b("back-cushion","frame","sky","foam",(-.064,.394,0),(.047,.214,.214))
    circle=[(1,0),(.924,.383),(.707,.707),(.383,.924),(0,1),(-.383,.924),(-.707,.707),(-.924,.383),(-1,0),(-.924,-.383),(-.707,-.707),(-.383,-.924),(0,-1),(.383,-.924),(.707,-.707),(.924,-.383),(1,0)]
    tyre=pick(.021,.023,.027,.03)
    reach=.305-tyre
    for s,sgn in (("l",1),("r",-1)):
        z=.278*sgn
        h("denim-knee-"+s,"thigh-"+s,"ink","denim",0,.426,pick(.038,.041,.046,.054))
        h("calf-"+s,"shank-"+s,"ink","denim",0,.43,pick(.029,.032,.038,.045))
        b("heel-"+s,"foot-"+s,"sunflower","canvas-sneaker",(.021,.007,0),(.086,.052,.062))
        b("shoe-"+s,"toe-"+s,"sunflower","canvas-sneaker",(.013,.035,0),(.081,.036,.065))
        h("upper-arm-"+s,"arm-"+s,"cherry","fleece",0,.323,pick(.037,.04,.045,.053))
        h("lower-arm-"+s,"forearm-"+s,"ink","fleece",0,.255,pick(.026,.029,.035,.041))
        b("push-glove-"+s,"hand-"+s,"shade","leather-glove",(.069,.008,0),(.086,.047,.048))
        for i,(p,q) in enumerate(zip(circle,circle[1:])):
            rod("tyre-"+s+str(i),"rear-wheel","ink","rubber",(p[0]*reach,p[1]*reach,z),(q[0]*reach,q[1]*reach,z),tyre)
        for i,(x,y) in enumerate(pick([(.268,0),(.224,.149),(.104,.248),(0,.269),(-.15,.223),(-.247,.104)],[(.265,0),(.188,.188),(0,.265),(-.188,.188)],[(.265,0),(0,.265)],[(.186,.186),(-.186,.186)])):
            rod("spoke-"+s+str(i),"rear-wheel","shade","aluminium",(-x,-y,z),(x,y,z),pick(.008,.012,.017,.022))
        k.own_wheel("hub-"+s,"rear-wheel","sunflower","aluminium",(0,0,z),.052,.032)
        k.own_wheel("castor-"+s,"castor","shade","rubber",(0,0,.207*sgn),.0678,.023)
        rod("side-frame-"+s,"frame","sky","aluminium",(-.049,.132,.197*sgn),(.426,-.064,.197*sgn),.029)
        rod("push-post-"+s,"frame","shade","aluminium",(-.018,.132,.192*sgn),(-.083,.643,.192*sgn),.024)
        rod("foot-bar-"+s,"frame","shade","aluminium",(.325,.087,.189*sgn),(.552,-.206,.189*sgn),.024)
        if scale<=200:
            b("eye-"+s,"head","ink","skin",(-.014,-.129,.055*sgn),(.026,.017,.022))
        if scale<=100:
            b("push-handle-"+s,"frame","shade","rubber",(-.122,.637,.192*sgn),(.067,.029,.03))
        if scale==50:
            b("cuff-"+s,"forearm-"+s,"grass","knit-wool",(.22,0,0),(.029,.04,.043))
    b("foot-board","frame","sky","aluminium",(.593,-.204,0),(.115,.021,.207))
    details=pick(text("Six spoke pairs, push grips and wool cuffs.","Sechs Speichenpaare, Schiebegriffe und Wollbündchen."),text("Four spoke pairs and separate castors.","Vier Speichenpaare und einzelne Lenkräder."),text("Cross spokes, cushion and foot board.","Kreuzspeichen, Polster und Fußbrett."),text("Open wheels, yellow hubs and blue chair frame.","Offene Räder, gelbe Naben und blauer Rollstuhlrahmen."))
    k.carried()
    k.finish()
    story = text("A red-fleeced wheelchair user pushes a blue chair with open wheels and gold hubs.","Eine Figur im roten Fleece bewegt einen blauen Rollstuhl mit offenen Rädern und gelben Naben.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface texture and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
