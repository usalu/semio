"""🎨 A worker in green head protection grips a red breaker above a long steel chisel."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/worker-with-jackhammer", scale, pen={500:.04}.get(scale))
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    b("work-slacks","pelvis","sky","cotton-clothing",(-.031,0,0),(.15,.14,.165))
    b("jacket","torso","sunflower","hi-vis-polyester",(.217,0,0),(.279,.15,.174))
    b("face","head","cream","skin",(-.049,-.003,0),(.165,.14,.151))
    b("green-helmet","head","grass","hdpe-shell",(.079,.012,0),(.098,.154,.165))
    b("brim","head","grass","hdpe-shell",(.038,-.012,0),(.03,.169,.175))
    for s,sgn in (("l",1),("r",-1)):
        h("cargo-leg-"+s,"thigh-"+s,"ink","cotton-clothing",0,.434,pick(.041,.045,.05,.058))
        h("calf-"+s,"shank-"+s,"ink","cotton-clothing",0,.439,pick(.031,.035,.04,.047))
        b("boot-"+s,"foot-"+s,"shade","leather-shoe",(.025,-.006,0),(.102,.062,.073))
        b("steel-toe-"+s,"toe-"+s,"shade","leather-shoe",(.018,.049,0),(.095,.046,.078))
        h("arm-"+s,"upper-arm-"+s,"sky","tee-cotton",0,.324,pick(.037,.041,.046,.054))
        h("lower-arm-"+s,"forearm-"+s,"ink","skin",0,.282,pick(.028,.031,.036,.042))
        b("gripping-glove-"+s,"hand-"+s,"shade","glove",(.071,.006,0),(.085,.05,.052))
        b("ear-defender-"+s,"head","cherry","earmuff-abs",(-.015,.009,.148*sgn),(.066,.06,.034))
        if scale<=200:
            b("eye-"+s,"head","ink","skin",(-.021,-.131,.056*sgn),(.026,.017,.022))
        if scale<=100:
            rod("tape-"+s,"torso","cream","retroreflective",(.414,-.073,.086*sgn),(.173,-.142,.074*sgn),.015)
    rod("handlebar","breaker","shade","cast-aluminium",(.006,-.321,0),(.006,.321,0),pick(.024,.027,.031,.037))
    loft("motor","breaker","cherry","breaker-housing",[(.012,0,.066,.059),(.059,0,.101,.083),(.177,.004,.111,.094),(.287,.004,.089,.078),(.363,0,.056,.059)],exponent=2.6)
    loft("barrel","breaker","shade","cast-aluminium",[(.341,0,.053,.054),(.388,0,.075,.067),(.482,0,.069,.061),(.597,0,.044,.048),(.645,0,.04,.043)])
    loft("steel-point","breaker","sky","tool-steel",[(.603,0,.027,.03),(.851,0,.029,.03),(.929,0,.018,.02),(.9595,0,.005,.006)])
    if scale<=200:
        for i,v in enumerate((-.263,.263)):
            b("rubber-grip-"+str(i),"breaker","shade","grip-rubber",(.006,v,0),(.044,.075,.042))
    if scale<=100:
        for i,u in enumerate((.092,.153,.213)):
            rod("vent-"+str(i),"breaker","shade","breaker-housing",(u,-.071,.068),(u,.069,.068),.012)
    if scale==50:
        b("switch","breaker","sunflower","breaker-housing",(.062,.093,0),(.023,.013,.021))
    details=pick(text("Motor vents, trigger, grips and ear defenders.","Motorschlitze, Schalter, Griffe und Gehörschutz."),text("Separate vents and rubber grips.","Einzelne Lüftungsschlitze und Gummigriffe."),text("Broad T-bar and blue chisel.","Breiter T-Griff und blauer Meißel."),text("Red motor, steel barrel and long point.","Roter Motor, Stahlzylinder und lange Spitze."))
    k.carried()
    k.finish()
    story = text("A worker in green head protection grips a red breaker above a long steel chisel.","Eine Figur mit grünem Schutzhelm hält einen roten Abbruchhammer über einem langen Stahlmeißel.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface texture and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
