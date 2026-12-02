"""🎨 A green-clad signer with articulated cream-coloured fingers."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/person-signing", scale, pen=.04 if scale == 500 else None)
    index = (50, 100, 200, 500).index(scale)
    def pick(*values):
        return values[index]
    bead, ring, local, hose = k.bead, k.egg, k.own_bead, k.noodle
    for side,sign in (("l",1),("r",-1)):
        z=.085*sign
        hose("jean-"+side,"thigh-"+side,"ink","denim",0,.413,pick(.032,.034,.039,.047))
        hose("calf-"+side,"shank-"+side,"ink","denim",0,.402,pick(.028,.03,.036,.042))
        hose("sleeve-"+side,"arm-"+side,"ink","fleece-sweatshirt",0,.313,pick(.03,.032,.038,.045))
        hose("sleeve-end-"+side,"forearm-"+side,"ink","fleece-sweatshirt",0,.246,pick(.027,.029,.035,.041))
        bead("shoe-"+side,"foot-"+side,"sky","canvas-sneaker",(.021,.071,z),(.111,.071,.071))
        bead("toe-"+side,"toe-"+side,"sky","canvas-sneaker",(.151,.05,z),(.088,.05,.077))
        local("palm-"+side,"hand-"+side,"cream","skin",(.047,0,0),(.066,.049,.043))
        for digit,spans in (("thumb",(.04,.031,.026)),("index",(.037,.022,.018)),("middle",(.043,.027,.02)),("ring",(.041,.025,.02)),("little",(.034,.019,.016))):
            joints=("metacarpal","proximal","distal") if digit=="thumb" else ("proximal","middle","distal")
            for joint,span in zip(joints,spans):
                name=digit+"-"+joint+"-"+side
                hose(name,name,"cream","skin",0,span,pick(.013,.014,.017,.019))
        if scale<=100:
            local("cuff-"+side,"forearm-"+side,"cherry","fleece-sweatshirt",(.217,0,0),(.034,.043,.045))
        if scale<=200:
            bead("eye-"+side,"head","ink","skin",(.148,1.51,.069*sign),(.017,.036,.023))
    bead("jeans","pelvis","sky","denim",(-.018,.844,0),(.135,.164,.16))
    rows=pick([(.951,-.012,.094,.121),(.974,-.021,.133,.153),(1.028,-.028,.149,.174),(1.11,-.034,.151,.181),(1.224,-.038,.14,.164),(1.336,-.031,.126,.14),(1.407,-.027,.091,.108)],[(.953,-.014,.102,.127),(.985,-.023,.139,.161),(1.091,-.033,.154,.179),(1.237,-.035,.14,.16),(1.409,-.026,.092,.113)],[(.95,-.018,.11,.134),(1.028,-.028,.149,.175),(1.19,-.035,.15,.171),(1.409,-.024,.096,.119)],[(.956,-.018,.113,.14),(1.071,-.033,.157,.18),(1.406,-.025,.101,.121)])
    ring("sweatshirt","lumbar","grass","fleece-sweatshirt","y",rows)
    bead("cheeks","head","cream","skin",(.004,1.485,0),(.161,.191,.181))
    bead("hair","head","shade","hair",(-.021,1.628,0),(.158,.083,.177))
    bead("quiff","head","shade","hair",(.073,1.661,.024),(.084,.071,.102))
    bead("nose","head","cherry","skin",(.166,1.475,0),(.044,.045,.051))
    if scale<=100:
        bead("hood","torso","grass","fleece-sweatshirt",(-.117,1.33,0),(.072,.086,.128))
    if scale==50:
        bead("pocket","lumbar","grass","fleece-sweatshirt",(.112,1.05,0),(.03,.058,.108))
        for i,z in enumerate((-.044,.044)):
            k.rope("cord-"+str(i),"torso","cream","fleece-sweatshirt",(.07,1.36,z),(.087,1.29,z),.012)
    k.carried()
    k.finish()
    story = text("A green-clad signer with articulated cream-coloured fingers.","Eine gebärdende Figur in Grün mit einzeln beweglichen cremefarbenen Fingern.")
    decisions = dict(essence=story, proportions=text("Separate finger segments follow each change of handshape.","Getrennte Fingerglieder folgen jeder Änderung der Handform."), simplified=pick(text("Pocket, hood, cuffs and five articulated fingers per hand.","Tasche, Kapuze, Bündchen und fünf bewegliche Finger pro Hand."),text("Cuffs pick out the wrists behind the fingers.","Bündchen markieren die Handgelenke hinter den Fingern."),text("A simple pullover leaves the fingers distinct.","Ein schlichter Pulli lässt die Finger unterscheidbar."),text("All finger joints remain for the signed phrase.","Alle Fingergelenke bleiben für die Gebärdenfolge erhalten.")), omitted=text("Fabric grain and stitching.", "Gewebestruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
