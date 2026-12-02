"""🎨 A hard-hatted worker carries a gold parcel bound with broad red tape."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/worker-carrying-box", scale, pen={500:.04}.get(scale))
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    b("work-trousers","pelvis","sky","cotton-clothing",(-.031,0,0),(.151,.139,.161))
    loft("safety-vest","torso","grass","hi-vis-polyester",[(-.065,.01,.133,.159),(.015,.008,.153,.178),(.273,.004,.145,.164),(.387,.008,.151,.177),(.441,0,.093,.121)])
    b("face","head","cream","skin",(-.051,-.011,0),(.164,.139,.15))
    b("hardhat","head","sunflower","hdpe-shell",(.072,.009,0),(.092,.149,.158))
    b("hardhat-lip","head","sunflower","hdpe-shell",(.028,-.014,0),(.029,.167,.171))
    b("nose","head","cherry","skin",(-.059,-.144,0),(.047,.049,.051))
    for s,sgn in (("l",1),("r",-1)):
        h("cargo-thigh-"+s,"thigh-"+s,"ink","cotton-clothing",0,.42,pick(.04,.044,.049,.057))
        h("shin-"+s,"shank-"+s,"ink","cotton-clothing",0,.425,pick(.03,.033,.039,.046))
        b("boot-"+s,"foot-"+s,"shade","leather-shoe",(.025,-.008,0),(.096,.059,.069))
        b("toe-"+s,"toe-"+s,"shade","leather-shoe",(.017,.044,0),(.09,.044,.073))
        h("sleeve-"+s,"upper-arm-"+s,"sky","tee-cotton",0,.313,pick(.037,.041,.046,.053))
        h("forearm-"+s,"forearm-"+s,"ink","skin",0,.273,pick(.027,.03,.035,.042))
        b("glove-"+s,"hand-"+s,"cherry","glove",(.067,.007,0),(.084,.047,.052))
        if scale<=200:
            b("eye-"+s,"head","ink","skin",(-.028,-.131,.057*sgn),(.026,.017,.022))
        if scale<=100:
            rod("vest-stripe-"+s,"torso","cream","retroreflective",(.366,-.094,.088*sgn),(.12,-.132,.073*sgn),.015)
    loft("parcel","box-r","sunflower","cardboard",[(-.156,-.077,.129,.171),(-.138,-.077,.153,.203),(.134,-.076,.152,.203),(.156,-.078,.131,.173)],w=.217,exponent=4.5)
    loft("red-tape","box-r","cherry","cardboard",[(-.035,-.078,.156,.208),(.03,-.078,.156,.208)],w=.217,exponent=4.7)
    if scale<=200:
        b("delivery-label","box-r","cream","cardboard",(.158,-.054,.29),(.01,.048,.061))
    if scale<=100:
        rod("address-line","box-r","shade","cardboard",(.168,-.046,.249),(.168,-.046,.312),.006)
    if scale==50:
        b("stamp","box-r","sky","cardboard",(.168,-.03,.319),(.005,.011,.012))
    details=pick(text("Address line, stamp and reflective strips.","Adresszeile, Marke und Reflexstreifen."),text("Label and vest stripes.","Etikett und Westenstreifen."),text("Bright tape band and white label.","Helles Klebeband und weißes Etikett."),text("Round-edged box with red tape.","Karton mit gerundeten Kanten und rotem Band."))
    k.carried()
    k.finish()
    story = text("A hard-hatted worker carries a gold parcel bound with broad red tape.","Eine Figur mit Schutzhelm trägt einen goldgelben Karton mit breitem rotem Klebeband.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface texture and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
