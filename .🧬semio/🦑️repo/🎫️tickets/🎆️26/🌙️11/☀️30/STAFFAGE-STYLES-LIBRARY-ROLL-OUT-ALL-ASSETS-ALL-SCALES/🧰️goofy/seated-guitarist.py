"""🎨 A quiffed guitarist strums a golden guitar on a wooden stool."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/seated-guitarist", scale, pen=.04 if scale == 500 else None)
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod = k.own_bead, k.noodle, k.own_rope
    b("jeans","pelvis","sky","denim",(-.018,.006,0),(.146,.145,.163))
    b("waistcoat","torso","cherry","flannel",(.213,-.005,0),(.259,.139,.166))
    b("cheek","head","cream","skin",(-.027,-.004,0),(.176,.15,.167))
    b("pompadour","head","shade","hair",(.106,-.028,0),(.095,.162,.172))
    b("round-nose","head","sunflower","skin",(-.035,-.152,0),(.05,.049,.048))
    for side,sgn in (("l",1),("r",-1)):
        h("denim-knee-"+side,"thigh-"+side,"ink","denim",0,.43,pick(.04,.044,.05,.058))
        h("denim-shin-"+side,"shank-"+side,"ink","denim",0,.435,pick(.031,.035,.04,.046))
        b("boot-"+side,"foot-"+side,"shade","leather",(.025,-.013,0),(.103,.061,.071))
        b("toe-"+side,"toe-"+side,"shade","leather",(.022,.045,0),(.097,.045,.073))
        h("flannel-"+side,"upper-arm-"+side,"cherry","flannel",0,.327,pick(.038,.041,.046,.054))
        h("playing-arm-"+side,"forearm-"+side,"ink","skin",0,.257,pick(.026,.029,.035,.04))
        b("playing-hand-"+side,"hand-"+side,"cream","skin",(.057,.008,0),(.075,.052,.045))
        if scale<=200:
            b("eye-"+side,"head","ink","skin",(.003,-.141,.061*sgn),(.029,.018,.023))
        if scale<=100:
            b("rolled-cuff-"+side,"upper-arm-"+side,"sky","flannel",(.286,0,0),(.032,.046,.047))
    b("stool-seat","stool","shade","pine",(.583,0,0),(.039,.185,.188))
    for i,(v,z) in enumerate(((.14,.136),(.14,-.136),(-.158,.122),(-.158,-.122))):
        rod("stool-leg-"+str(i),"stool","shade","pine",(.026,v,z),(.573,v*.70,z*.72),.026)
    k.own("sounding-box","guitar","sunflower","spruce",[(-.267,0,.045,.105),(-.218,0,.054,.167),(-.142,0,.058,.191),(-.067,0,.055,.164),(.01,0,.05,.111),(.078,0,.05,.137),(.143,0,.045,.14),(.205,0,.038,.075)],exponent=2.1)
    rod("neck","guitar","shade","mahogany",(.143,0,0),(.66,0,0),pick(.031,.034,.038,.043))
    b("headstock","guitar","shade","rosewood",(.681,0,0),(.08,.034,.053))
    b("sound-hole","guitar","ink","rosewood",(.033,-.054,0),(.054,.012,.053))
    if scale<=200:
        rod("bridge","guitar","shade","rosewood",(-.13,-.064,-.056),(-.13,-.064,.056),.013)
    if scale<=100:
        for i,z in enumerate((-.018,.018)):
            rod("string-"+str(i),"guitar","cream","steel",(-.132,-.068,z),(.674,-.035,z*.7),.005)
    if scale==50:
        for i,u in enumerate((.646,.691,.732)):
            rod("peg-"+str(i),"guitar","cream","steel",(u,0,-.071),(u,0,.068),.012)
    details=pick(text("Tuning pegs, two strings and bridge.","Stimmwirbel, zwei Saiten und Steg."),text("Separate strings and rolled cuffs.","Getrennte Saiten und Ärmelaufschläge."),text("Sound hole, bridge and broad guitar waist.","Schallloch, Steg und breite Gitarrentaille."),text("Yellow guitar, dark neck and stool.","Gelbe Gitarre, dunkler Hals und Hocker."))
    k.carried()
    k.finish()
    story = text("A quiffed guitarist strums a golden guitar on a wooden stool.","Eine Figur mit Haartolle spielt auf einem Holzhocker eine goldgelbe Gitarre.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
