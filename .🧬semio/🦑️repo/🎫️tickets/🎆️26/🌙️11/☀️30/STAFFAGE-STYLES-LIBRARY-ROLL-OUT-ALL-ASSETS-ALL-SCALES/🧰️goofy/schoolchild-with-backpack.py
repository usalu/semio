"""🎨 A yellow bookbag with a blue pocket bobs behind a schoolchild."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/schoolchild-with-backpack", scale, pen=.04 if scale == 500 else None)
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod = k.own_bead, k.noodle, k.own_rope
    b("trousers","pelvis","shade","cotton-twill",(-.013,.003,0),(.108,.096,.117))
    k.own("school-jersey","torso","grass","cotton-jersey",[(-.04,.002,.083,.101),(.049,0,.097,.117),(.214,.002,.096,.121),(.276,.007,.072,.089)])
    b("face","head","cream","skin",(-.027,-.01,0),(.145,.126,.136))
    b("fringe","head","shade","hair",(.067,.009,0),(.08,.131,.143))
    b("nose","head","cherry","skin",(-.038,-.131,0),(.041,.041,.046))
    k.own("book-bag","pack","sunflower","polyester-pack",[(-.028,.079,.062,.087),(.014,.089,.082,.107),(.194,.091,.08,.105),(.233,.083,.059,.089)],exponent=2.8)
    for s,sgn in (("l",1),("r",-1)):
        h("cord-leg-"+s,"thigh-"+s,"ink","cotton-twill",0,.303,pick(.03,.033,.037,.043))
        h("lower-leg-"+s,"shank-"+s,"ink","cotton-twill",0,.309,pick(.024,.027,.031,.037))
        b("heel-"+s,"foot-"+s,"cherry","canvas-sneaker",(.02,.006,0),(.073,.046,.054))
        b("school-shoe-"+s,"toe-"+s,"cherry","canvas-sneaker",(.014,.034,0),(.067,.034,.054))
        h("arm-"+s,"arm-"+s,"grass","cotton-jersey",0,.212,pick(.028,.03,.034,.039))
        h("sleeve-"+s,"forearm-"+s,"ink","cotton-jersey",0,.167,pick(.021,.023,.027,.032))
        b("hand-"+s,"hand-"+s,"cream","skin",(.048,.002,0),(.061,.039,.037))
        if scale<=200:
            b("eye-"+s,"head","ink","skin",(-.009,-.119,.056*sgn),(.024,.017,.021))
        if scale<=100:
            rod("strap-"+s,"torso","sunflower","polyester-pack",(.27,-.031,.076*sgn),(.08,-.088,.065*sgn),.015)
            b("cuff-"+s,"forearm-"+s,"grass","cotton-jersey",(.146,0,0),(.023,.031,.033))
    if scale<=200:
        b("outside-pocket","pack","sky","polyester-pack",(.129,.163,0),(.068,.03,.078))
    if scale==50:
        b("name-tag","pack","cream","polyester-pack",(.132,.193,0),(.023,.008,.039))
        b("cowlick","head","shade","hair",(.119,.041,-.052),(.037,.042,.029))
    details=pick(text("Name tag, shoulder straps and cowlick.","Namensschild, Schulterriemen und Haarwirbel."),text("Shoulder straps and contrasting pocket.","Schulterriemen und abgesetzte Tasche."),text("Blue pocket and face marks.","Blaue Tasche und Augenpunkte."),text("Square satchel, green jersey and red shoes.","Eckiger Ranzen, grünes Oberteil und rote Schuhe."))
    k.carried()
    k.finish()
    story = text("A yellow bookbag with a blue pocket bobs behind a schoolchild.","Ein gelber Ranzen mit blauer Tasche wippt hinter einem Schulkind.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
