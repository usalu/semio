"""🎨 A visor-wearing tennis player braces behind a bright red open racket."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/tennis-player", scale, pen={500:.04}.get(scale))
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    b("shorts","pelvis","sky","nylon-clothing",(-.027,0,0),(.137,.126,.154))
    b("shirt-hem","torso","grass","cotton-clothing",(.072,0,0),(.142,.117,.146))
    b("polo","chest","grass","cotton-clothing",(.122,.006,0),(.178,.131,.161))
    b("face","head","cream","skin",(-.039,0,0),(.154,.136,.146))
    b("hair","head","shade","hair",(.068,.017,0),(.085,.136,.151))
    b("visor","head","sunflower","nylon-clothing",(.039,-.081,0),(.029,.136,.144))
    for s,sgn in (("l",1),("r",-1)):
        h("stride-"+s,"thigh-"+s,"ink","skin",0,.425,pick(.038,.041,.046,.054))
        h("lower-leg-"+s,"shank-"+s,"ink","skin",0,.415,pick(.028,.031,.037,.044))
        b("heel-"+s,"foot-"+s,"cream","leather-shoe",(.025,-.009,0),(.088,.057,.066))
        b("court-shoe-"+s,"toe-"+s,"cream","leather-shoe",(.016,.043,0),(.087,.043,.072))
        h("arm-"+s,"upper-arm-"+s,"ink","skin",0,.308,pick(.029,.032,.037,.043))
        h("forearm-"+s,"forearm-"+s,"ink","skin",0,.256,pick(.025,.028,.033,.039))
        b("fist-"+s,"hand-"+s,"cream","skin",(.053,.01,0),(.073,.048,.045))
        if scale<=200:
            b("sweatband-"+s,"forearm-"+s,"sunflower","cotton-clothing",(.21,0,0),(.041,.045,.045))
            b("eye-"+s,"head","ink","skin",(-.018,-.13,.052*sgn),(.026,.017,.022))
        if scale<=100:
            b("sock-"+s,"shank-"+s,"cream","cotton-clothing",(.344,0,0),(.048,.043,.043))
    h("grip","racket","shade","grip-tape",-.012,.191,pick(.025,.027,.03,.035))
    for s,sgn in (("l",1),("r",-1)):
        rod("throat-"+s,"racket","cherry","racket-composite",(.176,0,0),(.317,.091*sgn,0),pick(.013,.015,.02,.025))
    rim=[(.281,0,0),(.308,.085,0),(.378,.135,0),(.482,.146,0),(.568,.119,0),(.624,.06,0),(.635,0,0),(.624,-.06,0),(.568,-.119,0),(.482,-.146,0),(.378,-.135,0),(.308,-.085,0),(.281,0,0)]
    for i,(p,q) in enumerate(zip(rim,rim[1:])):
        rod("frame-"+str(i),"racket","cherry","racket-composite",p,q,pick(.016,.018,.024,.027))
    for i,(u,z) in enumerate(pick([(.348,.11),(.406,.136),(.465,.141),(.526,.132),(.58,.095)],[(.364,.12),(.447,.139),(.528,.119)],[(.404,.127),(.511,.128)],[(.455,.132)])):
        rod("weft-"+str(i),"racket","cream","string-polyamide",(u,-z,0),(u,z,0),pick(.006,.009,.012,.014))
    if scale<=100:
        for i,z in enumerate((-.064,0,.064)):
            rod("warp-"+str(i),"racket","cream","string-polyamide",(.31,z,0),(.606,z,0),.007)
    details=pick(text("Crossed strings, white socks and wristbands.","Gekreuzte Saiten, weiße Socken und Schweißbänder."),text("Reduced string grid and visor.","Vereinfachtes Saitengitter und Sonnenschild."),text("Two cross strings in the open frame.","Zwei Quersaiten im offenen Rahmen."),text("Open racket with a single cross string.","Offener Schläger mit einer Quersaite."))
    k.carried()
    k.finish()
    story = text("A visor-wearing tennis player braces behind a bright red open racket.","Eine Figur mit Sonnenschild steht hinter einem kräftig roten Tennisschläger in Bereitschaft.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface texture and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
