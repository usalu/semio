"""🎨 A striped indoor blocker crouches on cherry knee buns and blue shoes."""
import sys
from objects_board import Board, cos, sin, pi


def build(scale):
    k = Board("👤️humans/volleyball-player", scale)
    box, bead, bar, pick = k.box, k.bead, k.bar, k.pick
    bead("shorts","pelvis","shade","cotton-clothing",(-.008,.044,0),(.146,.155,.184))
    bead("belly","torso","grass","jersey",(.010,.238,0),(.161,.157,.181))
    bead("jumper","chest","grass","jersey",(.012,.471,0),(.164,.201,.205))
    bead("neck","neck","cream","skin",(-.025,.677,0),(.063,.085,.066))
    bead("face","head","cream","skin",(-.025,.793,0),(pick(.128,.134,.139,.142),.140,pick(.116,.122,.129,.135)))
    bead("forelock","head","shade","hair",(-.046,.874,0),(.129,.067,.129))
    bead("upturned-nose","head","cherry","skin",(.098,.776,0),(.054,.050,.054))
    for i,y in enumerate((.429,.516,.577)[:pick(3,2,1,0)]):
        bead("jersey-dash"+str(i),"chest","cream","jersey",(.144,y,0),(.034,.024,.115))
    for sign,side in ((1,"l"),(-1,"r")):
        if scale<=200:
            bead("eye"+side,"head","ink","skin",(.086,.815,sign*.057),(.026,.028,.022))
        z=sign*.185
        bead("sleeve"+side,"upper-arm-"+side,"grass","jersey",(0,.492,z),(.077,.095,.073))
        bar("upper-arm"+side,"upper-arm-"+side,"ink","skin",(0,.49,z),(.004,.209,z),pick(.043,.047,.054,.063))
        bar("lower-arm"+side,"forearm-"+side,"ink","skin",(.004,.213,z),(.008,-.069,z),pick(.04,.044,.050,.059))
        bead("glove"+side,"hand-"+side,"cream","skin",(.009,-.14,z),(.054,.077,.055))
        bead("receiving-fingers"+side,"fingers-"+side,"cream","skin",k.world("fingers-"+side,(.035,0,0)),(.043,.051,.041))
        if scale==50:
            bead("thumb"+side,"hand-"+side,"cream","skin",(.053,-.129,z-sign*.015),(.025,.037,.022))
        z=sign*.095
        bead("short"+side,"thigh-"+side,"shade","nylon-clothing",(.004,-.076,z),(.107,.137,.098))
        bar("thigh"+side,"thigh-"+side,"ink","skin",(.004,-.126,z),(.004,-.459,z),pick(.063,.064,.073,.087))
        bar("shin"+side,"shank-"+side,"ink","skin",(0,-.478,z),(0,-.923,z),pick(.049,.052,.059,.072))
        bead("knee-bun"+side,"shank-"+side,"cherry","pad-foam",(.031,-.488,z),(.090,.088,.084))
        bead("blue-shoe"+side,"foot-"+side,"sky","leather-shoe",(.036,-.951,z),(.125,.064,.074))
        bead("toe-cap"+side,"toe-"+side,"cream","leather-shoe",(.166,-.962,z),(.081,.053,.077))
    k.publish("A striped indoor blocker crouches on cherry knee buns and blue shoes", "Ein gestreifter Hallenblocker federt auf kirschroten Kniekissen und blauen Schuhen", [["Jersey bands, knee buns, separate thumbs and hair tuft","Trikotstreifen, Kniekissen, Daumen und Haartolle"],["Two jersey bands and big receiving mitts","Zwei Trikotstreifen und große Fanghände"],["One broad stripe, hose arms and plump shoes","Ein breiter Streifen, Schlaucharme und dicke Schuhe"],["A grass-green jumper above cherry knees","Ein grasgrünes Trikot über kirschroten Knien"]])


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
