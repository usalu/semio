"""🎨 A red-hooded sightseer lifts a blue-screen phone at arm’s length."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/person-taking-selfie", scale, pen=.04 if scale == 500 else None)
    index = (50, 100, 200, 500).index(scale)
    def pick(*values):
        return values[index]
    bead, ring, local, hose = k.bead, k.egg, k.own_bead, k.noodle
    for side,sign in (("l",1),("r",-1)):
        z=.085*sign
        hose("jean-"+side,"thigh-"+side,"ink","denim",0,.413,pick(.032,.034,.039,.047))
        hose("calf-"+side,"shank-"+side,"ink","denim",0,.403,pick(.027,.03,.036,.042))
        hose("upper-sleeve-"+side,"arm-"+side,"ink","fleece-sweatshirt",0,.313,pick(.028,.03,.036,.044))
        hose("lower-sleeve-"+side,"forearm-"+side,"ink","fleece-sweatshirt",0,.247,pick(.026,.028,.034,.04))
        local("hand-"+side,"hand-"+side,"cream","skin",(.06,0,0),(.077,.054,.047))
        bead("heel-"+side,"foot-"+side,"grass","canvas-sneaker",(.021,.071,z),(.11,.071,.075))
        bead("toe-"+side,"toe-"+side,"grass","canvas-sneaker",(.158,.048,z),(.096,.048,.077))
        if scale<=100:
            k.own_rope("thumb-"+side,"hand-"+side,"cream","skin",(.028,.037,0),(.075,.083,0),.026)
            local("cuff-"+side,"forearm-"+side,"sky","fleece-sweatshirt",(.223,0,0),(.031,.043,.045))
        if scale==50:
            for digit,zp in (("index",.035),("middle",0),("little",-.035)):
                k.own_rope(digit+"-"+side,"hand-"+side,"cream","skin",(.096,-.004,zp),(.151,.007,zp),.02)
        if scale<=200:
            bead("eye-"+side,"head","ink","skin",(.152,1.525,.071*sign),(.017,.036,.024))
    bead("jeans","pelvis","sky","denim",(-.01,.851,0),(.139,.17,.159))
    bead("hoodie","torso","cherry","fleece-sweatshirt",(-.037,1.164,0),(.151,.249,.171))
    bead("face","head","cream","skin",(.004,1.494,0),(.165,.193,.18))
    bead("hair-cap","head","shade","hair",(-.024,1.627,0),(.157,.084,.173))
    local("pony","ponytail","shade","hair",(.087,.004,0),(.126,.059,.067))
    bead("nose","head","cherry","skin",(.169,1.483,0),(.043,.043,.049))
    local("daypack","daypack","sunflower","pack-nylon",(.16,.097,0),(.197,.082,.141))
    slab=pick([(-.018,0,.033,.014),(-.012,0,.046,.017),(.016,0,.054,.018),(.097,0,.054,.018),(.145,0,.051,.017),(.163,0,.032,.014)],[(-.016,0,.035,.017),(.002,0,.053,.02),(.135,0,.053,.02),(.163,0,.038,.016)],[(-.013,0,.039,.022),(.006,0,.059,.024),(.138,0,.059,.024),(.166,0,.037,.021)],[(-.019,0,.044,.025),(.013,0,.064,.03),(.147,0,.062,.03),(.176,0,.042,.024)])
    k.own("phone","phone","shade","phone-glass-metal",slab,exponent=2.9)
    local("screen","phone","sky","phone-glass-metal",(.077,0,.019),(.08,.046,.014))
    if scale<=200:
        local("pack-pocket","daypack","grass","pack-nylon",(.088,.161,0),(.091,.039,.099))
    if scale<=100:
        bead("hood","torso","cherry","fleece-sweatshirt",(-.11,1.34,0),(.068,.095,.135))
        local("lens","phone","ink","phone-glass-metal",(.137,.023,-.017),(.018,.017,.012))
        for side,sign in (("l",1),("r",-1)):
            k.own_rope("strap-"+side,"daypack","sunflower","pack-nylon",(.012,.017,.108*sign),(.329,-.016,.087*sign),.022)
    if scale==50:
        local("hair-tie","ponytail","sky","hair",(.023,0,0),(.023,.055,.059))
        bead("smile","head","ink","skin",(.153,1.429,0),(.014,.019,.04))
    k.carried()
    k.finish()
    story = text("A red-hooded sightseer lifts a blue-screen phone at arm’s length.","Eine Ausflüglerin im roten Kapuzenpulli hält ein Telefon mit blauem Bildschirm auf Armlänge.")
    decisions = dict(essence=story, proportions=text("A small ponytail and yellow daypack balance the extended arm.","Ein kleiner Zopf und der gelbe Rucksack bilden das Gegengewicht zum ausgestreckten Arm."), simplified=pick(text("Phone lens, wrist cuffs, pack straps and a blue hair tie.","Telefonlinse, Ärmelbündchen, Rucksackträger und blaues Haargummi."),text("Separate screen, lens and thumbs.","Getrennter Bildschirm, Linse und Daumen."),text("The yellow pack keeps its green pocket.","Der gelbe Rucksack behält seine grüne Tasche."),text("One chunky phone with a blue face.","Ein kräftiges Telefon mit blauer Vorderseite.")), omitted=text("Fabric grain and stitching.", "Gewebestruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
