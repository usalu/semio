"""🎨 A typist leans from a green swivel chair toward a blue laptop."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/seated-office-worker", scale, pen=.04 if scale == 500 else None)
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod = k.own_bead, k.noodle, k.own_rope
    b("seated-slacks","pelvis","shade","wool-blend",(-.016,.005,0),(.143,.15,.16))
    b("tucked-shirt","lumbar","sky","cotton-shirt",(.144,.001,0),(.212,.142,.156))
    b("yoke","torso","sky","cotton-shirt",(.143,.006,0),(.189,.145,.174))
    b("face","head","cream","skin",(-.047,-.009,0),(.152,.136,.152))
    b("side-part","head","shade","hair",(.051,.013,0),(.082,.137,.157))
    b("nose","head","cherry","skin",(-.052,-.143,0),(.042,.049,.048))
    for side,sgn in (("l",1),("r",-1)):
        h("trouser-"+side,"thigh-"+side,"ink","wool-blend",0,.435,pick(.04,.044,.049,.057))
        h("shin-"+side,"shank-"+side,"ink","wool-blend",0,.438,pick(.031,.035,.04,.047))
        b("heel-"+side,"foot-"+side,"shade","leather-shoe",(.025,.003,0),(.093,.056,.065))
        b("toe-"+side,"toe-"+side,"shade","leather-shoe",(.017,.039,0),(.083,.039,.068))
        h("shirt-arm-"+side,"arm-"+side,"sky","cotton-shirt",0,.33,pick(.038,.041,.046,.054))
        h("typing-arm-"+side,"forearm-"+side,"ink","cotton-shirt",0,.26,pick(.026,.029,.035,.041))
        b("typing-hand-"+side,"hand-"+side,"cream","skin",(.075,.008,0),(.09,.046,.05))
        if scale<=200:
            b("eye-"+side,"head","ink","skin",(-.013,-.124,.059*sgn),(.026,.018,.024))
        if scale<=100:
            b("cuff-"+side,"forearm-"+side,"cream","cotton-shirt",(.232,0,0),(.028,.039,.042))
    k.own("worktop","desk-top","sunflower","desk-board",[(0,.013,.012,.566),(.029,.013,.017,.599),(.771,.013,.017,.599),(.803,.013,.012,.57)],exponent=4)
    for i,(v,z) in enumerate(((.344,.544),(.344,-.544),(-.344,.544),(-.344,-.544))):
        rod("table-leg-"+str(i),"desk-leg","shade","steel-painted",(.026,v,z),(.695,v,z),.026)
    for spoke in ("front","side-a","side-b","back-a","back-b"):
        rod("spoke-"+spoke,"chair-arm-"+spoke,"ink","pa-plastic",(0,0,0),(.281,-.045,0),pick(.016,.019,.023,.027))
        b("castor-"+spoke,"chair-castor-"+spoke,"shade","rubber",(0,0,0),(.038,.025,.031))
    h("column","chair-column","ink","steel-painted",0,.309,.039)
    b("seat-cushion","chair-seat","grass","fabric-upholstery",(0,.029,0),(.234,.053,.224))
    b("chair-back","chair-backrest","grass","fabric-upholstery",(.291,0,0),(.286,.048,.207))
    k.own("keyboard","laptop","shade","laptop-aluminium",[(0,0,.011,.158),(.219,0,.011,.168),(.239,0,.009,.155)],exponent=4)
    k.own("blue-screen","screen","sky","laptop-aluminium",[(.002,0,.011,.157),(.018,0,.012,.174),(.219,0,.012,.174),(.232,0,.01,.155)],exponent=4)
    if scale<=100:
        b("touchpad","laptop","sky","laptop-aluminium",(.171,-.012,0),(.032,.006,.047))
        rod("toolbar","screen","cream","laptop-aluminium",(.192,.015,-.128),(.192,.015,.079),.008)
    if scale==50:
        for i,u in enumerate((.047,.07,.094)):
            rod("key-row-"+str(i),"laptop","cream","laptop-aluminium",(u,-.014,-.115),(u,-.014,.115),.005)
    details=pick(text("Three keyboard rows, touchpad and toolbar.","Drei Tastenreihen, Touchpad und Werkzeugleiste."),text("Touchpad and screen toolbar.","Touchpad und Bildschirmleiste."),text("Caster spokes and blue screen.","Rollenspeichen und blauer Bildschirm."),text("Green swivel chair and broad yellow desk.","Grüner Drehstuhl und breiter gelber Tisch."))
    k.carried()
    k.finish()
    story = text("A typist leans from a green swivel chair toward a blue laptop.","Von einem grünen Drehstuhl beugt sich die Figur zu einem blauen Laptop.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
