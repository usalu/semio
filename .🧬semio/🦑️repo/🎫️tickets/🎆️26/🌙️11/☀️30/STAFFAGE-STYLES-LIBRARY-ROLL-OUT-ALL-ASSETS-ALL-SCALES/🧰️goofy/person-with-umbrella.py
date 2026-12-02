"""🎨 A yellow-coated walker under a blue and green folding umbrella."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/person-with-umbrella", scale, pen=.04 if scale == 500 else None)
    index = (50, 100, 200, 500).index(scale)
    def pick(*values):
        return values[index]
    bead, ring, local, hose = k.bead, k.egg, k.own_bead, k.noodle
    for side,sign in (("l",1),("r",-1)):
        z=.088*sign
        hose("thigh-"+side,"thigh-"+side,"ink","cotton-clothing",0,.419,pick(.032,.035,.041,.049))
        hose("calf-"+side,"shank-"+side,"ink","cotton-clothing",0,.418,pick(.028,.031,.036,.044))
        hose("arm-"+side,"upper-arm-"+side,"ink","rain-shell",0,.316,pick(.031,.033,.039,.045))
        hose("sleeve-"+side,"forearm-"+side,"ink","rain-shell",0,.248,pick(.027,.03,.035,.041))
        local("boot-"+side,"foot-"+side,"shade","leather-shoe",(.004,-.013,0),(.106,.073,.078))
        local("toe-"+side,"toe-"+side,"shade","leather-shoe",(.022,.055,0),(.101,.055,.083))
        local("grip-"+side,"hand-"+side,"cream","skin",(.056,0,0),(.077,.058,.052))
        if scale<=100:
            k.own_rope("thumb-"+side,"hand-"+side,"cream","skin",(.027,.032,0),(.064,.091,0),.026)
        if scale<=200:
            local("eye-"+side,"head","ink","skin",(.034,-.143,.07*sign),(.033,.019,.023))
    local("coat","torso","sunflower","rain-shell",(.019,.004,0),(.398,.164,.199))
    local("face","head","cream","skin",(.016,.01,0),(.199,.165,.185))
    local("hair","head","shade","hair",(.153,.039,0),(.084,.153,.178))
    local("nose","head","cherry","skin",(-.006,-.155,0),(.046,.051,.056))
    if scale<=100:
        local("collar","neck","sunflower","rain-shell",(-.022,0,0),(.048,.125,.146))
    if scale==50:
        for i,h in enumerate((-.211,-.074,.063)):
            local("snap-"+str(i),"torso","shade","rain-shell",(h,-.146,0),(.024,.024,.024))
    hose("shaft","umbrella","shade","umbrella-metal",-.073,.799,pick(.014,.019,.024,.031))
    k.own_rope("crook","umbrella","cherry","umbrella-handle",(-.075,0,0),(-.096,.069,0),pick(.024,.027,.031,.035))
    local("ferrule","umbrella","sunflower","umbrella-metal",(.818,0,0),(.043,.027,.027))
    local("runner","runner","shade","umbrella-metal",(0,0,0),(.039,.03,.03))
    spokes=("front","front-l","l","back-l","back","back-r","r","front-r")
    for j,direction in enumerate(spokes):
        rib="rib-"+direction
        hose("rib-"+direction,rib,"shade","umbrella-metal",.024,.54,pick(.011,.013,.017,.021))
        if scale<=100:
            hose("stretcher-"+direction,"stretcher-"+direction,"shade","umbrella-metal",0,.244,pick(.009,.013,.017,.02))
        indices=pick((1,2,3,4),(1,3),(2,),(2,))
        for i in indices:
            bone="pleat-"+direction+"-"+str(i)
            rows=pick([(.012,0,.009,.009),(.079,-.027,.017,.021),(.193,-.048,.024,.038),(.336,-.051,.025,.054),(.451,-.033,.021,.063),(.519,-.009,.019,.061),(.552,.004,.013,.043)],[(.014,0,.009,.011),(.112,-.03,.024,.045),(.302,-.049,.029,.084),(.463,-.029,.026,.109),(.548,.008,.017,.081)],[(.014,0,.016,.018),(.186,-.041,.033,.093),(.361,-.046,.044,.163),(.492,-.018,.034,.202),(.552,.006,.022,.149)],[(.013,0,.018,.021),(.221,-.04,.044,.11),(.427,-.03,.048,.193),(.552,.009,.029,.174)])
            k.own("panel-"+direction+"-"+str(i),bone,"sky" if j%2==0 else "grass","umbrella-fabric",rows,exponent=2.7)
        if scale==50:
            local("rib-tip-"+direction,rib,"sunflower","umbrella-metal",(.547,0,0),(.024,.019,.019))
    k.carried()
    k.finish()
    story = text("A yellow-coated walker under a blue and green folding umbrella.","Eine Figur im gelben Mantel unter einem faltbaren blauen und grünen Schirm.")
    decisions = dict(essence=story, proportions=text("A broad scalloped canopy rides on a slim shaft and cherry crook.","Ein breites gewelltes Dach sitzt auf schlankem Schaft mit kirschrotem Griff."), simplified=pick(text("Thirty-two fabric pleats, eight ribs and eight stretchers.","Zweiunddreißig Stofffalten, acht Rippen und acht Streben."),text("Sixteen broader panels retain the moving ribs.","Sechzehn breitere Bahnen folgen den beweglichen Rippen."),text("Eight scalloped lobes fold on the pleat bones.","Acht gewellte Lappen falten sich an den Faltengelenken."),text("Eight broad coloured petals around a shortened handle.","Acht breite farbige Segmente um einen verkürzten Griff.")), omitted=text("Fabric grain and stitching.", "Gewebestruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
