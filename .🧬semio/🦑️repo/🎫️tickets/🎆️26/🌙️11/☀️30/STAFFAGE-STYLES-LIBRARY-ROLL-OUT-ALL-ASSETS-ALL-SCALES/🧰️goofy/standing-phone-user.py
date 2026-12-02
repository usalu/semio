"""🎨 A ponytailed listener bends over a blue phone between cherry-red headphones."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/standing-phone-user", scale, pen=.04 if scale == 500 else None)
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod = k.own_bead, k.noodle, k.own_rope
    b("jeans","pelvis","sky","denim",(-.027,0,0),(.137,.116,.153))
    b("oversized-fleece","torso","grass","fleece-sweatshirt",(.19,.012,0),(.251,.134,.161))
    b("face","head","cream","skin",(-.033,-.006,0),(.154,.127,.144))
    b("hair","head","shade","hair",(.058,.024,0),(.094,.133,.151))
    b("tail","ponytail","shade","hair",(.079,-.027,0),(.105,.058,.063))
    b("nose","head","sunflower","skin",(-.048,-.131,0),(.043,.047,.045))
    for side,sgn in (("l",1),("r",-1)):
        h("legging-"+side,"thigh-"+side,"ink","denim",0,.413,pick(.037,.041,.046,.054))
        h("shin-"+side,"shank-"+side,"ink","denim",0,.404,pick(.028,.031,.037,.043))
        b("heel-"+side,"foot-"+side,"shade","canvas-sneaker",(.021,.004,0),(.089,.053,.064))
        b("toe-"+side,"toe-"+side,"shade","canvas-sneaker",(.014,.04,0),(.086,.04,.067))
        h("sleeve-"+side,"arm-"+side,"grass","fleece-sweatshirt",0,.313,pick(.035,.039,.044,.05))
        h("elbow-"+side,"forearm-"+side,"ink","fleece-sweatshirt",0,.247,pick(.026,.029,.034,.04))
        b("hands-"+side,"hand-"+side,"cream","skin",(.067,.009,0),(.081,.042,.044))
        b("earcup-"+side,"head","cherry","headphone-polymer",(-.006,.013,.141*sgn),(.063,.061,.032))
        if scale<=200:
            b("eye-"+side,"head","ink","skin",(-.015,-.117,.057*sgn),(.023,.016,.02))
        if scale<=100:
            b("ear-pad-"+side,"head","shade","headphone-polymer",(-.007,.014,.168*sgn),(.034,.033,.011))
            b("typing-thumb-"+side,"hand-"+side,"cream","skin",(.075,.039,0),(.041,.025,.023))
        rod("headband-"+side,"head","cherry","headphone-polymer",(.021,.014,.147*sgn),(.125,.013,.064*sgn),.018)
    rod("headband-top","head","cherry","headphone-polymer",(.125,.013,-.064),(.125,.013,.064),.018)
    k.own("phone","phone","shade","phone-glass-metal",[(-.037,0,.051,.016),(-.025,0,.057,.017),(.142,0,.057,.017),(.155,0,.05,.016)],exponent=4)
    k.own("screen","phone","sky","phone-glass-metal",[(-.018,0,.044,.006),(.129,0,.044,.006)],w=.019,exponent=4)
    if scale<=100:
        rod("message","phone","cream","phone-glass-metal",(.084,-.027,.028),(.084,.023,.028),.007)
    if scale==50:
        b("hair-tie","ponytail","cherry","hair",(.018,-.012,0),(.021,.056,.055))
        b("phone-camera","phone","ink","phone-glass-metal",(.141,0,.026),(.008,.009,.005))
    details=pick(text("Hair tie, camera and message on the screen.","Haarband, Kamera und Bildschirmnachricht."),text("Separate ear pads and typing thumbs.","Getrennte Ohrpolster und tippende Daumen."),text("Red headphones, ponytail and blue screen.","Rote Kopfhörer, Pferdeschwanz und blauer Bildschirm."),text("Headband arc and rectangular handset.","Kopfhörerbügel und rechteckiges Telefon."))
    k.carried()
    k.finish()
    story = text("A ponytailed listener bends over a blue phone between cherry-red headphones.","Eine Figur mit Pferdeschwanz und kirschroten Kopfhörern beugt sich über ein blaues Telefon.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
