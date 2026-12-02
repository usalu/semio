"""🎠 Shoulder parade with a bonneted child, a long green coat and split leather boots."""
import sys

from e_kit import Carry, text


def build(scale):
    slot = (50, 100, 200, 500).index(scale)
    def pick(*values):
        return values[slot]

    kit = Carry("👤️humans/parent-with-child-on-shoulders", scale, lift=0.9593, pen=0.04 if scale == 500 else None)
    ball = kit.own_bead
    hose = kit.noodle
    for side, sign in (("l", 1), ("r", -1)):
        for bone, end, radius, material in (
            ("thigh", .424, pick(.035,.036,.042,.049), "denim"),
            ("shank", .44, pick(.03,.032,.038,.045), "denim"),
            ("upper-arm", .335, pick(.032,.034,.038,.045), "wool"),
            ("forearm", .261, pick(.028,.03,.035,.041), "wool"),
            ("toddler-thigh", .19, pick(.027,.03,.034,.04), "padded-suit"),
            ("toddler-shank", .18, pick(.025,.027,.031,.037), "padded-suit"),
            ("toddler-arm", .144, pick(.021,.022,.026,.032), "padded-suit"),
            ("toddler-forearm", .116, pick(.02,.022,.025,.03), "padded-suit"),
        ):
            name = bone + "-" + side
            hose(name, name, "ink", material, 0, end, radius)
        ball("boot-"+side, "foot-"+side, "shade", "leather", (.025,-.025,0), (.126,.068,.077))
        ball("boot-toe-"+side, "toe-"+side, "shade", "leather", (.026,.055,0), (.106,.055,.083))
        ball("mitten-"+side, "hand-"+side, "sunflower", "leather-glove", (.059,0,0), (.083,.063,.056))
        ball("baby-boot-"+side, "toddler-foot-"+side, "cherry", "rubber", (.04,-.014,0), (.084,.055,.061))
        ball("baby-mitt-"+side, "toddler-hand-"+side, "cream", "knit-hat", (.032,0,0), (.055,.046,.048))
        if scale <= 100:
            ball("boot-cuff-"+side,"foot-"+side,"shade","leather",(0,.036,0),(.075,.066,.073))
            ball("toddler-cuff-"+side,"toddler-foot-"+side,"sunflower","rubber",(0,.027,0),(.052,.043,.06))
            ball("thumb-"+side,"thumb-"+side,"sunflower","leather-glove",(.032,0,0),(.048,.028,.03))
            ball("fingers-"+side,"fingers-"+side,"sunflower","leather-glove",(.027,0,0),(.048,.045,.048))
        if scale == 50:
            ball("tips-"+side,"fingertips-"+side,"sunflower","leather-glove",(.018,0,0),(.032,.036,.045))
            ball("thumb-tip-"+side,"thumbtip-"+side,"sunflower","leather-glove",(.014,0,0),(.024,.024,.026))
        if scale <= 200:
            ball("eye-"+side,"head","ink","skin",(.075,-.15,sign*.066),(.035,.019,.022))
            ball("child-eye-"+side,"toddler-head","ink","skin",(.084,-.116,sign*.048),(.024,.017,.017))
    if scale <= 100:
        rows = [(.70,-.012,.12,.17),(.725,-.014,.157,.194),(.795,-.016,.163,.203),(.90,-.021,.151,.194),(1.04,-.032,.142,.176),(1.185,-.04,.15,.165),(1.315,-.041,.153,.177),(1.435,-.047,.138,.17),(1.49,-.048,.095,.105)]
        if scale == 100:
            rows = [(.70,-.012,.12,.17),(.75,-.015,.161,.2),(.93,-.023,.151,.19),(1.16,-.04,.145,.165),(1.38,-.045,.149,.174),(1.49,-.048,.095,.105)]
        kit.egg("coat","lumbar","grass","wool","y",rows)
    else:
        kit.bead("coat","lumbar","grass","wool",(-.027,1.10,0),(pick(0,0,.165,.177),.40,.201))
    ball("muffler","neck","sunflower","knit-hat",(-.015,-.005,0),(.065,.136,.16))
    ball("cheeks","head","cream","skin",(.053,-.007,0),(.185,.156,.18))
    ball("nose","head","cherry","skin",(.038,-.163,0),(pick(.042,.046,.059,.063),.053,.055))
    ball("hair","head","shade","hair",(.176,.011,0),(.077,.151,.174))
    ball("snow-suit","toddler-torso","sky","padded-suit",(.124,.016,0),(.205,.106,.12))
    ball("child-cheeks","toddler-head","cream","skin",(.073,-.003,0),(.134,.122,.138))
    ball("child-nose","toddler-head","cherry","skin",(.058,-.125,0),(.032,.04,.038))
    ball("bonnet","toddler-head","cherry","knit-hat",(.18,.005,0),(.069,.129,.143))
    ball("pompom","toddler-head","sunflower","knit-hat",(.249,.028,0),(pick(.043,.047,.052,.059),.052,.053))
    if scale <= 100:
        ball("bonnet-brim","toddler-head","cherry","knit-hat",(.156,0,0),(.03,.139,.149))
        ball("collar","toddler-torso","sunflower","knit-hat",(.268,0,0),(.035,.08,.102))
    if scale == 50:
        for i,y in enumerate((.91,1.075,1.245)):
            kit.bead("coat-toggle-"+str(i),"lumbar","sunflower","wool",(.119,y,0),(.021,.019,.053))
        for i,h in enumerate((.087,.188)):
            ball("romper-button-"+str(i),"toddler-torso","cherry","padded-suit",(h,-.084,0),(.018,.016,.018))
        kit.own_rope("smile","head","ink","skin",(.001,-.15,-.041),(-.004,-.147,.041),.013)
    kit.carried()
    kit.finish()
    detail = pick(text("Coat toggles, romper buttons, split boots and gloved fingers.","Mantelknebel, Stramplerknöpfe, geteilte Stiefel und behandschuhte Finger."),text("The mitten keeps a thumb and the bonnet keeps its brim.","Der Fäustling behält seinen Daumen, die Haube ihren Rand."),text("Eye dots and a pompom mark the two faces.","Augenpunkte und ein Bommel kennzeichnen die beiden Gesichter."),text("The bonnet and red boots frame the blue child.","Haube und rote Stiefel rahmen das blaue Kind ein."))
    decisions = dict(essence=text("A small parade spectator rides a green-coated parent's shoulders.","Ein kleiner Zuschauer reitet auf den Schultern eines Elternteils im grünen Mantel."), proportions=text("Broad cheeks, narrow elastic limbs and a pompom above both heads.","Breite Wangen, schmale Gummiglieder und ein Bommel über beiden Köpfen."), simplified=detail, omitted=text("Fabric grain and stitching.","Gewebestruktur und Nähte."))
    kit.write(decisions, decisions, text("Parent and child share a full-body shoulder-carry rig.","Elternteil und Kind teilen ein Ganzkörper-Rig für das Tragen auf den Schultern."), created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
