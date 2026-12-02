"""🎨 A swing-gait walker with a green orthopaedic boot and blue forearm crutches."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/person-on-crutches", scale, pen=.04 if scale == 500 else None)
    index = (50, 100, 200, 500).index(scale)
    def pick(*values):
        return values[index]
    bead, ring, local, hose = k.bead, k.egg, k.own_bead, k.noodle
    for side,sign in (("l",1),("r",-1)):
        upper="arm-"+side
        hose("shoulder-"+side,upper,"ink","fleece-hoodie",0,.336,pick(.031,.033,.039,.047))
        hose("elbow-"+side,"forearm-"+side,"ink","fleece-hoodie",0,.264,pick(.027,.029,.034,.042))
        local("grip-hand-"+side,"hand-"+side,"cream","skin-light",(.056,0,0),(.077,.059,.053))
        hose("leg-"+side,"thigh-"+side,"ink","skin-light",0,.443,pick(.032,.035,.041,.048))
        hose("calf-"+side,"shank-"+side,"ink","skin-light",0,.438,pick(.03,.033,.039,.046))
        local("short-leg-"+side,"thigh-"+side,"cherry","polyester-short",(.066,0,0),(.128,.103,.101))
        crutch="crutch-"+side
        hose("upright-"+side,crutch,"sky","alu-anodised",-.164,.841,pick(.017,.021,.027,.035))
        local("tip-"+side,crutch,"shade","rubber-black",(.851,0,0),(.049,.04,.043))
        k.own_rope("handle-"+side,crutch,"sunflower","rubber-black",(.006,-.025,0),(-.012,.094,0),pick(.026,.029,.033,.04))
        local("cuff-"+side,crutch,"sky","cuff-polymer",(-.192,0,0),(.062,.066,.059))
        if scale<=100:
            local("tube-stop-"+side,crutch,"shade","cuff-polymer",(.382,0,0),(.026,.028,.029))
            local("thumb-"+side,"thumb-proximal-"+side,"cream","skin-light",(.027,0,0),(.047,.028,.029))
        if scale==50:
            local("detent-"+side,crutch,"cream","detent-stainless",(.428,0,sign*.022),(.016,.016,.015))
            for digit,length in (("index",.043),("middle",.048),("little",.035)):
                b=digit+"-proximal-"+side
                hose("finger-"+digit+"-"+side,b,"cream","skin-light",0,length,.023)
        if scale<=200:
            bead("eye-"+side,"head","ink","skin-light",(.158,1.617,sign*.078),(.021,.034,.026))
    local("trainer","foot-r","sunflower","sneaker-mesh",(.024,.012,0),(.104,.066,.081))
    local("trainer-toe","toe-r","sunflower","sneaker-mesh",(.017,.058,0),(.101,.058,.081))
    local("shell","shank-l","grass","boot-shell",(.338,0,0),(.153,.078,.079))
    local("boot","foot-l","grass","boot-shell",(.039,.015,0),(.122,.091,.092))
    local("rocker","toe-l","shade","boot-shell",(.026,.044,0),(.115,.05,.09))
    if scale<=100:
        for i,a in enumerate((.279,.376)):
            local("boot-strap-"+str(i),"shank-l","shade","boot-shell",(a,0,0),(.027,.084,.085))
    bead("shorts","pelvis","cherry","polyester-short",(-.013,.938,0),(.143,.133,.178))
    rows=pick([(.992,-.01,.108,.142),(1.016,-.016,.138,.166),(1.077,-.019,.156,.18),(1.18,-.021,.151,.184),(1.285,-.029,.146,.173),(1.413,-.019,.135,.153),(1.496,-.009,.105,.133)],[(.992,-.012,.114,.145),(1.036,-.018,.149,.174),(1.138,-.023,.155,.184),(1.316,-.026,.144,.171),(1.49,-.011,.108,.139)],[(.99,-.015,.116,.15),(1.073,-.018,.157,.181),(1.284,-.025,.148,.176),(1.49,-.011,.112,.14)],[(.99,-.016,.121,.155),(1.114,-.021,.16,.188),(1.481,-.014,.117,.146)])
    ring("hoodie","torso","sky","fleece-hoodie","y",rows)
    bead("head","head","cream","skin-light",(-.002,1.59,0),(.174,.212,.192))
    bead("hair","head","shade","hair-dark",(-.018,1.741,0),(.173,.084,.192))
    bead("nose","head","cherry","skin-light",(.173,1.574,0),(.046,.047,.05))
    if scale<=100:
        bead("hood","torso","sky","fleece-hoodie",(-.11,1.432,0),(.091,.095,.15))
    if scale==50:
        bead("pocket","torso","sky","fleece-hoodie",(.124,1.104,0),(.035,.076,.112))
        for side,sign in (("l",1),("r",-1)):
            k.rope("drawcord-"+side,"torso","cream","fleece-hoodie",(.083,1.436,.039*sign),(.105,1.348,.058*sign),.013)
    k.carried()
    k.finish()
    story = text("A swing-gait walker with a green orthopaedic boot and blue forearm crutches.","Ein Gehstützennutzer mit grünem Orthesenschuh und blauen Unterarmstützen.")
    decisions = dict(essence=story, proportions=text("A broad hoodie balances the low shorts and the suspended rocker boot.","Ein breiter Kapuzenpulli balanciert Shorts und angehobene Abrollsohle."), simplified=pick(text("Boot straps, crutch buttons, fingers and drawcords.","Schuhriemen, Stützenknöpfe, Finger und Kordeln."),text("The boot has two straps and each crutch a tube stop.","Zwei Riemen am Schuh und ein Rohranschlag an jeder Stütze."),text("Round cuffs, yellow grips and rubber tips.","Runde Manschetten, gelbe Griffe und Gummifüße."),text("A green boot and two thick blue uprights.","Ein grüner Schuh und zwei kräftige blaue Stützen.")), omitted=text("Fabric grain and stitching.", "Gewebestruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
