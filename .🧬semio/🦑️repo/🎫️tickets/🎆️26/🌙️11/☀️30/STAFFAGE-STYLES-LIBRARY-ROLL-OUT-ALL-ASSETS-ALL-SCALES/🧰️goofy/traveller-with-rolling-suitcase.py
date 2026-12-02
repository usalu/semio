"""🎨 A green-coated traveller pulls a blue hard-shell case by its red grip."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/traveller-with-rolling-suitcase", scale, pen={500:.04}.get(scale))
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    b("pleats","pelvis","shade","wool-trouser",(-.018,.006,0),(.139,.134,.159))
    loft("travelling-coat","lumbar","grass","wool-coat",[(-.304,.014,.134,.166),(-.239,.021,.159,.18),(.099,.009,.139,.161),(.329,.004,.145,.176),(.405,0,.094,.129)])
    b("scarf","torso","cherry","wool-scarf",(.248,.006,0),(.063,.113,.132))
    b("face","head","cream","skin",(-.046,-.009,0),(.167,.144,.158))
    b("sidepart","head","shade","hair",(.073,.021,0),(.091,.146,.159))
    b("nose","head","sunflower","skin",(-.049,-.148,0),(.046,.05,.052))
    for s,sgn in (("l",1),("r",-1)):
        h("stride-"+s,"thigh-"+s,"ink","wool-trouser",0,.444,pick(.039,.042,.049,.055))
        h("shin-"+s,"shank-"+s,"ink","wool-trouser",0,.434,pick(.03,.033,.039,.045))
        b("heel-"+s,"foot-"+s,"shade","leather-shoe",(.025,.003,0),(.097,.058,.068))
        b("toe-"+s,"toe-"+s,"shade","leather-shoe",(.013,.041,0),(.088,.041,.07))
        h("coat-arm-"+s,"arm-"+s,"grass","wool-coat",0,.337,pick(.038,.041,.046,.054))
        h("sleeve-"+s,"forearm-"+s,"ink","wool-coat",0,.265,pick(.028,.031,.036,.042))
        b("palm-"+s,"hand-"+s,"cream","skin",(.052,.006,0),(.075,.049,.044))
        k.own_wheel("roller-"+s,"case-wheels","shade","nylon-wheel",(0,0,.152*sgn),.039,pick(.018,.021,.025,.029))
        rod("telescopic-rail-"+s,"suitcase","shade","aluminium-tube",(.489,.021,.072*sgn),(.979,.021,.072*sgn),pick(.013,.016,.02,.025))
        if scale<=200:
            b("eye-"+s,"head","ink","skin",(-.015,-.136,.056*sgn),(.026,.017,.022))
    loft("case-shell","suitcase","sky","polycarbonate",[(.056,.059,.055,.134),(.093,.066,.094,.173),(.473,.065,.094,.177),(.554,.061,.071,.156),(.583,.061,.051,.132)],exponent=3.7)
    rod("pull-handle","suitcase","cherry","polycarbonate",(.977,.022,-.079),(.977,.022,.079),.031)
    rod("bag-sling","bag","shade","leather-bag",(.009,.001,0),(.442,-.05,-.049),.022)
    b("satchel","bag","sunflower","leather-bag",(.507,-.061,-.078),(.126,.144,.057))
    if scale<=100:
        for i,z in enumerate((-.081,0,.081)):
            rod("case-rib-"+str(i),"suitcase","sky","polycarbonate",(.152,.155,z),(.46,.155,z),.015)
        b("strap-tag","suitcase","cream","polycarbonate",(.478,.149,-.081),(.047,.012,.029))
    if scale==50:
        b("buckle","bag","shade","leather-bag",(.506,-.059,-.135),(.021,.023,.009))
    details=pick(text("Case ribs, luggage tag and satchel buckle.","Kofferrippen, Gepäckanhänger und Schnalle."),text("Separate ribs and luggage tag.","Einzelne Rippen und Gepäckanhänger."),text("Telescopic rails and two rollers.","Teleskoprohre und zwei Rollen."),text("Blue case, red grip and yellow satchel.","Blauer Koffer, roter Griff und gelbe Tasche."))
    k.carried()
    k.finish()
    story = text("A green-coated traveller pulls a blue hard-shell case by its red grip.","Ein Reisender im grünen Mantel zieht einen blauen Hartschalenkoffer am roten Griff.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface texture and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
