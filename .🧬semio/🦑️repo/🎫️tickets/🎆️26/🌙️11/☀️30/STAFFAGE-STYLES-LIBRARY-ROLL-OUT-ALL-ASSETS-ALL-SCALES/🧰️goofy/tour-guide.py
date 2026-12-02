"""🎨 A guide points ahead while a red swallowtail flag rises above a blue jacket."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/tour-guide", scale, pen={500:.04}.get(scale))
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    b("slacks","pelvis","shade","cotton-clothing",(-.021,.001,0),(.143,.126,.159))
    loft("field-jacket","torso","sky","softshell",[(-.068,.011,.133,.154),(.056,.013,.141,.161),(.249,.005,.137,.157),(.36,.009,.141,.17),(.409,0,.097,.126)])
    b("face","head","cream","skin",(-.027,-.004,0),(.17,.142,.159))
    b("baseball-cap","head","grass","cap-fabric",(.099,.013,0),(.088,.151,.166))
    b("bill","head","grass","cap-fabric",(.054,-.109,0),(.028,.115,.129))
    b("nose","head","cherry","skin",(-.04,-.144,0),(.043,.047,.052))
    for s,sgn in (("l",1),("r",-1)):
        h("stride-"+s,"thigh-"+s,"ink","cotton-clothing",0,.411,pick(.037,.041,.046,.054))
        h("shin-"+s,"shank-"+s,"ink","cotton-clothing",0,.431,pick(.029,.032,.038,.045))
        b("boot-"+s,"foot-"+s,"shade","leather-shoe",(.025,-.009,0),(.096,.056,.069))
        b("toe-"+s,"toe-"+s,"shade","leather-shoe",(.018,.043,0),(.091,.043,.073))
        h("sleeve-"+s,"upper-arm-"+s,"sky","softshell",0,.326,pick(.037,.04,.046,.052))
        h("forearm-"+s,"forearm-"+s,"ink","softshell",0,.255,pick(.027,.03,.035,.041))
        b("grip-"+s,"hand-"+s,"cream","skin",(.067,.008,0),(.081,.048,.045))
        if scale<=200:
            b("eye-"+s,"head","ink","skin",(-.006,-.132,.059*sgn),(.026,.017,.023))
        if scale<=100:
            rod("lanyard-"+s,"torso","shade","softshell",(.373,-.094,.067*sgn),(.206,-.146,.006),.008)
    h("pointer","pointer","sunflower","pointer-aluminium",-.02,.55,pick(.013,.016,.02,.025))
    h("mast","flag-pole","shade","pointer-aluminium",-.022,.995,pick(.016,.019,.022,.027))
    loft("flag-field","flag","cherry","flag-textile",[(.006,.095,.096,.014),(.079,.101,.104,.019),(.174,.096,.101,.023),(.278,.09,.089,.02)],exponent=3.3)
    for i,(v,tip) in enumerate(((.042,-.011),(.138,.168))):
        loft("flag-tail-"+str(i),"flag","cherry","flag-textile",[(.243,v,.049,.016),(.301,v,.046,.019),(.386,(v+tip)*.5,.026,.017),(.454,tip,.01,.011)],exponent=2.7)
    if scale<=200:
        b("badge","torso","cream","cotton-clothing",(.179,-.14,.007),(.052,.017,.039))
    if scale<=100:
        rod("hoist","flag","cream","flag-textile",(.023,0,.018),(.023,.18,.018),.012)
    if scale==50:
        b("badge-picture","torso","sky","cotton-clothing",(.19,-.156,.009),(.02,.008,.017))
    details=pick(text("Flag hoist, two streamers and badge portrait.","Flaggenliektau, zwei Zipfel und Ausweisbild."),text("Separate lanyard and flag hoist.","Getrenntes Schlüsselband und Liektau."),text("Flag tails and white badge.","Fahnenzipfel und weißer Ausweis."),text("Red swallowtail, pole and yellow pointer.","Roter Schwalbenschwanz, Mast und gelber Zeigestab."))
    k.carried()
    k.finish()
    story = text("A guide points ahead while a red swallowtail flag rises above a blue jacket.","Ein Guide weist nach vorn, während eine rote Schwalbenschwanzflagge über der blauen Jacke weht.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface texture and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
