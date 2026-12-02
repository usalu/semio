"""🎨 A plum-shaped green pullover curves out in front of a figure with a high hair knot."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/pregnant-person", scale, pen=.04 if scale == 500 else None)
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod = k.own_bead, k.noodle, k.own_rope
    b("legging-seat","pelvis","shade","stretch-leggings",(-.018,.018,0),(.16,.143,.172))
    b("knit-back","lumbar","grass","knit-wool-sweater",(.132,.028,0),(.236,.14,.167))
    b("shoulders","torso","grass","knit-wool-sweater",(.149,.003,0),(.205,.133,.17))
    b("sweater-belly","belly","grass","knit-wool-sweater",(.119,-.011,0),(pick(.193,.194,.198,.203),.19,.176))
    b("jaw","head","cream","skin",(-.045,-.012,0),(.167,.144,.158))
    b("swept-hair","head","shade","hair",(.051,.035,0),(.099,.143,.154))
    b("topknot","head","shade","hair",(.132,.11,0),(.083,.074,.079))
    b("nose","head","sunflower","skin",(-.064,-.151,0),(.044,.045,.053))
    for side,sgn in (("l",1),("r",-1)):
        h("legging-"+side,"thigh-"+side,"ink","stretch-leggings",-.01,.409,pick(.041,.045,.05,.058))
        h("shin-"+side,"shank-"+side,"ink","stretch-leggings",0,.397,pick(.03,.033,.039,.045))
        b("ankle-"+side,"foot-"+side,"cherry","leather-ankle-boot",(.006,0,0),(.099,.068,.064))
        b("broad-toe-"+side,"toe-"+side,"cherry","leather-ankle-boot",(.017,.046,0),(.096,.046,.069))
        h("knitted-arm-"+side,"arm-"+side,"grass","knit-wool-sweater",0,.312,pick(.038,.041,.046,.051))
        h("forearm-"+side,"forearm-"+side,"ink","knit-wool-sweater",0,.245,pick(.027,.03,.035,.042))
        b("mitten-"+side,"hand-"+side,"cream","skin",(.057,.012,0),(.079,.052,.045))
        if scale<=200:
            b("eye-"+side,"head","ink","skin",(-.032,-.137,sgn*.065),(.027,.019,.024))
        if scale<=100:
            b("turnback-"+side,"forearm-"+side,"sunflower","knit-wool-sweater",(.212,0,0),(.038,.046,.047))
            b("thumb-"+side,"hand-"+side,"cream","skin",(.032,.054,0),(.047,.031,.028))
        if scale==50:
            b("earring-"+side,"head","cherry","skin",(-.085,.019,sgn*.152),(.022,.016,.018))
    if scale<=100:
        b("hair-tie","head","sunflower","hair",(.107,.084,0),(.021,.068,.071))
    details=pick(text("Red earrings, gold hair tie and turned cuffs.","Rote Ohrringe, goldenes Haarband und Ärmelaufschläge."),text("Hair tie and knitted cuffs.","Haarband und Strickbündchen."),text("Two eye marks, a round knot and pullover.","Augenpunkte, runder Dutt und Pullover."),text("Broad green belly, knot and cherry boots.","Grüner Bauch, Dutt und kirschrote Stiefel."))
    k.carried()
    k.finish()
    story = text("A plum-shaped green pullover curves out in front of a figure with a high hair knot.","Ein pflaumenförmiger grüner Pullover wölbt sich vor der Figur mit hohem Haarknoten.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
