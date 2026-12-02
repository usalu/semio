"""🎨 A blue-jacketed walker and a gold Labrador share a cherry harness handle."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/person-with-guide-dog", scale, pen=.04 if scale == 500 else None)
    index = (50, 100, 200, 500).index(scale)
    def pick(*values):
        return values[index]
    bead, ring, local, hose = k.bead, k.egg, k.own_bead, k.noodle
    for side,sign in (("l",1),("r",-1)):
        z=.085*sign
        hose("jean-"+side,"thigh-"+side,"ink","denim-jeans",0,.411,pick(.034,.036,.042,.05))
        hose("shin-"+side,"shank-"+side,"ink","denim-jeans",0,.412,pick(.029,.032,.038,.045))
        hose("arm-"+side,"arm-"+side,"ink","denim-jacket",0,.312,pick(.03,.033,.039,.045))
        hose("forearm-"+side,"forearm-"+side,"ink","denim-jacket",0,.244,pick(.027,.03,.035,.041))
        bead("boot-"+side,"foot-"+side,"shade","leather-boot",(.005,.084,z),(.11,.084,.079))
        bead("toe-"+side,"toe-"+side,"shade","leather-boot",(.147,.055,z),(.094,.055,.084))
        local("hand-"+side,"hand-"+side,"cream","skin-medium",(.065,0,0),(.081,.054,.047))
        bead("lens-"+side,"head","ink","sunglass-polymer",(.145,1.501,sign*.074),(.027,.047,.063))
        if scale<=100:
            k.own_rope("thumb-"+side,"hand-"+side,"cream","skin-medium",(.027,.035,0),(.068,.086,0),.026)
            bead("cuff-"+side,"forearm-"+side,"sky","denim-jacket",(0,.888,sign*.165),(.043,.034,.044))
    bead("jeans","pelvis","grass","denim-jeans",(-.016,.86,0),(.139,.17,.164))
    bead("denim","torso","sky","denim-jacket",(-.028,1.168,0),(.151,.244,.173))
    bead("face","head","cream","skin-medium",(.001,1.486,0),(.161,.193,.18))
    bead("bob","head","shade","hair-brown",(-.033,1.608,0),(.162,.099,.18))
    bead("nose","head","cherry","skin-medium",(.162,1.471,0),(.047,.046,.054))
    if scale<=100:
        k.rope("bridge","head","ink","sunglass-polymer",(.155,1.513,-.043),(.155,1.513,.043),.016)
        bead("satchel","pelvis","shade","bag-leather",(-.032,.929,-.167),(.102,.128,.057))
    if scale==50:
        for i,y in enumerate((1.054,1.169,1.281)):
            bead("brass-"+str(i),"torso","sunflower","denim-jacket",(.117,y,0),(.017,.018,.021))
    local("haunch","dog-pelvis","sunflower","dog-short-fur",(.016,.006,0),(.159,.153,.144))
    local("belly","dog-lumbar","sunflower","dog-short-fur",(.116,-.021,0),(.196,.13,.128))
    local("chest","dog-thorax","sunflower","dog-short-fur",(.09,-.015,0),(.189,.16,.148))
    local("ruff","dog-neck","sunflower","dog-short-fur",(.091,.003,0),(.146,.107,.116))
    local("skull","dog-head","sunflower","dog-short-fur",(.045,.037,0),(.151,.139,.149))
    local("muzzle","dog-head","cream","dog-short-fur",(.177,.004,0),(.114,.077,.09))
    local("snout","dog-head","ink","dog-bare-skin",(.271,.017,0),(.043,.043,.053))
    local("jaw","dog-jaw","shade","dog-bare-skin",(.129,-.01,0),(.113,.041,.067))
    for label,sign in (("n",-1),("f",1)):
        ear="dog-ear-"+label
        local("ear-"+label,ear,"shade","dog-short-fur",(.064,-.003,.024*sign),(.109,.058,.043))
        if scale<=200:
            local("dog-eye-"+label,"dog-head","ink","dog-cornea",(.116,.08,sign*.103),(.025,.027,.022))
    for i,span in enumerate((.13,.119,.105),1):
        bone="dog-tail-"+str(i)
        hose("wag-"+str(i),bone,"sunflower","dog-short-fur",0,span,pick(.034,.037,.041,.047)*(1.12-.12*i))
    for leg in ("fn","ff","hn","hf"):
        front=leg.startswith("f")
        parts=(("humerus",.181),("forearm",.18),("metacarpus",.069)) if front else (("thigh",.198),("shank",.203),("metatarsus",.118))
        for joint,span in parts:
            bone="dog-"+joint+"-"+leg
            hose(joint+"-"+leg,bone,"ink","dog-short-fur",0,span,pick(.023,.026,.031,.036))
        local("paw-"+leg,"dog-paw-"+leg,"sunflower","dog-short-fur",(.026,.018 if front else .0199,0),(.057,.041,.043))
    harness="dog-harness-handle"
    for side,sign in (("near",-1),("far",1)):
        k.own_rope("rail-"+side,harness,"cherry","harness-leather",(.003,0,sign*.092),(.358,0,sign*.037),pick(.014,.019,.024,.031))
    k.own_rope("crossgrip",harness,"shade","harness-leather",(.356,0,-.045),(.356,0,.045),.024)
    local("harness-band","dog-thorax","cherry","harness-leather",(.065,-.013,0),(.058,.17,.155))
    if scale<=100:
        local("tongue","dog-jaw","cherry","dog-tongue-mucosa",(.173,-.045,0),(.052,.031,.042))
        local("crest","dog-thorax","cream","harness-leather",(.069,.14,0),(.05,.022,.069))
    if scale==50:
        for leg in ("fn","ff","hn","hf"):
            for i,zp in enumerate((-.02,.02)):
                local("toe-"+leg+"-"+str(i),"dog-paw-"+leg,"shade","dog-claw-horn",(.068,.015,zp),(.016,.012,.013))
    k.carried()
    k.finish()
    story = text("A blue-jacketed walker and a gold Labrador share a cherry harness handle.","Eine Figur in blauer Jacke und ein goldener Labrador halten über einen kirschroten Führbügel Kontakt.")
    decisions = dict(essence=story, proportions=text("Floppy ears and a cream muzzle project beyond the dog’s broad harness.","Hängeohren und helle Schnauze ragen vor dem breiten Führgeschirr hervor."), simplified=pick(text("Four articulated legs, swinging tail links, eyes, claws and tongue.","Vier bewegliche Beine, schwingende Schwanzglieder, Augen, Krallen und Zunge."),text("Cream muzzle and tongue distinguish the Labrador.","Helle Schnauze und Zunge kennzeichnen den Labrador."),text("Eyes, muzzle, ears and harness carry the profile.","Augen, Schnauze, Ohren und Geschirr prägen das Profil."),text("The dog retains all four moving paws and its guide handle.","Alle vier beweglichen Pfoten und der Führbügel bleiben.")), omitted=text("Fabric grain and stitching.", "Gewebestruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
