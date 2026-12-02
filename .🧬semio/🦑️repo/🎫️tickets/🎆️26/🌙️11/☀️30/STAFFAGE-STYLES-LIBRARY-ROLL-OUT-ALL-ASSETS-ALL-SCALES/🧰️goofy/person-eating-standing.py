"""🥖 Lunch break with a sesame roll, leafy filling and a ribbed water bottle."""
import sys

from e_kit import Carry, text


def build(scale):
    slot=(50,100,200,500).index(scale)
    def pick(*values):
        return values[slot]

    k=Carry("👤️humans/person-eating-standing",scale,pen=.04 if scale==500 else None)
    for side,sign in (("l",1),("r",-1)):
        for bone,end,radius,m in (("arm",.33,.028,"cotton-sweatshirt"),("forearm",.258,.025,"cotton-sweatshirt"),("thigh",.437,.036,"cotton-twill"),("shank",.423,.032,"cotton-twill")):
            name=bone+"-"+side
            k.noodle(name,name,"ink",m,0,end,pick(radius,radius+.002,radius+.007,radius+.013))
        k.bead("heel-"+side,"foot-"+side,"cream","leather-sneaker",(.018,.068,sign*.096),(.121,.068,.078))
        k.bead("toe-"+side,"toe-"+side,"cream","leather-sneaker",(.168,.054,sign*.096),(.11,.054,.084))
        hand="hand-"+side
        k.own_bead("mitten-"+side,hand,"cream","skin",(.066,-.012,0),(.083,.064,.052))
        if scale<=100:
            k.own_rope("thumb-"+side,hand,"cream","skin",(.02,.04,.008),(.066,.09,.015),.025)
        if scale==50:
            for digit,z in (("index",.035),("middle",0),("little",-.035)):
                k.own_rope(digit+"-"+side,hand,"cream","skin",(.092,-.008,z),(.15,.021,z),.023)
            k.bead("sole-"+side,"foot-"+side,"shade","leather-sneaker",(.016,.022,sign*.096),(.115,.021,.079))
            k.bead("sole-tip-"+side,"toe-"+side,"shade","leather-sneaker",(.165,.018,sign*.096),(.104,.017,.081))
        if scale<=200:
            k.bead("eye-"+side,"head","ink","skin",(.168,1.606,sign*.069),(.021,.036,.023))
    k.bead("chinos","pelvis","grass","cotton-twill",(-.013,.893,0),(.149,.177,.177))
    if scale<=100:
        rows=[(.994,-.013,.124,.152),(1.016,-.016,.156,.174),(1.078,-.027,.161,.181),(1.201,-.033,.151,.173),(1.313,-.045,.139,.166),(1.422,-.046,.134,.152),(1.488,-.031,.109,.126)]
        if scale==100:
            rows=[(.993,-.016,.125,.15),(1.025,-.02,.16,.177),(1.134,-.03,.158,.18),(1.345,-.045,.137,.16),(1.483,-.032,.107,.124)]
        k.egg("pullover","torso","sunflower","cotton-sweatshirt","y",rows)
    else:
        k.bead("pullover","torso","sunflower","cotton-sweatshirt",(-.033,1.235,0),(.162,.252,.183))
    k.bead("head","head","cream","skin",(.014,1.578,0),(.181,.205,.197))
    k.bead("parted-hair","head","shade","hair",(-.026,1.716,0),(.172,.092,.192))
    k.own_bead("tail","ponytail","shade","hair",(.088,.012,0),(.134,.061,.071))
    k.bead("nose","head","cherry","skin",(.184,1.558,0),(.047,.046,.054))
    if scale<=100:
        k.bead("hood","torso","sunflower","cotton-sweatshirt",(-.103,1.419,0),(.083,.09,.146))
        k.own_bead("hair-tie","ponytail","cherry","hair",(.035,0,0),(.032,.068,.071))
    if scale==50:
        k.bead("kangaroo-pocket","torso","sunflower","cotton-sweatshirt",(.118,1.088,0),(.029,.069,.11))
        for side,sign in (("l",1),("r",-1)):
            k.rope("cord-"+side,"torso","cream","cotton-sweatshirt",(.075,1.411,.042*sign),(.097,1.33,.053*sign),.012)
    k.own_bead("baguette","sandwich","sunflower","bread-roll",(.029,0,0),(pick(.136,.138,.143,.15),.066,.062))
    if scale<=200:
        k.own_bead("lettuce","sandwich","grass","sandwich-filling",(.023,.002,.025),(.111,.069,.023))
        k.own_bead("lower-bun","sandwich","sunflower","bread-roll",(.03,.003,.043),(.122,.061,.033))
    if scale==50:
        for i,x in enumerate((-.024,.029,.081)):
            k.own_bead("scoring-"+str(i),"sandwich","cream","bread-roll",(x,0,-.053),(.012,.029,.012))
    bottle=pick([(-.114,0,.043,.043),(-.097,0,.052,.052),(-.052,0,.048,.048),(.002,0,.041,.041),(.045,0,.054,.054),(.071,0,.049,.049),(.099,0,.027,.027),(.13,0,.021,.021)],[(-.115,0,.044,.044),(-.078,0,.053,.053),(.012,0,.045,.045),(.066,0,.053,.053),(.103,0,.026,.026),(.13,0,.021,.021)],[(-.112,0,.05,.05),(-.062,0,.059,.059),(.055,0,.056,.056),(.108,0,.03,.03),(.13,0,.026,.026)],[(-.115,0,.047,.047),(-.07,0,.064,.064),(.062,0,.061,.061),(.119,0,.036,.036)])
    k.own("bottle","bottle","sky","pet-bottle",bottle)
    k.own_bead("cap","bottle","cherry","pet-bottle",(.135,0,0),(.027,.034,.034))
    if scale<=100:
        k.own_bead("label","bottle","cream","pet-bottle",(.002,0,0),(.027,.048,.048))
    k.carried()
    k.finish()
    detail=pick(text("Slashes in the roll, layered filling and a pinched bottle waist.","Einschnitte im Brötchen, belegte Schichten und eine schmale Flaschentaille."),text("The bun separates into bread and lettuce, the bottle keeps its band.","Das Brötchen zeigt Brot und Salat, die Flasche behält die Banderole."),text("Broad sandwich layers and a two-colour bottle.","Breite Brotschichten und eine zweifarbige Flasche."),text("A single long roll, a blue bottle and a trailing ponytail.","Ein längliches Brötchen, eine blaue Flasche und ein hängender Zopf."))
    decisions=dict(essence=text("A long-haired lunch-break figure bites a roll and carries water.","Eine langhaarige Figur beißt in der Mittagspause in ein Brötchen und trägt Wasser."),proportions=text("Rounded cheeks above a butter-yellow hoodie and grass-green trousers.","Runde Wangen über buttergelbem Kapuzenpulli und grasgrüner Hose."),simplified=detail,omitted=text("Fabric weave, bottle lettering and sandwich crumbs.","Gewebe, Flaschenbeschriftung und Brotkrümel."))
    k.write(decisions,decisions,text("An independently animated roll, bottle and ponytail.","Brötchen, Flasche und Pferdeschwanz bewegen sich unabhängig."),created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
