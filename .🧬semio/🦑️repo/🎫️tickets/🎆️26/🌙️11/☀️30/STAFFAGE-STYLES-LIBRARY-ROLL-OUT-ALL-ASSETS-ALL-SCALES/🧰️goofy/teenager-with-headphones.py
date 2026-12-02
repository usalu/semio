"""🎨 Lemon earcups and a red sweatshirt frame a teenager absorbed in a phone."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/teenager-with-headphones", scale, pen={500:.04}.get(scale))
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    b("baggy-jeans","pelvis","sky","denim",(-.018,.001,0),(.146,.127,.148))
    loft("sweatshirt","torso","cherry","fleece-sweatshirt",[(-.086,.008,.126,.136),(-.012,.013,.147,.152),(.231,.011,.133,.153),(.34,0,.142,.162),(.399,0,.086,.117)])
    b("face","head","cream","skin",(-.049,-.009,0),(.154,.136,.146))
    b("shag","head","shade","hair",(.057,.026,0),(.102,.144,.151))
    b("nose","head","cherry","skin",(-.048,-.14,0),(.041,.045,.045))
    for s,sgn in (("l",1),("r",-1)):
        h("denim-"+s,"thigh-"+s,"ink","denim",0,.414,pick(.037,.041,.046,.054))
        h("shin-"+s,"shank-"+s,"ink","denim",0,.404,pick(.029,.032,.038,.045))
        b("heel-"+s,"foot-"+s,"grass","canvas-sneaker",(.021,.006,0),(.085,.052,.065))
        b("trainer-"+s,"toe-"+s,"grass","canvas-sneaker",(.013,.039,0),(.084,.039,.068))
        h("red-arm-"+s,"arm-"+s,"cherry","fleece-sweatshirt",0,.314,pick(.038,.041,.046,.053))
        h("sleeve-"+s,"forearm-"+s,"ink","fleece-sweatshirt",0,.247,pick(.027,.03,.035,.041))
        b("mitten-"+s,"hand-"+s,"cream","skin",(.066,.008,0),(.083,.045,.045))
        b("speaker-"+s,"head","sunflower","headphone-polymer",(-.012,.008,.15*sgn),(.074,.067,.039))
        rod("arch-"+s,"head","sky","headphone-polymer",(.018,.014,.157*sgn),(.134,.013,.061*sgn),pick(.02,.024,.027,.031))
        if scale<=200:
            b("eye-"+s,"head","ink","skin",(-.018,-.128,.054*sgn),(.026,.017,.022))
        if scale<=100:
            b("speaker-logo-"+s,"head","cherry","headphone-polymer",(-.01,.008,.187*sgn),(.026,.027,.009))
    rod("top-band","head","sky","headphone-polymer",(.134,.013,-.061),(.134,.013,.061),pick(.02,.024,.027,.031))
    loft("handset","phone","shade","phone-glass-metal",[(-.023,0,.047,.015),(-.013,0,.051,.016),(.139,0,.051,.016),(.152,0,.044,.015)],exponent=4)
    loft("glass","phone","sky","phone-glass-metal",[(-.009,0,.041,.008),(.132,0,.041,.008)],w=.019,exponent=4)
    if scale<=100:
        rod("progress-bar","phone","cream","phone-glass-metal",(.058,-.029,.025),(.058,.024,.025),.006)
    if scale==50:
        b("play-dot","phone","cherry","phone-glass-metal",(.095,0,.026),(.017,.017,.005))
    details=pick(text("Earcup emblems and a tiny player display.","Ohrmuschelzeichen und kleines Musikdisplay."),text("Separate ear pads and progress bar.","Getrennte Ohrpolster und Fortschrittsbalken."),text("Thick arch and two gold earcups.","Breiter Bügel und gelbe Ohrmuscheln."),text("Blue band and handheld screen.","Blauer Bügel und Handydisplay."))
    k.carried()
    k.finish()
    story = text("Lemon earcups and a red sweatshirt frame a teenager absorbed in a phone.","Zitronengelbe Ohrmuscheln und ein rotes Sweatshirt rahmen einen ins Handy vertieften Teenager.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface texture and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
