"""🎨 A bright yellow sweatshirt faces a blue display at a green standing desk."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/standing-desk-worker", scale, pen=.04 if scale == 500 else None)
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod = k.own_bead, k.noodle, k.own_rope
    b("jeans-seat","pelvis","sky","denim",(-.027,0,0),(.149,.135,.159))
    b("fleece","lumbar","sunflower","fleece-sweatshirt",(.139,.005,0),(.224,.143,.163))
    b("shoulders","torso","sunflower","fleece-sweatshirt",(.139,-.004,0),(.197,.137,.171))
    b("chin","head","cream","skin",(-.036,-.006,0),(.165,.143,.156))
    b("floppy-fringe","head","shade","hair",(.081,-.019,0),(.089,.146,.159))
    b("nose","head","cherry","skin",(-.042,-.149,0),(.046,.05,.052))
    for side,sgn in (("l",1),("r",-1)):
        h("denim-leg-"+side,"thigh-"+side,"ink","denim",0,.43,pick(.04,.044,.05,.058))
        h("ankle-"+side,"shank-"+side,"ink","denim",0,.42,pick(.03,.033,.039,.045))
        b("heel-"+side,"foot-"+side,"grass","canvas-sneaker",(.021,.005,0),(.093,.053,.065))
        b("toe-"+side,"toe-"+side,"grass","canvas-sneaker",(.011,.042,0),(.083,.043,.068))
        h("yellow-arm-"+side,"arm-"+side,"sunflower","fleece-sweatshirt",0,.326,pick(.038,.041,.046,.054))
        h("cuff-line-"+side,"forearm-"+side,"ink","fleece-sweatshirt",0,.257,pick(.026,.029,.035,.041))
        b("typing-hand-"+side,"hand-"+side,"cream","skin",(.057,.007,0),(.077,.044,.049))
        if scale<=200:
            b("eye-"+side,"head","ink","skin",(-.009,-.133,.059*sgn),(.026,.018,.022))
        if scale<=100:
            b("sweat-cuff-"+side,"forearm-"+side,"sunflower","fleece-sweatshirt",(.225,0,0),(.032,.039,.043))
        b("standing-foot-"+side,"desk","shade","steel-powder",(.56,.024,.591*sgn),(.319,.024,.049))
        rod("power-post-"+side,"desk","shade","steel-powder",(.561,.053,.591*sgn),(.56,.946,.591*sgn),pick(.036,.039,.043,.048))
        if scale<=200:
            b("lift-head-"+side,"desk","sky","drive-housing",(.56,.935,.591*sgn),(.064,.062,.059))
    k.own("worktop","desk","grass","desk-laminate",[(.203,.995,.012,.627),(.238,.995,.016,.693),(.871,.995,.016,.693),(.919,.995,.012,.633)],exponent=4)
    k.own("notebook","laptop","shade","laptop-aluminium",[(0,.009,.009,.158),(.028,.009,.009,.18),(.237,.009,.009,.173)],exponent=4)
    k.own("display","screen","sky","display-glass",[(.002,0,.013,.157),(.018,0,.013,.18),(.214,0,.013,.18),(.24,0,.012,.152)],exponent=4)
    if scale<=100:
        rod("window-bar","screen","cream","display-glass",(.207,.016,-.14),(.207,.016,.13),.008)
        b("trackpad","laptop","sky","laptop-aluminium",(.059,.021,0),(.027,.005,.046))
    if scale==50:
        for i,u in enumerate((.107,.137,.168,.199)):
            rod("key-row-"+str(i),"laptop","cream","laptop-aluminium",(u,.019,-.128),(u,.019,.128),.005)
    details=pick(text("Keyboard rows, trackpad and telescoping desk heads.","Tastenreihen, Trackpad und Hubköpfe."),text("Display bar and trackpad.","Bildschirmleiste und Trackpad."),text("Separate blue lift heads and screen.","Getrennte blaue Hubköpfe und Bildschirm."),text("Wide green worktop on two steel feet.","Breite grüne Tischplatte auf zwei Stahlfüßen."))
    k.carried()
    k.finish()
    story = text("A bright yellow sweatshirt faces a blue display at a green standing desk.","Eine Figur im gelben Sweatshirt blickt am grünen Stehpult auf einen blauen Bildschirm.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
