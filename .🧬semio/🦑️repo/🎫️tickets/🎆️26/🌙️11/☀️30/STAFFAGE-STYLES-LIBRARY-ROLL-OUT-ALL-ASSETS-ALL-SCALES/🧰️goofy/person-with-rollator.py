"""🎨 A red-bereted walker leans over a cherry rollator with a yellow tote."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/person-with-rollator", scale, pen=.04 if scale == 500 else None)
    index = (50, 100, 200, 500).index(scale)
    def pick(*values):
        return values[index]
    bead, ring, local, hose = k.bead, k.egg, k.own_bead, k.noodle
    frame="frame"
    for side,sign in (("l",1),("r",-1)):
        z=.245*sign
        for axle in ("rear","front"):
            wheel="wheel-"+axle
            k.own_wheel("tyre-"+axle+"-"+side,wheel,"ink","pu-tyre",(0,0,z),.1,pick(.023,.026,.031,.037))
            local("hub-"+axle+"-"+side,wheel,"sunflower","alu-red-paint",(0,0,z+sign*.026),(.044,.044,.024))
        k.own_rope("main-rail-"+side,frame,"cherry","alu-red-paint",(.485,.137,z),(.095,.709,z),pick(.026,.029,.035,.041))
        k.own_rope("rear-leg-"+side,frame,"cherry","alu-red-paint",(.004,.112,z),(.312,.419,z),pick(.024,.027,.032,.039))
        k.own_rope("post-"+side,frame,"shade","alu-red-paint",(.092,.704,z),(.066,.834,z),pick(.019,.023,.027,.034))
        k.own_rope("grip-"+side,frame,"shade","rubber-grip",(-.027,.837,z),(.084,.837,z),pick(.03,.034,.04,.043))
        if scale<=100:
            k.own_rope("brake-"+side,frame,"ink","rubber-grip",(-.004,.787,z),(.071,.81,z),.019)
            local("clamp-"+side,frame,"sunflower","alu-red-paint",(.115,.684,z),(.04,.04,.039))
        if scale==50:
            k.own_rope("brake-cable-"+side,frame,"ink","rubber-grip",(.095,.769,z),(.017,.218,z),.011)
        hose("thigh-"+side,"thigh-"+side,"ink","wool-trouser",0,.389,pick(.033,.035,.042,.049))
        hose("leg-"+side,"shank-"+side,"ink","wool-trouser",0,.385,pick(.027,.03,.036,.042))
        hose("arm-"+side,"arm-"+side,"ink","loden-wool",0,.294,pick(.032,.034,.04,.047))
        hose("forearm-"+side,"forearm-"+side,"ink","loden-wool",0,.231,pick(.027,.029,.035,.042))
        bead("shoe-"+side,"foot-"+side,"shade","leather-shoe",(.008,.066,.085*sign),(.103,.066,.071))
        bead("toe-"+side,"toe-"+side,"shade","leather-shoe",(.139,.052,.085*sign),(.095,.052,.074))
        local("hand-"+side,"hand-"+side,"cream","skin-aged",(.052,0,0),(.071,.053,.045))
        if scale<=100:
            k.own_rope("thumb-"+side,"hand-"+side,"cream","skin-aged",(.032,.033,0),(.072,.079,0),.024)
        if scale<=200:
            bead("eye-"+side,"head","ink","skin-aged",(.147,1.43,.071*sign),(.019,.032,.023))
    local("seat",frame,"shade","nylon-seat",(.249,.502,0),(.172,.046,.258))
    local("basket",frame,"grass","nylon-grey",(.348,.351,0),(.128,.128,.213))
    local("tote",frame,"sunflower","cotton-tote",(.444,.397,0),(.105,.114,.146))
    k.own_rope("backrest",frame,"cherry","alu-red-paint",(.348,.663,-.236),(.348,.663,.236),pick(.033,.037,.041,.046))
    for side,sign in (("l",1),("r",-1)):
        k.own_rope("backrest-brace-"+side,frame,"cherry","alu-red-paint",(.321,.457,.23*sign),(.35,.658,.23*sign),.026)
    if scale<=100:
        k.own_rope("bag-loop",frame,"shade","cotton-tote",(.434,.514,-.078),(.434,.514,.078),.019)
    rows=pick([(.589,-.026,.108,.13),(.621,-.032,.142,.169),(.712,-.035,.152,.181),(.859,-.033,.15,.182),(1.008,-.029,.142,.169),(1.166,-.026,.13,.152),(1.302,-.019,.113,.132)],[(.591,-.028,.116,.14),(.641,-.033,.149,.174),(.805,-.034,.153,.183),(1.064,-.029,.14,.164),(1.305,-.02,.113,.133)],[(.59,-.029,.123,.149),(.687,-.034,.154,.181),(.966,-.031,.15,.18),(1.302,-.02,.118,.139)],[(.59,-.029,.129,.15),(.737,-.034,.159,.186),(1.301,-.018,.12,.143)])
    ring("coat","torso","grass","loden-wool","y",rows)
    bead("cheeks","head","cream","skin-aged",(.004,1.414,0),(.161,.191,.176))
    bead("hair","head","cream","hair-white",(-.071,1.501,0),(.136,.102,.164))
    bead("beret","head","cherry","wool-beret",(-.041,1.559,.019),(.174,.078,.188))
    bead("stalk","head","cherry","wool-beret",(-.058,1.629,.029),(.025,.034,.025))
    bead("nose","head","cherry","skin-aged",(.166,1.402,0),(.048,.044,.051))
    if scale==50:
        for i,y in enumerate((.774,.926,1.073)):
            bead("frog-"+str(i),"torso","sunflower","loden-wool",(.114,y,0),(.022,.019,.042))
    k.carried()
    k.finish()
    story = text("A red-bereted walker leans over a cherry rollator with a yellow tote.","Eine Figur mit roter Baskenmütze stützt sich auf einen kirschroten Rollator mit gelber Tasche.")
    decisions = dict(essence=story, proportions=text("Four low wheels and a broad seat enclose the shopping basket.","Vier tiefe Räder und ein breiter Sitz rahmen den Einkaufskorb."), simplified=pick(text("Brake cables, levers, clamps and a separate tote.","Bremszüge, Bremshebel, Klemmen und separate Tasche."),text("Separate brakes and yellow wheel hubs.","Getrennte Bremsen und gelbe Radnaben."),text("The red frame surrounds a green basket.","Der rote Rahmen umgibt einen grünen Korb."),text("All four wheels remain on their rolling axles.","Alle vier Räder bleiben auf ihren beweglichen Achsen.")), omitted=text("Fabric grain and stitching.", "Gewebestruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
