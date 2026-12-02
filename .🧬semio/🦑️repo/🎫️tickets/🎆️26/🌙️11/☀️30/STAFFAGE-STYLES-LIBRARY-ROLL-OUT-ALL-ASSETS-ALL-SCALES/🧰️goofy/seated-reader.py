"""🎨 A bench reader lifts a cream page above a green coffee cup."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/seated-reader", scale, pen=.04 if scale == 500 else None)
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod = k.own_bead, k.noodle, k.own_rope
    b("jeans-seat","pelvis","sky","denim",(-.016,.005,0),(.137,.139,.161))
    b("jumper","lumbar","cherry","knit-wool",(.124,.005,0),(.217,.129,.15))
    b("jumper-yoke","torso","cherry","knit-wool",(.124,.003,0),(.197,.131,.165))
    b("face","head","cream","skin",(-.041,-.015,0),(.151,.136,.145))
    b("bob","head","shade","hair",(.041,.032,0),(.1,.149,.153))
    b("nose","head","sunflower","skin",(-.052,-.141,0),(.043,.046,.048))
    for side,sgn in (("l",1),("r",-1)):
        h("denim-thigh-"+side,"thigh-"+side,"ink","denim",0,.411,pick(.037,.041,.046,.053))
        h("calf-"+side,"shank-"+side,"ink","denim",0,.413,pick(.029,.032,.038,.044))
        b("heel-"+side,"foot-"+side,"grass","canvas-sneaker",(.021,.005,0),(.085,.053,.064))
        b("toe-"+side,"toe-"+side,"grass","canvas-sneaker",(.014,.038,0),(.085,.038,.066))
        h("knitted-arm-"+side,"arm-"+side,"cherry","knit-wool",0,.312,pick(.037,.04,.045,.052))
        h("wrist-"+side,"forearm-"+side,"ink","knit-wool",0,.245,pick(.026,.029,.035,.041))
        b("hand-"+side,"hand-"+side,"cream","skin",(.067,.009,0),(.083,.048,.045))
        if scale<=200:
            b("eye-"+side,"head","ink","skin",(-.023,-.128,.058*sgn),(.027,.017,.024))
        if scale<=100:
            b("ribbed-cuff-"+side,"forearm-"+side,"sky","knit-wool",(.213,0,0),(.031,.039,.041))
    for side in ("l","r"):
        for i,v in enumerate((-.38,-.046)):
            rod("bench-foot-"+side+str(i),"frame-"+side,"shade","steel-zinc",(.029,v,0),(.411,v+.018,0),.029)
        rod("back-upright-"+side,"frame-"+side,"shade","steel-zinc",(.343,-.053,0),(.831,.008,0),.03)
    if scale<=100:
        for i,u in enumerate((.047,.157,.267,.377)):
            k.own("seat-slat-"+str(i),"seat","sunflower","wood-bench",[(u-.048,0,.022,.587),(u+.048,0,.022,.587)],w=-.16,exponent=4)
    else:
        k.own("bench-plank","seat","sunflower","wood-bench",[(0,0,.024,.583),(.43,0,.024,.583)],w=-.16,exponent=4)
    k.own("bench-back","backrest","sunflower","wood-bench",[(0,0,.023,.584),(.268,0,.023,.584)],w=-.16,exponent=4)
    k.own("book-cover","pad","sky","paper",[(0,0,.018,.112),(.207,0,.018,.112)],exponent=4)
    k.own("turning-page","page","cream","paper",[(0,.009,.006,.106),(.201,.009,.006,.106)],exponent=4)
    k.own("cup","cup","grass","paper-cup",[(0,0,.034,.034),(.111,0,.054,.054),(.123,0,.051,.051)])
    if scale<=200:
        b("cup-rim","cup","cream","paper-cup",(.118,0,0),(.012,.054,.054))
    if scale<=100:
        for i,u in enumerate((.061,.092,.123)):
            rod("type-line-"+str(i),"page","shade","paper",(u,.019,-.079),(u,.019,.057),.005)
    if scale==50:
        b("coffee","cup","shade","paper-cup",(.13,0,0),(.005,.039,.039))
    details=pick(text("Slatted bench, page lines and coffee rim.","Lattenbank, Textzeilen und Kaffeerand."),text("Four slats and three text lines.","Vier Latten und drei Textzeilen."),text("Separate page, cover and paper cup.","Getrenntes Blatt, Umschlag und Pappbecher."),text("Yellow bench, turning page and green cup.","Gelbe Bank, umblätternde Seite und grüner Becher."))
    k.carried()
    k.finish()
    story = text("A bench reader lifts a cream page above a green coffee cup.","Eine lesende Figur auf einer Bank hebt eine cremefarbene Seite über einen grünen Kaffeebecher.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
