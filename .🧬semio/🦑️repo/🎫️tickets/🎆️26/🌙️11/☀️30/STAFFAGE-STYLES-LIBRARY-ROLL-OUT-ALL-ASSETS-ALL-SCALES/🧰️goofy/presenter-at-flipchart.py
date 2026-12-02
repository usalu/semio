"""🎨 A bow-tied speaker draws a red rising line on a cream flipchart."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/presenter-at-flipchart", scale, pen=.04 if scale == 500 else None)
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod = k.own_bead, k.noodle, k.own_rope
    for s,sgn in (("l",1),("r",-1)):
        h("pleated-leg-"+s,"thigh-"+s,"ink","cotton-clothing",0,.424,pick(.038,.041,.046,.054))
        h("trouser-line-"+s,"shank-"+s,"ink","cotton-clothing",0,.444,pick(.03,.033,.039,.045))
        b("heel-"+s,"foot-"+s,"shade","leather-shoe",(.006,-.013,0),(.098,.069,.069))
        b("shoe-"+s,"toe-"+s,"shade","leather-shoe",(.023,.045,0),(.096,.045,.072))
        h("jacket-arm-"+s,"upper-arm-"+s,"sky","softshell",0,.335,pick(.038,.041,.045,.054))
        h("sleeve-"+s,"forearm-"+s,"ink","softshell",0,.263,pick(.028,.03,.035,.04))
        b("hand-"+s,"hand-"+s,"cream","skin",(.062,.014,0),(.078,.052,.049))
        if scale<=200:
            b("bow-"+s,"torso","cherry","cotton-clothing",(.391,-.113,.034*sgn),(.029,.025,.048))
            b("eye-"+s,"head","ink","skin",(-.018,-.154,.063*sgn),(.029,.019,.024))
        if scale<=100:
            b("cuff-"+s,"forearm-"+s,"cream","cotton-clothing",(.234,0,0),(.034,.04,.044))
    b("trousers","pelvis","shade","cotton-clothing",(-.023,.008,0),(.155,.142,.159))
    b("suit","torso","sky","softshell",(.202,.012,0),(.267,.143,.179))
    b("cheeks","head","cream","skin",(-.054,-.012,0),(.177,.159,.169))
    b("quiff","head","shade","hair",(.088,-.016,0),(.093,.166,.162))
    b("nose","head","cherry","skin",(-.048,-.166,0),(.045,.054,.056))
    for j,z in enumerate((-.68,-.035)):
        rod("easel-leg-"+str(j),"easel","shade","aluminium-anodised",(pick(.021,.024,.028,.032),0,z),(1.99,0,z),pick(.02,.023,.027,.031))
    rod("rear-prop","rear-leg","shade","aluminium-anodised",(.0232,0,-.353),(2.018,0,-.353),.023)
    k.own("paper-pad","easel","cream","paper",[(.811,0,.026,.316),(.85,0,.028,.365),(1.964,0,.028,.365),(2.016,0,.028,.33)],w=-.354,exponent=5)
    rod("binder","easel","sky","aluminium-anodised",(1.969,-.041,-.69),(1.969,-.041,-.019),.031)
    points=[(1.13,-.033,-.61),(1.33,-.033,-.47),(1.28,-.033,-.33),(1.63,-.033,-.12)]
    for i,(p,q) in enumerate(zip(points,points[1:])):
        rod("rising-line-"+str(i),"easel","cherry","marker-polymer",p,q,pick(.014,.019,.024,.031))
    h("felt-pen","marker","cherry","marker-polymer",-.032,.149,pick(.018,.021,.024,.028))
    if scale<=100:
        rod("tray","easel","shade","board-melamine",(.83,-.058,-.701),(.83,-.058,-.012),.023)
        h("cap","marker","shade","marker-polymer",.117,.157,.021)
    if scale==50:
        for i,z in enumerate((-.62,-.48,-.34,-.20)):
            b("spiral-"+str(i),"easel","ink","aluminium-anodised",(1.993,-.033,z),(.028,.022,.013))
    details=pick(text("Pad spirals, marker cap and chalk tray.","Blockspiralen, Stiftkappe und Ablage."),text("Tray, cap and white cuffs.","Ablage, Kappe und weiße Manschetten."),text("Bow tie and drawn line.","Fliege und gezeichnete Linie."),text("Red marker and three-stroke graph.","Roter Stift und dreiteiliger Graph."))
    k.carried()
    k.finish()
    story = text("A bow-tied speaker draws a red rising line on a cream flipchart.","Eine Figur mit Fliege zeichnet eine rote ansteigende Linie auf ein cremefarbenes Flipchart.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
