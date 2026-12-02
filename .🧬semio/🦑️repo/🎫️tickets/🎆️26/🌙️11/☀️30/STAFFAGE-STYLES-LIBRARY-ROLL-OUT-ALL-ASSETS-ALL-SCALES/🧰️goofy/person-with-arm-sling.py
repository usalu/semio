"""🎨 A blue sling and cream cast lie across a long cocoa coat."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/person-with-arm-sling", scale, pen=.04 if scale == 500 else None)
    index = (50, 100, 200, 500).index(scale)
    def pick(*values):
        return values[index]
    bead, ring, local, hose = k.bead, k.egg, k.own_bead, k.noodle
    for side,sign in (("l",1),("r",-1)):
        z=.089*sign
        hose("trouser-"+side,"thigh-"+side,"ink","wool-trouser",0,.435,pick(.035,.037,.043,.05))
        hose("calf-"+side,"shank-"+side,"ink","wool-trouser",0,.425,pick(.03,.032,.038,.045))
        hose("sleeve-"+side,"arm-"+side,"shade","wool-coat",0,.329,pick(.052,.055,.061,.068))
        bead("shoe-"+side,"foot-"+side,"shade","leather-shoe",(.008,.075,z),(.11,.075,.078))
        bead("toe-"+side,"toe-"+side,"shade","leather-shoe",(.169,.056,z),(.099,.056,.084))
        local("hand-"+side,"hand-"+side,"cream","skin",(.059,0,0),(.077,.058,.048))
        if scale<=100:
            local("thumb-"+side,"thumb-proximal-"+side,"cream","skin",(.026,0,0),(.041,.026,.027))
        if scale==50:
            for digit,span in (("index",.041),("middle",.046),("little",.035)):
                b=digit+"-proximal-"+side
                hose("finger-"+digit+"-"+side,b,"cream","skin",0,span,.021)
        if scale<=200:
            bead("eye-"+side,"head","ink","skin",(.151,1.609,sign*.066),(.018,.035,.023))
    hose("free-forearm","forearm-l","shade","wool-coat",0,.258,pick(.046,.048,.053,.061))
    local("cast","forearm-r","cream","fibreglass-cast",(.143,0,0),(.14,.059,.058))
    local("sling-pouch","forearm-r","sky","sling-fabric",(.128,-.032,0),(.169,.073,.075))
    k.rope("sling-strap","torso","sky","sling-fabric",(.034,1.49,.084),(.203,1.17,-.066),pick(.018,.022,.028,.034))
    k.rope("rear-strap","torso","sky","sling-fabric",(.025,1.487,.073),(-.082,1.382,-.12),pick(.016,.019,.023,.03))
    rows=pick([(.602,-.018,.123,.149),(.626,-.021,.151,.184),(.702,-.022,.172,.202),(.837,-.03,.168,.201),(1.008,-.034,.151,.18),(1.173,-.033,.136,.164),(1.305,-.032,.145,.176),(1.429,-.022,.128,.15),(1.47,-.018,.087,.109)],[(.604,-.019,.129,.15),(.657,-.022,.165,.197),(.82,-.027,.172,.205),(1.106,-.034,.141,.174),(1.334,-.03,.145,.175),(1.468,-.019,.093,.115)],[(.602,-.021,.131,.161),(.712,-.024,.175,.204),(1.066,-.034,.148,.178),(1.345,-.03,.149,.174),(1.465,-.02,.101,.121)],[(.603,-.022,.136,.164),(.747,-.027,.177,.207),(1.32,-.033,.15,.178),(1.468,-.023,.107,.127)])
    ring("overcoat","lumbar","shade","wool-coat","y",rows)
    bead("scarf","neck","cherry","wool-scarf",(-.004,1.465,0),(.148,.065,.17))
    bead("face","head","cream","skin",(.004,1.58,0),(.165,.194,.188))
    bead("hair","head","shade","hair",(-.014,1.724,0),(.158,.085,.184))
    bead("nose","head","cherry","skin",(.169,1.559,0),(.048,.045,.052))
    if scale<=100:
        bead("fringe","head","shade","hair",(.084,1.688,-.069),(.088,.063,.078))
        local("cast-rim","forearm-r","cream","fibreglass-cast",(.245,0,0),(.031,.064,.061))
        for i,y in enumerate((.807,.973,1.118)):
            bead("button-"+str(i),"lumbar","sunflower","wool-coat",(.132,y,.031),(.021,.024,.024))
    if scale==50:
        k.rope("pocket-welt","lumbar","ink","wool-coat",(.111,.946,.116),(.124,1.022,.094),.015)
        local("strap-buckle","forearm-r","sunflower","sling-fabric",(.205,-.078,.026),(.03,.019,.025))
    k.carried()
    k.finish()
    story = text("A blue sling and cream cast lie across a long cocoa coat.","Eine blaue Armschlinge mit hellem Gips liegt quer über einem langen kakaobraunen Mantel.")
    decisions = dict(essence=story, proportions=text("The wide sling cradles the raised right forearm under a cherry scarf.","Die breite Schlinge trägt den rechten Unterarm unter einem kirschroten Schal."), simplified=pick(text("Open cast rim, strap buckle, buttons and free fingers.","Offener Gipsrand, Riemenschnalle, Knöpfe und freie Finger."),text("Cream cast rim above the blue sling.","Heller Gipsrand über der blauen Schlinge."),text("Two blue straps and a rounded sling pouch.","Zwei blaue Riemen und eine gerundete Schlingentasche."),text("The blue sling crosses the brown coat.","Die blaue Schlinge kreuzt den braunen Mantel.")), omitted=text("Fabric grain and stitching.", "Gewebestruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
