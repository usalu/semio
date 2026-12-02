"""🎨 A red-shirted child springs forward in sunflower trainers."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/running-child", scale, pen={200:.06,500:.04}.get(scale))
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod = k.own_bead, k.noodle, k.own_rope
    b("shorts","pelvis","sky","cotton-short",(-.018,0,0),(.098,.088,.109))
    b("jersey","torso","cherry","cotton-jersey",(.117,.006,0),(.163,.088,.115))
    b("cheeks","head","cream","skin",(-.019,-.005,0),(.143,.122,.136))
    b("bouncy-crop","head","shade","hair",(.082,.014,0),(.069,.129,.135))
    b("button-nose","head","sunflower","skin",(-.033,-.124,0),(.037,.045,.045))
    b("running-pack","pack","grass","nylon-pack",(.094,.059,0),(.107,.063,.095))
    for s,sgn in (("l",1),("r",-1)):
        h("stride-"+s,"thigh-"+s,"ink","skin",0,.256,pick(.025,.027,.031,.037))
        h("calf-"+s,"shank-"+s,"ink","skin",0,.262,pick(.022,.024,.027,.033))
        b("short-leg-"+s,"thigh-"+s,"sky","cotton-short",(.05,0,0),(.075,.049,.05))
        b("heel-"+s,"foot-"+s,"sunflower","canvas-sneaker",(.021,.007,0),(.066,.04,.05))
        b("sneaker-"+s,"toe-"+s,"sunflower","canvas-sneaker",(.016,.03,0),(.066,.03,.052))
        h("arm-"+s,"arm-"+s,"ink","skin",0,.185,pick(.021,.024,.028,.032))
        h("forearm-"+s,"forearm-"+s,"ink","skin",0,.146,pick(.019,.022,.025,.03))
        b("swinging-fist-"+s,"hand-"+s,"cream","skin",(.041,.003,0),(.052,.038,.034))
        if scale<=200:
            b("eye-"+s,"head","ink","skin",(-.002,-.117,.05*sgn),(.02,.015,.02))
        if scale<=100:
            b("sock-"+s,"shank-"+s,"cream","cotton-sock",(.208,0,0),(.032,.033,.032))
            b("sleeve-"+s,"arm-"+s,"cherry","cotton-jersey",(.041,0,0),(.053,.038,.041))
        if scale==50:
            rod("lace-"+s,"foot-"+s,"cream","canvas-sneaker",(.028,.036,-.027),(.042,.036,.027),.007)
    if scale<=100:
        b("stray-curl","head","shade","hair",(.135,.026,.057),(.032,.034,.033))
    details=pick(text("Curl, laces and white socks.","Locke, Schnürsenkel und weiße Socken."),text("Turned socks and red sleeves.","Sockenbündchen und rote Ärmel."),text("Bright trainers and eye marks.","Bunte Schuhe und Augenpunkte."),text("Red jersey, little pack and running shoes.","Rotes Trikot, kleiner Rucksack und Laufschuhe."))
    k.carried()
    k.finish()
    story = text("A red-shirted child springs forward in sunflower trainers.","Ein Kind im roten Shirt springt in gelben Turnschuhen vor.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
