"""🎨 A waiter balances three coloured glasses above a crisp white apron."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/waiter-with-tray", scale, pen={500:.04}.get(scale))
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    b("slacks","pelvis","shade","trouser-wool",(-.026,.007,0),(.144,.131,.157))
    b("white-shirt","lumbar","cream","cotton-shirt",(.143,0,0),(.22,.136,.154))
    loft("waistcoat","torso","shade","waistcoat-wool",[(-.067,.009,.131,.144),(.035,.007,.137,.157),(.223,.004,.144,.169),(.281,0,.088,.116)])
    b("face","head","cream","skin",(-.038,-.007,0),(.166,.14,.155))
    b("slick-hair","head","shade","hair",(.067,.029,0),(.092,.145,.155))
    b("nose","head","cherry","skin",(-.049,-.145,0),(.044,.049,.05))
    for s,sgn in (("l",1),("r",-1)):
        h("trouser-"+s,"thigh-"+s,"ink","trouser-wool",0,.435,pick(.038,.041,.046,.054))
        h("ankle-"+s,"shank-"+s,"ink","trouser-wool",0,.425,pick(.03,.033,.039,.045))
        b("heel-"+s,"foot-"+s,"shade","leather-shoe",(.023,.002,0),(.09,.054,.066))
        b("toe-"+s,"toe-"+s,"shade","leather-shoe",(.013,.041,0),(.085,.041,.069))
        h("shirt-arm-"+s,"arm-"+s,"cream","cotton-shirt",0,.33,pick(.035,.038,.043,.05))
        h("sleeve-"+s,"forearm-"+s,"ink","cotton-shirt",0,.26,pick(.026,.029,.035,.041))
        b("palm-"+s,"hand-"+s,"cream","skin",(.057,.002,0),(.077,.045,.048))
        b("bow-wing-"+s,"torso","cherry","cotton-shirt",(.253,-.104,.034*sgn),(.032,.024,.044))
        if scale<=200:
            b("eye-"+s,"head","ink","skin",(-.012,-.13,.061*sgn),(.026,.018,.023))
        if scale<=100:
            b("cuff-"+s,"forearm-"+s,"cream","cotton-shirt",(.229,0,0),(.033,.039,.042))
    b("apron","pelvis","cream","apron-cotton",(-.11,-.11,0),(.17,.032,.125))
    loft("tray-rim","tray","shade","tray-polymer",[(-.011,0,.188,.18),(.003,0,.213,.2),(.023,0,.215,.201)])
    loft("tumbler","water-tumbler","sky","glass",[(.009,0,.032,.032),(.018,0,.04,.04),(.111,0,.044,.044)])
    h("stem","wine-glass","shade","glass",.011,.088,pick(.01,.012,.015,.019))
    b("bowl","wine-glass","cherry","glass",(.115,0,0),(.055,.041,.041))
    loft("pilsner","beer-glass","sunflower","glass",[(.007,0,.028,.028),(.039,0,.032,.032),(.093,0,.043,.043),(.157,0,.04,.04)])
    if scale<=200:
        b("foam","beer-glass","cream","glass",(.154,0,0),(.016,.043,.042))
    if scale==50:
        for i,u in enumerate((.039,.111,.181)):
            b("button-"+str(i),"torso","sunflower","waistcoat-wool",(u,-.136,.013),(.011,.009,.011))
    details=pick(text("Waistcoat buttons, foam and shirt cuffs.","Westenknöpfe, Schaumkrone und Manschetten."),text("Separate cuffs, stem and foam.","Einzelne Manschetten, Stiel und Schaum."),text("Three differently coloured glasses.","Drei verschiedenfarbige Gläser."),text("Dark tray, red bow and white apron.","Dunkles Tablett, rote Fliege und weiße Schürze."))
    k.carried()
    k.finish()
    story = text("A waiter balances three coloured glasses above a crisp white apron.","Ein Kellner balanciert über einer weißen Schürze drei farbige Gläser.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface texture and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
