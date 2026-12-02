"""🎨 A cross-legged picnicker raises a scarlet apple over a broad gingham rug."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/picnicker-sitting-on-ground", scale, pen=.04 if scale == 500 else None)
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod = k.own_bead, k.noodle, k.own_rope
    width=pick(.693,.69,.685,.679)
    k.own("picnic-rug","blanket","grass","wool-blanket",[(-.5,.006,.005,.55),(-.465,.006,.006,.598),(.859,.006,.006,.598),(.9,.006,.005,.55)],w=0,exponent=4)
    for side,sign in (("l",1),("r",-1)):
        h("denim-knee-"+side,"thigh-"+side,"sky","denim",0,.413,pick(.049,.052,.059,.068))
        h("folded-shin-"+side,"shank-"+side,"ink","denim",0,.418,pick(.035,.039,.045,.052))
        b("boot-"+side,"foot-"+side,"shade","leather",(.05,-.018,-.042*sign),(.129,.066,.08))
        b("toe-"+side,"toe-"+side,"shade","leather",(.025,.037,-.039*sign),(.08,.037,.076))
        h("flannel-arm-"+side,"upper-arm-"+side,"cherry","flannel",0,.315,pick(.038,.042,.049,.055))
        h("rolled-sleeve-"+side,"forearm-"+side,"ink","flannel",0,.247,pick(.028,.03,.036,.042))
        b("apple-hand-"+side,"hand-"+side,"cream","skin",(.068,0,0),(.08,.053,.05))
        if scale<=200:
            b("eye-"+side,"head","ink","skin",(.007,-.142,sign*.066),(.03,.018,.024))
        if scale<=100:
            b("turnup-"+side,"shank-"+side,"sky","denim",(.36,0,0),(.038,.052,.052))
            b("thumb-"+side,"hand-"+side,"cream","skin",(.05,.053,0),(.052,.031,.029))
        if scale==50:
            b("ear-"+side,"head","cream","skin",(-.027,0,sign*.15),(.043,.027,.039))
    b("jeans-seat","pelvis","sky","denim",(.028,.004,0),(.129,.138,.17))
    b("flannel-shirt","torso","cherry","flannel",(.213,.004,0),(.267,.139,.179))
    b("chin","head","cream","skin",(-.035,-.002,0),(.164,.153,.168))
    b("forelock","head","shade","hair",(.09,.011,0),(.071,.148,.166))
    b("apple-nose","head","sunflower","skin",(-.029,-.15,0),(.042,.05,.046))
    b("fruit","apple","cherry","apple",(.012,.006,-.074),(pick(.072,.075,.08,.086),.071,.073))
    if scale<=200:
        rod("stalk","apple","shade","apple",(.016,-.05,-.08),(.024,-.095,-.087),.011)
    if scale<=100:
        for i,z in enumerate((-.47,.47)):
            rod("woven-border-"+str(i),"blanket","cream","wool-blanket",(.2-width+.035,.013,z),(.2+width-.035,.013,z),.009)
        b("leaf","apple","grass","apple",(.042,-.086,-.078),(.028,.013,.024))
    if scale==50:
        for i,x in enumerate((-.397,.79)):
            rod("weft-"+str(i),"blanket","sunflower","wool-blanket",(x,.014,-.547),(x,.014,.547),.008)
    details=pick(text("Woven checks, apple leaf and sleeve rolls.","Webkaro, Apfelblatt und Ärmelaufschläge."),text("Border stripes and leaf.","Randstreifen und Blatt."),text("Apple stalk and eyes.","Apfelstiel und Augen."),text("Large apple and spread rug.","Großer Apfel und breite Decke."))
    k.carried()
    for view in ("e","f","p"):
        k.lead(("apple",),view,.07)
    k.finish()
    story = text("A cross-legged picnicker raises a scarlet apple over a broad gingham rug.","Auf einer breiten Picknickdecke hebt die Figur im Schneidersitz einen roten Apfel.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
