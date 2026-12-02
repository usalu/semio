"""🎨 A sunbather in a red suit stretches across a broad striped towel."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/sunbather-on-towel", scale, pen={500:.04}.get(scale))
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    loft("beach-towel","towel","sky","cotton-terry",[(0,.009,.009,.386),(.053,.01,.01,.449),(1.748,.01,.01,.449),(1.799,.009,.009,.386)],exponent=4)
    for i,x in enumerate((.145,1.634)):
        loft("towel-stripe-"+str(i),"towel","sunflower","cotton-terry",[(x,.021,.006,.42),(x+pick(.042,.049,.062,.074),.021,.006,.42)],exponent=3.5)
    b("swim-bottom","pelvis","cherry","lycra-swimsuit",(-.027,0,0),(.142,.095,.15))
    b("swimsuit-waist","lumbar","cherry","lycra-swimsuit",(.116,0,0),(.198,.089,.133))
    b("swimsuit-top","torso","cherry","lycra-swimsuit",(.132,-.004,0),(.191,.096,.151))
    b("face","head","cream","skin",(-.029,-.006,0),(.143,.094,.133))
    b("hair","head","shade","hair",(.073,.008,0),(.071,.077,.139))
    b("nose","head","sunflower","skin",(-.027,-.085,0),(.04,.028,.046))
    for s,sgn in (("l",1),("r",-1)):
        h("outstretched-thigh-"+s,"thigh-"+s,"cream","skin",0,.413,pick(.039,.042,.045,.051))
        h("shin-"+s,"shank-"+s,"ink","skin",0,.404,pick(.027,.03,.035,.041))
        b("bare-foot-"+s,"foot-"+s,"cream","skin",(.075,.006,0),(.094,.036,.054))
        h("upper-arm-"+s,"arm-"+s,"cream","skin",0,.313,pick(.029,.031,.034,.039))
        h("forearm-"+s,"forearm-"+s,"ink","skin",0,.247,pick(.023,.026,.03,.035))
        b("hand-"+s,"hand-"+s,"cream","skin",(.047,0,0),(.068,.035,.044))
        if scale<=200:
            b("sunglass-"+s,"head","shade","skin",(.019,-.089,.054*sgn),(.038,.023,.047))
        if scale<=100:
            rod("strap-"+s,"torso","cherry","lycra-swimsuit",(.216,-.052,.083*sgn),(.282,-.016,.098*sgn),.015)
        if scale==50:
            for i,z in enumerate((-.31,-.15,0,.15,.31)):
                rod("fringe-"+s+str(i),"towel","cream","cotton-terry",(.024 if s=="l" else 1.77,.013,z),(.004 if s=="l" else 1.796,.013,z),.008)
    details=pick(text("Fringes, swimsuit straps and dark glasses.","Fransen, Träger und Sonnenbrille."),text("Separate straps and glasses.","Einzelne Träger und Brille."),text("Two towel bands and dark lenses.","Zwei Handtuchstreifen und dunkle Gläser."),text("Red suit on a blue striped towel.","Roter Anzug auf blauem Streifentuch."))
    k.carried()
    k.finish()
    story = text("A sunbather in a red suit stretches across a broad striped towel.","Eine Figur im roten Badeanzug streckt sich auf einem breit gestreiften Handtuch aus.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface texture and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
