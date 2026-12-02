"""🎨 A hooded yellow rain bell over two blue wellingtons."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/person-in-rain-poncho", scale, pen=.04 if scale == 500 else None)
    index = (50, 100, 200, 500).index(scale)
    def pick(*values):
        return values[index]
    bead, ring, local, hose = k.bead, k.egg, k.own_bead, k.noodle
    for side, sign in (("l",1),("r",-1)):
        z=.092*sign
        hose("thigh-"+side,"thigh-"+side,"ink","wool-trouser",0,.451,pick(.037,.038,.045,.054))
        hose("shin-"+side,"shank-"+side,"ink","wool-trouser",0,.436,pick(.033,.035,.041,.049))
        bead("welly-"+side,"shank-"+side,"sky","rubber-boot",(.002,.225,z),(.078,.181,.076))
        bead("heel-"+side,"foot-"+side,"sky","rubber-boot",(.029,.079,z),(.135,.079,.085))
        bead("toe-"+side,"toe-"+side,"sky","rubber-boot",(.196,.063,z),(.104,.063,.089))
        hose("upper-fold-"+side,"arm-"+side,"sunflower","pvc-poncho",0,.338,pick(.064,.066,.071,.078))
        hose("lower-fold-"+side,"forearm-"+side,"sunflower","pvc-poncho",0,.262,pick(.064,.066,.071,.078))
        local("glove-"+side,"hand-"+side,"cream","skin",(.055,0,0),(.079,.056,.053))
        if scale<=100:
            bead("welt-"+side,"shank-"+side,"cream","rubber-boot",(.002,.355,z),(.08,.034,.079))
            local("thumb-"+side,"thumb-proximal-"+side,"cream","skin",(.022,0,0),(.041,.025,.025))
        if scale<=200:
            bead("eye-"+side,"head","ink","skin",(.17,1.67,.077*sign),(.019,.032,.024))
    cape=pick(
        [(.657,-.018,.179,.291),(.681,-.02,.216,.337),(.717,-.021,.239,.36),(.78,-.022,.234,.354),(.91,-.028,.208,.322),(1.095,-.036,.189,.277),(1.283,-.039,.161,.225),(1.448,-.029,.146,.204),(1.505,-.014,.096,.128)],
        [(.652,-.021,.173,.286),(.692,-.023,.236,.357),(.764,-.023,.234,.355),(1.014,-.032,.201,.301),(1.304,-.032,.16,.224),(1.507,-.014,.103,.139)],
        [(.65,-.022,.181,.294),(.706,-.024,.24,.359),(.982,-.026,.206,.307),(1.334,-.032,.155,.216),(1.51,-.015,.104,.143)],
        [(.65,-.021,.19,.3),(.713,-.022,.242,.364),(1.095,-.033,.191,.275),(1.49,-.015,.121,.156)])
    ring("cape","lumbar","sunflower","pvc-poncho","y",cape)
    bead("hood","head","sunflower","pvc-poncho",(-.016,1.637,0),(.208,.244,.219))
    bead("face-opening","head","shade","pvc-poncho",(.097,1.63,0),(.11,.175,.174))
    bead("face","head","cream","skin",(.111,1.627,0),(.103,.153,.147))
    bead("nose","head","cherry","skin",(.212,1.617,0),(.048,.043,.053))
    if scale<=200:
        bead("sou-wester-lip","head","sunflower","pvc-poncho",(.124,1.763,0),(.143,.046,.183))
    if scale<=100:
        for y in (.995,1.15,1.3):
            bead("snap-"+str(round(y*1000)),"lumbar","shade","pvc-poncho",(.155,y,0),(.022,.023,.024))
    if scale==50:
        for side,sign in (("l",1),("r",-1)):
            k.rope("pleat-"+side,"lumbar","cream","pvc-poncho",(.109,.86,.206*sign),(.116,1.22,.134*sign),.013)
            bead("drawstop-"+side,"head","cherry","pvc-poncho",(.146,1.49,.082*sign),(.023,.026,.023))
    k.carried()
    k.finish()
    story = text("A hooded yellow rain bell over two blue wellingtons.","Eine gelbe Regenglocke mit Kapuze über zwei blauen Gummistiefeln.")
    decisions = dict(essence=story, proportions=text("The wide dripping hem narrows to a deep hood around the cheeks.","Der breite Tropfsaum verjüngt sich zur tiefen Kapuze um die Wangen."), simplified=pick(text("Hem pleats and hood toggles.","Saumfalten und Kapuzenstopper."),text("Three press studs mark the cape.","Drei Druckknöpfe markieren das Cape."),text("The hood lip and eye dots remain.","Kapuzenschirm und Augenpunkte bleiben."),text("One flared cape below an oval hood.","Ein ausgestelltes Cape unter einer ovalen Kapuze.")), omitted=text("Fabric grain and stitching.", "Gewebestruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
