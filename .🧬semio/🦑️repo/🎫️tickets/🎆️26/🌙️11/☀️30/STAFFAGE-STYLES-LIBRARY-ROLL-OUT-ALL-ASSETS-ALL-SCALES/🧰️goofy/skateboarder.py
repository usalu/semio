"""🎨 A red-capped skater balances over a kicked-up cherry deck."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/skateboarder", scale, pen=.04 if scale == 500 else None)
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod = k.own_bead, k.noodle, k.own_rope
    k.own("kicktail","board","cherry","maple",[(-.406,.042,.011,.059),(-.375,.034,.014,.091),(-.282,.004,.014,.109),(-.16,0,.014,.111),(.174,0,.014,.111),(.29,.006,.014,.107),(.381,.033,.014,.089),(.407,.044,.011,.059)],exponent=2.8)
    for axle in ("f","r"):
        for z,side in ((-.079,"r"),(.079,"l")):
            k.own_wheel("roller-"+axle+side,"wheel-"+axle,"sunflower","polyurethane",(0,0,z),.027,pick(.018,.02,.023,.025))
        if scale<=100:
            rod("truck-"+axle,"wheel-"+axle,"shade","aluminium",(0,.013,-.089),(0,.013,.089),.015)
    b("baggy-pants","pelvis","sky","twill",(-.031,0,0),(.151,.123,.149))
    b("sweatshirt","torso","grass","fleece-cotton",(.194,.008,0),(.267,.143,.162))
    b("hood","hood-yoke","grass","fleece-cotton",(.003,.051,0),(.09,.098,.141))
    b("face","head","cream","skin",(-.039,0,0),(.166,.127,.144))
    b("knit-cap","head","cherry","knit",(.086,.004,0),(.105,.142,.152))
    b("nose","head","sunflower","skin",(-.046,-.131,0),(.04,.05,.045))
    for side,sgn in (("l",1),("r",-1)):
        h("denim-leg-"+side,"thigh-"+side,"ink","twill",0,.419,pick(.039,.042,.047,.054))
        h("lower-denim-"+side,"shank-"+side,"ink","twill",0,.438,pick(.033,.035,.04,.045))
        b("skate-heel-"+side,"foot-"+side,"shade","skate-shoe",(.025,-.006,0),(.092,.056,.069))
        b("skate-toe-"+side,"toe-"+side,"shade","skate-shoe",(.024,.019,0),(.088,.04,.073))
        h("hoodie-arm-"+side,"upper-arm-"+side,"grass","fleece-cotton",0,.335,pick(.037,.04,.045,.052))
        h("hoodie-sleeve-"+side,"forearm-"+side,"ink","fleece-cotton",0,.258,pick(.029,.031,.036,.042))
        b("hand-"+side,"hand-"+side,"cream","skin",(.066,.008,0),(.085,.045,.045))
        if scale<=200:
            b("eye-"+side,"head","ink","skin",(-.012,-.122,.051*sgn),(.026,.015,.022))
        if scale<=100:
            rod("hood-cord-"+side,"torso","cream","fleece-cotton",(.38,-.095,.055*sgn),(.256,-.14,.043*sgn),.01)
            b("shoe-stripe-"+side,"toe-"+side,"cream","skate-shoe",(.025,.045,.05*sgn),(.043,.013,.012))
    if scale==50:
        b("pom","head","cherry","knit",(.183,.016,0),(.037,.04,.043))
    details=pick(text("Trucks, striped shoes and pom-pom.","Achsen, gestreifte Schuhe und Bommel."),text("Separate axles and dangling cords.","Getrennte Achsen und Kordeln."),text("Four gold wheels and a green hood.","Vier goldene Rollen und grüne Kapuze."),text("Curved red deck and knitted cap.","Gebogenes rotes Brett und Strickmütze."))
    k.carried()
    k.finish()
    story = text("A red-capped skater balances over a kicked-up cherry deck.","Eine Figur mit roter Mütze balanciert auf einem kirschroten Skateboard.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
