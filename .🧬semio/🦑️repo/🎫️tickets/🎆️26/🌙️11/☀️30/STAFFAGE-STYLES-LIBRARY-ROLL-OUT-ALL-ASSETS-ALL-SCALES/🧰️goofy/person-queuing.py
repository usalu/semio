"""🎨 A waiting commuter with pockets full of hands and a cherry daypack."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/person-queuing", scale, pen=.04 if scale == 500 else None)
    index = (50, 100, 200, 500).index(scale)
    def pick(*values):
        return values[index]
    bead, ring, local, hose = k.bead, k.egg, k.own_bead, k.noodle
    for side,sign in (("l",1),("r",-1)):
        z=.09*sign
        hose("jean-thigh-"+side,"thigh-"+side,"ink","denim",0,.43,pick(.034,.036,.042,.049))
        hose("jean-shin-"+side,"shank-"+side,"ink","denim",0,.426,pick(.028,.03,.036,.043))
        hose("upper-arm-"+side,"arm-"+side,"shade","fleece-sweatshirt",0,.33,pick(.042,.044,.05,.058))
        hose("lower-arm-"+side,"forearm-"+side,"shade","fleece-sweatshirt",0,.257,pick(.038,.041,.046,.054))
        local("pocketed-hand-"+side,"hand-"+side,"cream","skin",(.042,0,0),(.066,.05,.043))
        local("thumb-"+side,"thumb-metacarpal-"+side,"cream","skin",(.024,0,0),(.043,.026,.027))
        bead("shoe-heel-"+side,"foot-"+side,"cream","canvas-sneaker",(.006,.067,z),(.105,.067,.071))
        bead("shoe-toe-"+side,"toe-"+side,"cream","canvas-sneaker",(.16,.049,z),(.088,.049,.079))
        if scale<=100:
            bead("sock-"+side,"shank-"+side,"sky","cotton-sock",(.002,.144,z),(.045,.057,.044))
        if scale<=200:
            bead("eye-"+side,"head","ink","skin",(.15,1.614,.069*sign),(.019,.032,.024))
    bead("jeans","pelvis","sky","denim",(-.018,.861,0),(.143,.199,.166))
    body=pick([(.982,-.013,.115,.129),(1.009,-.018,.142,.159),(1.084,-.023,.151,.174),(1.192,-.032,.149,.174),(1.3,-.041,.133,.16),(1.412,-.035,.119,.146),(1.481,-.022,.092,.114)],[(.983,-.014,.117,.137),(1.024,-.022,.147,.165),(1.152,-.029,.151,.176),(1.325,-.038,.133,.157),(1.48,-.021,.096,.119)],[(.982,-.015,.122,.138),(1.044,-.021,.153,.17),(1.209,-.029,.148,.173),(1.476,-.022,.101,.123)],[(.983,-.016,.126,.143),(1.1,-.027,.158,.18),(1.473,-.025,.11,.13)])
    ring("hoodie","lumbar","shade","fleece-sweatshirt","y",body)
    bead("face","head","cream","skin",(.005,1.581,0),(.167,.199,.183))
    bead("hair-cap","head","shade","hair",(-.02,1.724,0),(.16,.091,.18))
    bead("cowlick","head","shade","hair",(.089,1.75,-.035),(.064,.062,.086))
    bead("nose","head","cherry","skin",(.171,1.558,0),(.045,.044,.05))
    local("pack","backpack","cherry","polyester-pack",(.187,.124,0),(.237,.104,.161))
    if scale<=200:
        local("front-pouch","backpack","sunflower","polyester-pack",(.131,.208,0),(.107,.044,.12))
    if scale<=100:
        for side,sign in (("l",1),("r",-1)):
            k.own_rope("strap-"+side,"backpack","cherry","polyester-pack",(.017,.041,.101*sign),(.385,-.019,.138*sign),.024)
        bead("hood","torso","shade","fleece-sweatshirt",(-.114,1.423,0),(.076,.097,.14))
    if scale==50:
        for i,z in enumerate((-.051,.051)):
            k.rope("cord-"+str(i),"torso","cream","fleece-sweatshirt",(.074,1.425,z),(.097,1.337,z),.012)
        k.own_rope("loop","backpack","shade","polyester-pack",(.407,.069,-.041),(.407,.069,.041),.017)
        local("zip-tab","backpack","cream","polyester-pack",(.22,.235,-.057),(.03,.015,.017))
    k.carried()
    k.finish()
    story = text("A waiting commuter with pockets full of hands and a cherry daypack.","Ein Wartender mit Händen in den Taschen und kirschrotem Tagesrucksack.")
    decisions = dict(essence=story, proportions=text("A low cowlick and loose pullover contrast with the little yellow pack pouch.","Ein tiefer Haarwirbel und lockerer Pulli stehen der kleinen gelben Vordertasche gegenüber."), simplified=pick(text("Straps, carry loop, zipper tab and drawcords.","Träger, Griffschlaufe, Reißverschlusszipper und Kordeln."),text("The pack keeps its straps and yellow pocket.","Der Rucksack behält Träger und gelbe Tasche."),text("One yellow pouch and two small eyes.","Eine gelbe Tasche und zwei kleine Augen."),text("The daypack becomes one red bean.","Der Tagesrucksack wird zur roten Bohne.")), omitted=text("Fabric grain and stitching.", "Gewebestruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
