"""🎨 A toddler in gold shorts balances on bright red first shoes."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/walking-toddler", scale, pen={100:.08,200:.06,500:.04}.get(scale))
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    b("diaper-shorts","pelvis","sunflower","cotton-short",(-.019,0,0),(.094,.073,.088))
    b("tee","torso","sky","cotton-jersey",(.102,-.002,0),(.133,.079,.095))
    b("cheeks","head","cream","skin",(-.019,-.005,0),(.123,.1,.111))
    b("tuft","head","shade","hair",(.079,.014,0),(.059,.097,.106))
    b("nose","head","cherry","skin",(-.026,-.092,0),(.033,.029,.034))
    for s,sgn in (("l",1),("r",-1)):
        h("little-leg-"+s,"thigh-"+s,"ink","skin",0,.175,pick(.019,.021,.026,.031))
        h("calf-"+s,"shank-"+s,"ink","skin",0,.178,pick(.017,.019,.022,.028))
        b("short-leg-"+s,"thigh-"+s,"sunflower","cotton-short",(.038,0,0),(.052,.038,.039))
        b("heel-"+s,"foot-"+s,"cherry","canvas-sneaker",(.013,.011,0),(.051,.03,.04))
        b("squeaky-shoe-"+s,"toe-"+s,"cherry","canvas-sneaker",(.01,.025,0),(.05,.025,.041))
        h("balancing-arm-"+s,"arm-"+s,"ink","skin",0,.129,pick(.018,.02,.023,.029))
        h("forearm-"+s,"forearm-"+s,"ink","skin",0,.102,pick(.016,.018,.021,.026))
        b("fist-"+s,"hand-"+s,"cream","skin",(.032,.002,0),(.045,.033,.03))
        if scale<=200:
            b("eye-"+s,"head","ink","skin",(.001,-.092,.045*sgn),(.021,.013,.017))
        if scale<=100:
            b("sock-"+s,"shank-"+s,"cream","cotton-sock",(.143,0,0),(.028,.028,.029))
            b("capped-sleeve-"+s,"arm-"+s,"sky","cotton-jersey",(.031,0,0),(.04,.029,.035))
    if scale<=100:
        b("cowlick","head","shade","hair",(.115,.033,-.027),(.032,.026,.03))
    if scale==50:
        b("tee-dot","torso","cream","cotton-jersey",(.122,-.081,0),(.026,.009,.023))
    details=pick(text("Cowlick, printed tee and socks.","Haarwirbel, bedrucktes Shirt und Socken."),text("Curled hair and puff sleeves.","Haarlocke und Puffärmel."),text("Short legs, red shoes and eye dots.","Kurze Beine, rote Schuhe und Augenpunkte."),text("Yellow shorts and outstretched hands.","Gelbe Shorts und ausgestreckte Hände."))
    k.carried()
    k.finish()
    story = text("A toddler in gold shorts balances on bright red first shoes.","Ein Kleinkind in gelben Shorts balanciert auf leuchtend roten Lauflernschuhen.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface texture and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
