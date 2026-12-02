"""🎨 A barefoot beach defender peers from under a floppy mango visor."""
import sys
from objects_board import Board, cos, sin, pi


def build(scale):
    k = Board("👤️humans/beach-volleyball-player", scale)
    box, bead, bar, pick = k.box, k.bead, k.bar, k.pick
    bead("beach-shorts","pelvis","cherry","shorts-fabric",(-.008,.042,0),(.143,.15,.182))
    bead("waist","torso","sky","jersey",(.0,.225,0),(.149,.15,.163))
    bead("tank-top","chest","sky","jersey",(.005,.46,0),(.159,.196,.194))
    bead("collar","neck","cream","skin",(-.029,.674,0),(.057,.081,.063))
    bead("smiling-head","head","cream","skin",(-.027,.78,0),(pick(.136,.138,.143,.147),.143,pick(.116,.124,.130,.138)))
    bead("curls","head","shade","hair",(-.056,.86,0),(.122,.065,.13))
    bead("visor-band","head","sunflower","visor-fabric",(-.007,.851,0),(.134,.044,.139))
    bead("mango-bill","head","sunflower","visor-fabric",(.106,.836,0),(.088,.032,.123))
    bead("nose","head","cherry","skin",(.098,.775,0),(pick(.055,.058,.063,.071),.053,.052))
    for sign,side in ((1,"l"),(-1,"r")):
        if scale<500:
            bead("eye-"+side,"head","ink","lens",(.086,.812,.062*sign),(.027,.030,.023))
        z=.183*sign
        bar("arm-"+side,"upper-arm-"+side,"ink","skin",(0,.531,z),(.009,.216,z),pick(.043,.046,.054,.062))
        bar("forearm-"+side,"forearm-"+side,"ink","skin",(.009,.214,z),(.016,-.072,z),pick(.039,.042,.049,.057))
        bead("palm-"+side,"hand-"+side,"cream","skin",(.007,-.131,z),(.062,.083,.051))
        for label,local,width in (("index",(.034,0,.029),.012),("middle",(.035,0,.007),.013),("fingers",(.033,0,-.015),.021)):
            b=label+"-"+side
            if scale==50 or label=="fingers":
                bead(label+side,b,"cream","skin",k.world(b,local),(width if scale==50 else .043,.037 if scale==50 else .052,.027 if scale==50 else .039))
        if scale<=100:
            bead("bracelet"+side,"forearm-"+side,"grass","jersey",(.005,-.033,z),(.051,.037,.048))
        z=.094*sign
        bead("trunk-cuff"+side,"thigh-"+side,"cherry","shorts-fabric",(.001,-.07,z),(.103,.133,.097))
        bar("leg-"+side,"thigh-"+side,"ink","skin",(.004,-.11,z),(.001,-.459,z),pick(.059,.061,.071,.089))
        bar("calf-"+side,"shank-"+side,"ink","skin",(.001,-.466,z),(.002,-.923,z),pick(.046,.049,.057,.068))
        bead("bare-heel-"+side,"foot-"+side,"cream","skin",(.027,-.951,z),(.113,.053,pick(.058,.062,.066,.071)))
        bead("bare-toes-"+side,"toe-"+side,"cream","skin",(.157,-.964,z),(.084,.040,.066))
    if scale<=100:
        bead("beach-badge","chest","sunflower","jersey",(.146,.488,.060),(.019,.046,.044))
    k.publish("A barefoot beach defender peers from under a floppy mango visor", "Ein barfüßiger Beachspieler schaut unter einem weichen Mangoschirm hervor", [["Split signalling fingers, eye dots and visor bill","Geteilte Signalfinger, Punktaugen und Schirm"],["Hands group into mitts under the broad visor","Fäustlinge unter dem breiten Schirm"],["Three island colours and heavier hose limbs","Drei Inselfarben und dickere Schlaucharme"],["One mango bill and big sandy feet","Ein Mangoschirm und dicke Sandfüße"]])


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
