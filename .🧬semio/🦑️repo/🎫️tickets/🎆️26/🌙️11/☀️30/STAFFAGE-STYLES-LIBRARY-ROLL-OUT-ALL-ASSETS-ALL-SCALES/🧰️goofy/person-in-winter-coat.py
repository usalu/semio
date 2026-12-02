"""🎨 A blue quilted parka with a trailing cherry scarf and a green bobble hat."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/person-in-winter-coat", scale, pen=.04 if scale == 500 else None)
    index = (50, 100, 200, 500).index(scale)
    def pick(*values):
        return values[index]
    bead, ring, local, hose = k.bead, k.egg, k.own_bead, k.noodle
    for side,sign in (("l",1),("r",-1)):
        z=.09*sign
        hose("trouser-"+side,"thigh-"+side,"ink","wool-trouser",.012,.43,pick(.041,.044,.048,.054))
        hose("shin-"+side,"shank-"+side,"ink","wool-trouser",0,.43,pick(.037,.038,.045,.052))
        bead("lined-boot-"+side,"foot-"+side,"shade","nubuck-boot",(.009,.121,z),(.102,.121,.09))
        bead("toe-"+side,"toe-"+side,"shade","nubuck-boot",(.167,.074,z),(.108,.074,.095))
        hose("padded-sleeve-"+side,"arm-"+side,"sky","down-parka",0,.329,pick(.075,.079,.084,.093))
        hose("fore-sleeve-"+side,"forearm-"+side,"sky","down-parka",0,.258,pick(.067,.07,.075,.081))
        local("pocket-mitt-"+side,"hand-"+side,"cherry","knit-glove",(.054,0,0),(.077,.059,.055))
        if scale<=100:
            bead("fur-turn-"+side,"foot-"+side,"cream","nubuck-boot",(.001,.191,z),(.096,.039,.096))
        if scale<=200:
            bead("eye-"+side,"head","ink","skin",(.164,1.595,.073*sign),(.019,.032,.024))
    rows=pick([(.612,-.02,.108,.146),(.631,-.018,.148,.182),(.686,-.016,.165,.203),(.805,-.021,.17,.204),(.98,-.028,.156,.186),(1.17,-.034,.142,.162),(1.326,-.039,.155,.184),(1.414,-.031,.137,.16),(1.461,-.029,.089,.111)],[(.61,-.019,.113,.148),(.652,-.021,.163,.197),(.819,-.022,.17,.206),(1.091,-.032,.145,.173),(1.338,-.036,.15,.181),(1.46,-.024,.093,.119)],[(.609,-.021,.121,.154),(.671,-.024,.17,.201),(.925,-.029,.166,.196),(1.336,-.032,.151,.183),(1.465,-.027,.1,.132)],[(.614,-.022,.126,.159),(.702,-.026,.175,.208),(1.28,-.033,.156,.181),(1.472,-.026,.108,.138)])
    ring("parka","lumbar","sky","down-parka","y",rows)
    bead("scarf-wrap","neck","cherry","wool-scarf",(-.001,1.428,0),(.159,.086,.181))
    bead("scarf-end","torso","cherry","wool-scarf",(.118,1.277,-.051),(.046,.175,.06))
    bead("cheeks","head","cream","skin",(.013,1.574,0),(.173,.186,.191))
    bead("nose","head","cherry","skin",(.181,1.564,0),(.053,.046,.054))
    bead("beanie","head","grass","knit-wool",(-.015,1.703,0),(.174,.114,.193))
    bead("bobble","head","sunflower","knit-wool",(-.032,1.828,0),(.054,.055,.057))
    if scale<=200:
        bead("hat-roll","head","grass","knit-wool",(.002,1.67,0),(.182,.044,.199))
    if scale<=100:
        for i,y in enumerate((.756,.92,1.08)):
            bead("quilt-"+str(i),"lumbar","sky","down-parka",(-.026,y,0),(.17,.074,.202-i*.009))
        for i,y in enumerate((1.02,1.22)):
            bead("snap-"+str(i),"lumbar","sunflower","down-parka",(.12,y,0),(.029,.024,.024))
    if scale==50:
        for side,sign in (("l",1),("r",-1)):
            k.rope("pocket-welt-"+side,"lumbar","shade","down-parka",(.097,.941,.137*sign),(.112,1.044,.117*sign),.017)
        for i,z in enumerate((-.085,-.052,-.023)):
            k.rope("tassel-"+str(i),"torso","cherry","wool-scarf",(.116,1.136,z),(.113,1.08,z),.014)
    k.carried()
    k.finish()
    story = text("A blue quilted parka with a trailing cherry scarf and a green bobble hat.","Ein blauer Steppparka mit langem kirschrotem Schal und grüner Bommelmütze.")
    decisions = dict(essence=story, proportions=text("Padded sleeves sit above small mitts tucked into the pockets.","Wattierte Ärmel enden über kleinen Fäustlingen in den Taschen."), simplified=pick(text("Quilt rolls, pocket welts and scarf tassels.","Steppwülste, Taschenleisten und Schalfransen."),text("Quilt rolls and brass snaps remain.","Steppwülste und Messingknöpfe bleiben."),text("The rolled beanie sits over two dot eyes.","Der Mützenumschlag sitzt über zwei Punktaugen."),text("Scarf and pompom stand clear of the coat.","Schal und Bommel heben sich vom Mantel ab.")), omitted=text("Fabric grain and stitching.", "Gewebestruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
