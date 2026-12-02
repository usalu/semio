"""🎨 A yellow-vested surveyor peers into a broad blue objective on a three-legged station."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/surveyor-with-total-station", scale, pen={500:.04}.get(scale))
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    b("work-slacks","pelvis","sky","cotton-clothing",(-.027,0,0),(.143,.132,.153))
    b("hi-vis","torso","sunflower","hi-vis-polyester",(.201,.005,0),(.251,.132,.161))
    b("face","head","cream","skin",(-.046,-.006,0),(.152,.136,.147))
    b("hard-shell","head","cherry","hdpe-shell",(.079,0,0),(.095,.154,.167))
    b("helmet-brim","head","cherry","hdpe-shell",(.038,-.023,0),(.03,.169,.177))
    for s,sgn in (("l",1),("r",-1)):
        h("cargo-leg-"+s,"thigh-"+s,"ink","cotton-clothing",0,.401,pick(.037,.042,.047,.054))
        h("trouser-"+s,"shank-"+s,"ink","cotton-clothing",0,.405,pick(.031,.035,.04,.046))
        b("boot-"+s,"foot-"+s,"shade","leather-shoe",(.026,-.006,0),(.095,.057,.068))
        b("steel-toe-"+s,"toe-"+s,"shade","leather-shoe",(.019,.043,0),(.088,.043,.073))
        h("sleeve-"+s,"upper-arm-"+s,"grass","tee-cotton",0,.299,pick(.036,.039,.045,.051))
        h("forearm-"+s,"forearm-"+s,"ink","skin",0,.26,pick(.026,.029,.035,.041))
        b("glove-"+s,"hand-"+s,"shade","glove",(.065,.009,0),(.083,.047,.048))
        if scale<=200:
            b("eye-"+s,"head","ink","skin",(-.014,-.128,.054*sgn),(.025,.017,.021))
        if scale<=100:
            rod("tape-"+s,"torso","cream","retroreflective",(.372,-.07,.073*sgn),(.108,-.123,.067*sgn),.015)
    for i,leg in enumerate(("tripod-leg-a","tripod-leg-b","tripod-leg-c")):
        h("tripod-rail-"+str(i),leg,"shade","tripod-steel",.022,pick(1.383,1.38,1.376,1.373),pick(.021,.024,.029,.032))
        if scale<=200:
            h("yellow-sleeve-"+str(i),leg,"sunflower","anodised-aluminium",.057,.702,pick(.036,.04,.044,.05))
        if scale<=100:
            b("clamp-"+str(i),leg,"ink","tripod-steel",(.693,0,0),(.033,.043,.043))
    b("base","instrument","shade","instrument-housing",(.034,0,0),(.051,.103,.109))
    loft("fork","instrument","grass","instrument-housing",[(.053,0,.066,.088),(.091,0,.077,.102),(.221,0,.069,.096),(.246,0,.059,.079)],exponent=2.8)
    b("telescope","instrument","sunflower","instrument-housing",(.238,-.016,0),(.073,.135,.074))
    b("objective","instrument","sky","display-glass",(.238,-.139,0),(.057,.025,.06))
    if scale<=100:
        b("display","instrument","sky","display-glass",(.131,.072,0),(.04,.014,.055))
    if scale==50:
        b("level-knob","instrument","cherry","instrument-housing",(.058,.034,-.09),(.022,.021,.022))
    details=pick(text("Reflective tapes, clamps and level knob.","Reflexstreifen, Klemmen und Nivellierknopf."),text("Separate telescope, display and clamps.","Getrenntes Fernrohr, Display und Klemmen."),text("Tripod sleeves and blue objective.","Stativhülsen und blaues Objektiv."),text("Three legs, telescope and red helmet.","Drei Beine, Fernrohr und roter Helm."))
    k.carried()
    k.finish()
    story = text("A yellow-vested surveyor peers into a broad blue objective on a three-legged station.","Eine Figur mit gelber Warnweste blickt in das breite blaue Objektiv einer dreibeinigen Totalstation.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface texture and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
