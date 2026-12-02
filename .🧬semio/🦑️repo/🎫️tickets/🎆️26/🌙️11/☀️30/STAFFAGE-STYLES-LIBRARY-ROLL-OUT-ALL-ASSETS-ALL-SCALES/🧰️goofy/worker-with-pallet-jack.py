"""🎨 A beanie-wearing worker draws two strapped green cartons on a red pallet jack."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/worker-with-pallet-jack", scale, pen=None)
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    b("blue-workwear","pelvis","sky","cotton-workwear",(-.026,.006,0),(.15,.139,.161))
    loft("orange-jacket","torso","sunflower","hivis-softshell",[(-.062,.003,.138,.157),(.025,.013,.15,.171),(.284,.005,.143,.162),(.391,.011,.147,.175),(.431,.003,.095,.121)])
    b("face","head","cream","skin",(-.039,-.005,0),(.17,.145,.154))
    b("watch-cap","head","cherry","wool-cap",(.092,.014,0),(.095,.153,.161))
    b("nose","head","sunflower","skin",(-.048,-.149,0),(.045,.048,.051))
    for s,sgn in (("l",1),("r",-1)):
        h("work-leg-"+s,"thigh-"+s,"ink","cotton-workwear",0,.444,pick(.041,.045,.05,.058))
        h("shin-"+s,"shank-"+s,"ink","cotton-workwear",0,.434,pick(.031,.034,.04,.046))
        b("work-boot-"+s,"foot-"+s,"shade","leather-work-boot",(.021,.006,0),(.099,.06,.071))
        b("toe-"+s,"toe-"+s,"shade","leather-work-boot",(.015,.044,0),(.09,.044,.074))
        h("sleeve-"+s,"arm-"+s,"sunflower","hivis-softshell",0,.337,pick(.039,.042,.047,.054))
        h("elbow-"+s,"forearm-"+s,"ink","hivis-softshell",0,.265,pick(.028,.031,.036,.042))
        b("glove-"+s,"hand-"+s,"shade","fabric-glove",(.073,.008,0),(.091,.049,.05))
        z=.167*sgn
        loft("fork-"+s,"forks","cherry","painted-steel",[(-1.162,.041,.018,.036),(-1.123,.059,.028,.054),(-.081,.061,.033,.059),(.014,.093,.058,.06)],w=z,exponent=3.5)
        k.own_wheel("load-wheel-"+s,"pallet-jack","shade","polyurethane",(-1.247,-.059,z),.041,.039)
        k.own_wheel("steer-wheel-"+s,"pallet-jack","shade","polyurethane",(0,0,.058*sgn),.1,.035)
        if scale<=200:
            b("eye-"+s,"head","ink","skin",(-.014,-.132,.059*sgn),(.026,.018,.022))
        if scale<=100:
            rod("reflector-"+s,"torso","cream","hivis-softshell",(.389,-.087,.085*sgn),(.151,-.136,.069*sgn),.014)
    b("pump","pallet-jack","cherry","painted-steel",(-.011,.169,0),(.111,.145,.132))
    h("drawbar","tiller","shade","painted-steel",-.014,.853,pick(.027,.03,.035,.041))
    for s,sgn in (("l",1),("r",-1)):
        rod("loop-side-"+s,"tiller","shade","painted-steel",(.712,0,0),(.866,0,.134*sgn),.025)
    rod("hand-grip","tiller","cherry","painted-steel",(.867,0,-.139),(.867,0,.139),.031)
    for i,z in enumerate((-.279,0,.279)):
        loft("pallet-runner-"+str(i),"load","shade","spruce-pallet",[(-1.2,.047,.043,.045),(-.018,.047,.043,.045)],w=z,exponent=4)
    loft("pallet-deck","load","sunflower","spruce-pallet",[(-1.208,.113,.025,.386),(-.013,.113,.025,.386)],exponent=4)
    for i,(a,c) in enumerate(((-1.192,-.608),(-.597,-.019))):
        loft("carton-"+str(i),"load","grass","wrapped-cartons",[(a,.546,.383,.343),(a+.028,.549,.401,.382),(c-.028,.549,.401,.382),(c,.546,.383,.343)],exponent=5)
        loft("wrapping-"+str(i),"load","cream","wrapped-cartons",[((a+c)*.5-.032,.55,.405,.386),((a+c)*.5+.032,.55,.405,.386)],exponent=5)
    if scale<=100:
        b("freight-label","load","sunflower","wrapped-cartons",(-.288,.644,-.386),(.093,.069,.014))
    if scale==50:
        for i,u in enumerate((-.33,-.296,-.265)):
            rod("barcode-"+str(i),"load","shade","wrapped-cartons",(u,.605,-.399),(u,.679,-.399),.007)
    details=pick(text("Pallet runners, barcode, reflective strips and wrapping.","Palettenkufen, Strichcode, Reflexstreifen und Bänder."),text("Two wrapped cartons and a freight label.","Zwei umreifte Kartons und Versandetikett."),text("Paired forks, rollers and triangular handle.","Gabelzinken, Rollen und Dreiecksgriff."),text("Green load with white bands on red forks.","Grüne Ladung mit weißen Bändern auf roten Gabeln."))
    k.carried()
    k.finish()
    story = text("A beanie-wearing worker draws two strapped green cartons on a red pallet jack.","Eine Figur mit Strickmütze zieht zwei umreifte grüne Kartons auf einem roten Hubwagen.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface texture and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
