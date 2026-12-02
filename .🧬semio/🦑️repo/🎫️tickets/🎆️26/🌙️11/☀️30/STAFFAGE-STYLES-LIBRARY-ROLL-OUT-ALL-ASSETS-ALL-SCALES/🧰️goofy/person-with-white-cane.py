"""🎨 A blue-denim walker sweeps a long white roller cane ahead."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/person-with-white-cane", scale, pen=.04 if scale == 500 else None)
    index = (50, 100, 200, 500).index(scale)
    def pick(*values):
        return values[index]
    bead, ring, local, hose = k.bead, k.egg, k.own_bead, k.noodle
    for side,sign in (("l",1),("r",-1)):
        z=.085*sign
        hose("thigh-"+side,"thigh-"+side,"ink","denim-jeans",.005,.412,pick(.035,.037,.042,.049))
        hose("shin-"+side,"shank-"+side,"ink","denim-jeans",0,.413,pick(.029,.031,.038,.045))
        hose("sleeve-"+side,"arm-"+side,"ink","denim-jacket",0,.311,pick(.029,.032,.038,.045))
        hose("forearm-"+side,"forearm-"+side,"ink","denim-jacket",0,.244,pick(.026,.029,.035,.041))
        bead("boot-"+side,"foot-"+side,"cherry","leather-boot",(.009,.083,z),(.105,.083,.073))
        bead("toe-"+side,"toe-"+side,"cherry","leather-boot",(.141,.053,z),(.089,.053,.079))
        local("palm-"+side,"hand-"+side,"cream","skin-medium",(.059,.003,0),(.077,.058,.046))
        bead("dark-glass-"+side,"head","ink","sunglass-polymer",(.145,1.505,sign*.066),(.029,.045,.059))
        if scale<=100:
            k.own_rope("thumb-"+side,"hand-"+side,"cream","skin-medium",(.026,.037,0),(.064,.087,0),.026)
    k.own_rope("guide-finger","hand-r","cream","skin-medium",(.096,.008,.027),(.167,.001,.031),pick(.02,.023,.027,.031))
    bead("jeans","pelvis","sky","denim-jeans",(-.016,.86,0),(.136,.161,.161))
    rows=pick([(.945,-.018,.116,.13),(.967,-.024,.144,.158),(1.028,-.028,.154,.172),(1.122,-.031,.15,.17),(1.225,-.033,.135,.158),(1.324,-.03,.12,.143),(1.398,-.021,.096,.117)],[(.944,-.017,.12,.133),(.984,-.026,.15,.163),(1.109,-.032,.152,.173),(1.251,-.032,.135,.155),(1.399,-.019,.096,.121)],[(.939,-.019,.125,.14),(1.021,-.029,.155,.171),(1.19,-.034,.145,.165),(1.399,-.018,.1,.124)],[(.941,-.019,.128,.143),(1.073,-.03,.158,.178),(1.397,-.019,.107,.131)])
    ring("jacket","torso","sky","denim-jacket","y",rows)
    bead("head","head","cream","skin-medium",(.002,1.484,0),(.161,.191,.178))
    bead("fringe","head","shade","hair-brown",(-.022,1.622,0),(.161,.086,.18))
    bead("chignon","head","shade","hair-brown",(-.145,1.597,0),(.068,.078,.073))
    bead("nose","head","cherry","skin-medium",(.167,1.471,0),(.048,.044,.052))
    k.rope("bridge","head","ink","sunglass-polymer",(.15,1.516,-.048),(.15,1.516,.048),pick(.013,.016,.019,.022))
    bead("bag","pelvis","sunflower","bag-leather",(-.042,.903,-.171),(.094,.119,.06))
    cane="cane"
    hose("shaft",cane,"cream","cane-alu-white",.035,1.134,pick(.022,.035,.073,.042))
    hose("grip",cane,"shade","grip-eva",-.064,.101,pick(.026,.03,.035,.039))
    hose("tip-band",cane,"cherry","cane-alu-white",1.109,1.18,pick(.018,.022,.028,.034))
    local("roller",cane,"cream","nylon-roller",(1.181,0,0),(.035,.032,.035))
    if scale<=100:
        k.own_rope("wrist-loop",cane,"shade","grip-eva",(-.045,0,0),(-.084,-.038,0),.014)
        k.rope("bag-strap","torso","shade","bag-leather",(.025,1.354,-.116),(-.032,1.02,-.159),.017)
    if scale==50:
        for i,y in enumerate((1.039,1.16,1.271)):
            bead("snap-"+str(i),"torso","cream","denim-jacket",(.117,y,0),(.022,.02,.02))
        for i,a in enumerate((.387,.753)):
            local("joint-"+str(i),cane,"shade","cane-alu-white",(a,0,0),(.021,.021,.022))
    k.carried()
    k.finish()
    story = text("A blue-denim walker sweeps a long white roller cane ahead.","Eine Figur in blauem Denim führt einen langen weißen Rollstock vor sich.")
    decisions = dict(essence=story, proportions=text("A red band near the roller and dark grip anchor the pale cane.","Ein roter Ring am Rollende und ein dunkler Griff begrenzen den hellen Stock."), simplified=pick(text("Cane joints, wrist loop, glasses and crossbody bag.","Stockgelenke, Handschlaufe, Brille und Umhängetasche."),text("Separate roller, tip band and dark grip.","Getrennte Rolle, Spitzenband und dunkler Griff."),text("The guide finger points down the white shaft.","Der Zeigefinger weist am weißen Schaft entlang."),text("A bright shaft with a rounded tip leads the figure.","Ein heller Schaft mit runder Spitze führt die Figur.")), omitted=text("Fabric grain and stitching.", "Gewebestruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
