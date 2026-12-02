"""🎨 A yellow-jumpered sweeper steers a broad cherry brush."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/person-sweeping", scale, pen=.04 if scale == 500 else None)
    index = (50, 100, 200, 500).index(scale)
    def pick(*values):
        return values[index]
    bead, ring, local, hose = k.bead, k.egg, k.own_bead, k.noodle
    broom="broom"
    hose("shaft",broom,"shade","beech-handle",-.39,1.043,pick(.018,.021,.027,.035))
    local("end-plug",broom,"cherry","pp-cap",(-.384,0,0),(.043,.029,.03))
    head="broom-head"
    local("brush-block",head,"sunflower","beech-block",(.029,0,0),(.042,.063,.218))
    k.own_rope("bristle-row",head,"cherry","pp-bristle",(.079,0,-.157),(.079,0,.157),.031)
    if scale<=200:
        groups=pick((-.181,-.126,-.069,-.01,.052,.11,.177),(-.176,-.089,0,.089,.176),(-.163,0,.163),())
        for i,z in enumerate(groups):
            k.own_rope("tuft-"+str(i),head,"cherry","pp-bristle",(.043,0,z),(.089,0,z*1.07),.021)
    if scale<=100:
        local("socket",broom,"grass","pp-cap",(1.008,0,0),(.056,.035,.038))
    for side,sign in (("l",1),("r",-1)):
        z=.085*sign
        hose("jean-"+side,"thigh-"+side,"ink","denim",0,.412,pick(.036,.039,.043,.05))
        hose("leg-"+side,"shank-"+side,"ink","denim",0,.404,pick(.031,.033,.039,.046))
        hose("arm-"+side,"arm-"+side,"ink","fleece-sweatshirt",0,.314,pick(.03,.033,.038,.046))
        hose("elbow-"+side,"forearm-"+side,"ink","fleece-sweatshirt",0,.245,pick(.026,.029,.034,.041))
        bead("shoe-"+side,"foot-"+side,"cherry","canvas-sneaker",(.006,.068,z),(.107,.068,.074))
        bead("toe-"+side,"toe-"+side,"cherry","canvas-sneaker",(.151,.049,z),(.092,.049,.079))
        local("grip-"+side,"hand-"+side,"cream","skin",(.057,.004,0),(.07,.052,.05))
        if scale<=100:
            local("thumb-"+side,"thumb-proximal-"+side,"cream","skin",(.027,0,0),(.041,.024,.026))
            local("rolled-cuff-"+side,"forearm-"+side,"sunflower","fleece-sweatshirt",(.223,0,0),(.031,.043,.044))
        if scale==50:
            for digit,span in (("index",.035),("middle",.04),("little",.031)):
                b=digit+"-proximal-"+side
                hose("finger-"+digit+"-"+side,b,"cream","skin",0,span,.021)
        if scale<=200:
            bead("eye-"+side,"head","ink","skin",(.148,1.515,sign*.074),(.02,.031,.023))
    bead("jeans","pelvis","sky","denim",(-.016,.845,0),(.14,.156,.162))
    rows=pick([(.936,-.028,.105,.127),(.959,-.026,.144,.157),(1.021,-.021,.151,.172),(1.106,-.028,.147,.179),(1.218,-.044,.134,.162),(1.31,-.049,.129,.15),(1.389,-.036,.106,.123)],[(.938,-.026,.113,.132),(.981,-.023,.149,.166),(1.094,-.028,.151,.18),(1.252,-.045,.136,.159),(1.391,-.034,.106,.124)],[(.939,-.025,.116,.135),(1.009,-.024,.152,.172),(1.209,-.04,.141,.161),(1.391,-.035,.112,.129)],[(.94,-.024,.12,.143),(1.073,-.03,.155,.179),(1.391,-.032,.118,.139)])
    ring("jumper","lumbar","sunflower","fleece-sweatshirt","y",rows)
    bead("face","head","cream","skin",(.001,1.49,0),(.161,.184,.18))
    bead("crop","head","shade","hair",(-.029,1.622,0),(.16,.085,.179))
    bead("nose","head","cherry","skin",(.161,1.471,0),(.051,.046,.054))
    if scale<=100:
        bead("forelock","head","shade","hair",(.089,1.603,.078),(.091,.059,.074))
    if scale==50:
        bead("elbow-patch","forearm-l","shade","fleece-sweatshirt",(-.028,1.069,.177),(.046,.066,.027))
    k.carried()
    k.finish()
    story = text("A yellow-jumpered sweeper steers a broad cherry brush.","Eine Figur im gelben Pulli schiebt einen breiten kirschroten Besen.")
    decisions = dict(essence=story, proportions=text("A broad brush block sits squarely under the long cocoa handle.","Ein breiter Besenriegel sitzt unter dem langen kakaobraunen Stiel."), simplified=pick(text("Seven separate tufts, a green socket and rolled cuffs.","Sieben einzelne Büschel, eine grüne Tülle und aufgekrempelte Bündchen."),text("Five tufts beneath one broad block.","Fünf Büschel unter einem breiten Riegel."),text("Three large tufts and a red cap.","Drei große Büschel und eine rote Kappe."),text("One bristle bar spans the brush.","Ein Borstenbalken überspannt den Besen.")), omitted=text("Fabric grain and stitching.", "Gewebestruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
