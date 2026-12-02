"""🎨 A green-sleeved figure waves an open hand above a bright red waist pack."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/waving-person", scale, pen={500:.04}.get(scale))
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    b("jeans","pelvis","sky","denim",(-.027,.001,0),(.143,.121,.149))
    b("pullover","lumbar","grass","fleece-sweatshirt",(.126,.004,0),(.209,.126,.149))
    b("yoke","torso","grass","fleece-sweatshirt",(.129,.003,0),(.187,.125,.159))
    b("chin","head","cream","skin",(-.034,-.006,0),(.159,.135,.147))
    b("side-sweep","head","shade","hair",(.069,.024,0),(.087,.139,.149))
    b("button-nose","head","cherry","skin",(-.047,-.139,0),(.043,.047,.049))
    for s,sgn in (("l",1),("r",-1)):
        h("denim-leg-"+s,"thigh-"+s,"ink","denim",0,.413,pick(.037,.041,.046,.054))
        h("shin-"+s,"shank-"+s,"ink","denim",0,.404,pick(.028,.031,.037,.044))
        b("heel-"+s,"foot-"+s,"sunflower","canvas-sneaker",(.021,.005,0),(.086,.053,.063))
        b("toe-"+s,"toe-"+s,"sunflower","canvas-sneaker",(.014,.04,0),(.083,.04,.067))
        h("upper-sleeve-"+s,"arm-"+s,"grass","fleece-sweatshirt",0,.314,pick(.036,.039,.045,.052))
        h("lower-sleeve-"+s,"forearm-"+s,"ink","fleece-sweatshirt",0,.247,pick(.026,.029,.035,.041))
        b("palm-"+s,"hand-"+s,"cream","skin",(.054,0,0),(.073,.044,.058))
        rod("thumb-"+s,"hand-"+s,"cream","skin",(.043,.005,.033*sgn),(.089,.021,.081*sgn),pick(.02,.023,.027,.03))
        if scale<=200:
            b("eye-"+s,"head","ink","skin",(-.013,-.124,.056*sgn),(.025,.017,.021))
        if scale<=100:
            for digit,z in (("index",-.033),("middle",0),("little",.035)):
                rod(digit+"-"+s,"hand-"+s,"cream","skin",(.084,.001,z),(.151-abs(z)*.33,.012,z*1.35),.017)
        if scale==50:
            b("wristband-"+s,"forearm-"+s,"sky","fleece-sweatshirt",(.217,0,0),(.028,.039,.039))
    b("belt-pouch","belt-bag","cherry","nylon-belt-bag",(.014,-.015,0),(.074,.05,.123))
    if scale<=200:
        rod("zip","belt-bag","sunflower","nylon-belt-bag",(.043,-.055,-.084),(.042,-.055,.084),.012)
    if scale<=100:
        b("zip-pull","belt-bag","shade","nylon-belt-bag",(.033,-.061,-.078),(.023,.011,.013))
    details=pick(text("Spread fingers, wristbands and zipper pull.","Gespreizte Finger, Bündchen und Reißverschlusslasche."),text("Separate fingers and pouch zip.","Getrennte Finger und Taschenreißverschluss."),text("Open mitten and red waist pack.","Offene Hand und rote Gürteltasche."),text("Swollen palms and yellow shoes.","Große Handflächen und gelbe Schuhe."))
    k.carried()
    k.finish()
    story = text("A green-sleeved figure waves an open hand above a bright red waist pack.","Eine Figur in grünem Pullover winkt über einer leuchtend roten Gürteltasche.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface texture and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
