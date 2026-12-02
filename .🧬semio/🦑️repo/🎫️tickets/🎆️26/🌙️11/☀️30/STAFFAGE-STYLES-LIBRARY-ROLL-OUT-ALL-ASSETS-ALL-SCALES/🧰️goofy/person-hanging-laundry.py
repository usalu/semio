"""🧺 A cap, a striped shirt and a cherry wash tub beneath a taut garden line."""
import sys

from e_kit import Carry, text


def build(scale):
    slot=(50,100,200,500).index(scale)
    def pick(*values):
        return values[slot]

    k=Carry("👤️humans/person-hanging-laundry",scale,lift=.929,pen=.04 if scale==500 else None)
    for side,sign in (("l",1),("r",-1)):
        for bone,end,r,m in (("upper-arm",.322,.029,"softshell"),("forearm",.257,.025,"softshell"),("thigh",.414,.036,"cotton-clothing"),("shank",.426,.032,"cotton-clothing")):
            name=bone+"-"+side
            k.noodle(name,name,"ink",m,0,end,pick(r,r+.002,r+.006,r+.014))
        foot="foot-"+side
        k.own_bead("shoe-"+side,foot,"shade","leather-shoe",(.025,-.018,0),(.116,.065,.078))
        k.own_bead("toe-"+side,"toe-"+side,"shade","leather-shoe",(.033,.051,0),(.103,.051,.084))
        hand="hand-"+side
        k.own_bead("palm-"+side,hand,"cream","skin",(.062,-.004,0),(.076,.056,.052))
        if scale<=100:
            k.own_rope("thumb-"+side,hand,"cream","skin",(.03,.036,0),(.075,.085,0),.026)
            k.own_bead("jacket-cuff-"+side,"forearm-"+side,"grass","softshell",(.228,0,0),(.031,.046,.048))
        if scale==50:
            for digit,z in (("index",.039),("middle",0),("little",-.039)):
                k.own_rope(digit+"-"+side,hand,"cream","skin",(.091,-.008,z),(.15,.021,z),.023)
        if scale<=200:
            k.bead("eye-"+side,"head","ink","skin",(.139,1.558,sign*.074),(.02,.031,.023))
    k.bead("seat","pelvis","sky","cotton-clothing",(-.018,.869,0),(.149,.195,.181))
    if scale<=100:
        rows=[(.967,-.017,.122,.148),(.992,-.023,.151,.172),(1.051,-.028,.168,.184),(1.185,-.04,.156,.17),(1.294,-.052,.146,.159),(1.389,-.05,.135,.153),(1.459,-.044,.092,.116)]
        if scale==100:
            rows=[(.968,-.019,.129,.15),(1.006,-.028,.157,.18),(1.095,-.031,.163,.182),(1.306,-.05,.144,.158),(1.449,-.045,.102,.127)]
        k.egg("jacket","torso","grass","softshell","y",rows)
    else:
        k.bead("jacket","torso","grass","softshell",(-.039,1.208,0),(.166,.25,.183))
    k.bead("face","head","cream","skin",(-.012,1.533,0),(.168,.185,.193))
    k.bead("nose","head","cherry","skin",(.152,1.51,0),(.052,.047,.055))
    k.bead("cap","head","sky","cap-fabric",(-.022,1.679,0),(.18,.09,.195))
    k.bead("peak","head","sky","cap-fabric",(.119,1.652,0),(.119,.027,.145))
    if scale==50:
        k.bead("cap-button","head","sunflower","cap-fabric",(-.043,1.766,0),(.026,.023,.027))
        k.bead("zip","torso","sunflower","softshell",(.106,1.21,0),(.018,.138,.016))
    k.noodle("line","clothesline","ink","pp-line",0,1.2,pick(.009,.013,.017,.024))
    shirt="shirt"
    k.own_bead("shirt-body",shirt,"sunflower","wet-cotton",(0,-.335,.22),(.027,.356,.254))
    for label,z,tip in (("right",.025,-.102),("left",.416,.542)):
        k.own_rope("sleeve-"+label,shirt,"sunflower","wet-cotton",(0,-.072,z),(0,-.174,tip),pick(.076,.079,.086,.092))
        k.own_rope("peg-"+label,shirt,"shade","beech-peg",(.007,-.048,z),(.014,.038,z),pick(.022,.026,.031,.034))
    if scale<=200:
        k.own_bead("stripe",shirt,"cream","wet-cotton",(.02,-.35,.22),(.018,.039,.249))
    if scale<=100:
        k.own_bead("stripe-low",shirt,"cream","wet-cotton",(.019,-.485,.22),(.017,.027,.233))
        k.own_bead("collar",shirt,"cherry","wet-cotton",(.014,-.041,.22),(.02,.031,.099))
    if scale==50:
        for i,z in enumerate((.025,.416)):
            k.own_bead("spring-"+str(i),shirt,"ink","steel-spring",(.025,.002,z),(.013,.014,.025))
    tubrows=pick([(0,0,.142,.197),(.021,0,.159,.217),(.08,0,.176,.24),(.161,0,.195,.264),(.238,0,.204,.285),(.27,0,.194,.276)],[(0,0,.145,.207),(.044,0,.167,.229),(.134,0,.188,.258),(.243,0,.207,.286),(.271,0,.193,.275)],[(0,0,.143,.206),(.115,0,.182,.251),(.245,0,.206,.285),(.273,0,.195,.276)],[(0,0,.151,.215),(.099,0,.18,.251),(.244,0,.207,.286),(.277,0,.196,.274)])
    k.own("wash-tub","basket","cherry","pp-basket",tubrows,exponent=2.7)
    k.own_bead("linen","basket","cream","wet-cotton",(.266,0,0),(.063,.164,.243))
    if scale<=100:
        k.own_bead("fold","basket","sky","wet-cotton",(.306,.028,-.08),(.044,.109,.13))
    if scale==50:
        for i,z in enumerate((-.132,0,.132)):
            k.own_bead("basket-slot-"+str(i),"basket","shade","pp-basket",(.173,-.176,z),(.045,.018,.024))
    k.carried()
    k.finish()
    detail=pick(text("Stripes and collar, sprung wooden pegs, vented wash tub and cap button.","Streifen und Kragen, Holzklammern mit Federn, geschlitzter Waschkorb und Mützenknopf."),text("Two shirt bands, broad pegs and a folded blue towel.","Zwei Hemdstreifen, breite Klammern und ein gefaltetes blaues Handtuch."),text("One bright shirt stripe sits between the two sleeve ends.","Ein heller Streifen liegt zwischen den beiden Ärmelenden."),text("The yellow tee, cherry basket and long ink line survive.","Gelbes T-Shirt, kirschroter Korb und lange Tuscheleine bleiben."))
    decisions=dict(essence=text("A gardener in a blue peaked cap pegs a yellow tee over a full wash tub.","Eine Figur mit blauer Schirmmütze hängt ein gelbes T-Shirt über dem vollen Waschkorb auf."),proportions=text("Cap peak and round cheeks stand back from the two raised gloves.","Mützenschirm und runde Wangen stehen hinter den beiden erhobenen Handschuhen."),simplified=detail,omitted=text("Cloth weave, basket lattice and shoe laces.","Stoffstruktur, Korbgitter und Schnürsenkel."))
    k.write(decisions,decisions,text("Hand-built for the shaking, raising and pegging motion.","Von Hand für Ausschütteln, Anheben und Festklammern modelliert."),created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
