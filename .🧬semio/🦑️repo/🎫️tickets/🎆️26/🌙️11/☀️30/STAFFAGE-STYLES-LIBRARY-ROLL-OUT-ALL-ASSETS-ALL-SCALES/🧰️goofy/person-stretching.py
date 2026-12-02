"""🎨 A stretching runner with yellow trainers and striped track pants."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/person-stretching", scale, pen=.04 if scale == 500 else None)
    index = (50, 100, 200, 500).index(scale)
    def pick(*values):
        return values[index]
    bead, ring, local, hose = k.bead, k.egg, k.own_bead, k.noodle
    for side,sign in (("l",1),("r",-1)):
        z=.085*sign
        leg="thigh-"+side
        shin="shank-"+side
        hose("track-thigh-"+side,leg,"shade","track-jersey",0,.409,pick(.054,.057,.063,.071))
        hose("track-calf-"+side,shin,"shade","track-jersey",0,.399,pick(.04,.043,.049,.057))
        hose("upper-arm-"+side,"arm-"+side,"ink","training-fleece",0,.313,pick(.03,.033,.039,.045))
        hose("forearm-"+side,"forearm-"+side,"ink","skin",0,.245,pick(.026,.029,.035,.041))
        bead("trainer-"+side,"foot-"+side,"sunflower","running-shoe",(.004,.072,z),(.105,.072,.077))
        bead("toe-"+side,"toe-"+side,"sunflower","running-shoe",(.149,.051,z),(.095,.051,.081))
        local("hand-"+side,"hand-"+side,"cream","skin",(.066,-.002,0),(.078,.057,.043))
        if scale<=200:
            k.own_rope("stripe-"+side,leg,"cream","track-jersey",(.029,0,.048*sign),(.372,0,.043*sign),pick(.012,.017,.024,.024))
            bead("eye-"+side,"head","ink","skin",(.148,1.523,.073*sign),(.017,.035,.025))
        if scale<=100:
            local("thumb-"+side,"thumb-proximal-"+side,"cream","skin",(.021,0,0),(.041,.025,.025))
            local("trainer-heel-tab-"+side,"foot-"+side,"cherry","running-shoe",(-.078,.025,0),(.029,.044,.036))
        if scale==50:
            for digit,span in (("index",.037),("middle",.041),("little",.033)):
                b=digit+"-proximal-"+side
                hose("finger-"+digit+"-"+side,b,"cream","skin",0,span,.021)
            local("wristband-"+side,"forearm-"+side,"cherry","training-fleece",(.209,0,0),(.025,.038,.039))
    bead("waist","pelvis","shade","track-jersey",(-.006,.874,0),(.139,.134,.159))
    bead("top","torso","sky","training-fleece",(-.035,1.158,0),(.14,.258,.169))
    bead("shoulders","torso","sky","training-fleece",(-.03,1.333,0),(.125,.095,.193))
    bead("head","head","cream","skin",(.003,1.501,0),(.159,.19,.179))
    bead("hair-cap","head","shade","hair",(-.022,1.641,0),(.159,.078,.176))
    bead("bun","head","shade","hair",(-.14,1.682,0),(.072,.067,.077))
    bead("nose","head","cherry","skin",(.162,1.482,0),(.046,.044,.049))
    if scale<=100:
        bead("hood","torso","sky","training-fleece",(-.119,1.343,0),(.078,.068,.122))
        bead("sweatband","head","cherry","training-fleece",(.002,1.611,0),(.168,.026,.182))
    if scale==50:
        k.rope("zip","torso","cream","training-fleece",(.1,1.194,0),(.077,1.344,0),.012)
        for i,z in enumerate((-.051,.051)):
            bead("cheek-"+str(i),"head","cherry","skin",(.137,1.474,z),(.016,.017,.019))
    k.carried()
    k.finish()
    story = text("A stretching runner with yellow trainers and striped track pants.","Eine sich dehnende Läuferin mit gelben Schuhen und gestreifter Trainingshose.")
    decisions = dict(essence=story, proportions=text("A low blue top and a short hair bun follow the side bend.","Ein blauer Trainingspulli und ein kurzer Haarknoten folgen der Seitbeuge."), simplified=pick(text("Stripes, wristbands, heel tabs and articulated finger tips.","Streifen, Schweißbänder, Fersenschlaufen und bewegliche Fingerspitzen."),text("Cream stripes make the folded thigh readable.","Helle Streifen verdeutlichen den gebeugten Oberschenkel."),text("Striped thighs and two yellow shoes.","Gestreifte Oberschenkel und zwei gelbe Schuhe."),text("The raised leg and held ankle remain distinct.","Angehobenes Bein und gehaltener Knöchel bleiben unterscheidbar.")), omitted=text("Fabric grain and stitching.", "Gewebestruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
