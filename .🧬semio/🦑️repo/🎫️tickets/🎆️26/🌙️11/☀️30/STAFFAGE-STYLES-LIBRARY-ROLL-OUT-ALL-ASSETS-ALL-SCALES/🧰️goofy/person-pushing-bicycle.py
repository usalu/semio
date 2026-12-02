"""🎨 A green-jacketed walker pushes a cherry step-through bicycle."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/person-pushing-bicycle", scale, pen=.04 if scale == 500 else None)
    index = (50, 100, 200, 500).index(scale)
    def pick(*values):
        return values[index]
    bead, ring, local, hose = k.bead, k.egg, k.own_bead, k.noodle
    for end in ("f","r"):
        wheel="wheel-"+end
        radius=pick(.021,.026,.034,.045)
        reach=.345-radius
        circle=((1,0),(.924,.383),(.707,.707),(.383,.924),(0,1),(-.383,.924),(-.707,.707),(-.924,.383),(-1,0),(-.924,-.383),(-.707,-.707),(-.383,-.924),(0,-1),(.383,-.924),(.707,-.707),(.924,-.383),(1,0))
        if scale>=200:
            circle=circle[::2]
        for i,(a,b) in enumerate(zip(circle,circle[1:])):
            k.own_rope("tyre-"+end+"-"+str(i),wheel,"ink","rubber",(a[0]*reach,a[1]*reach,0),(b[0]*reach,b[1]*reach,0),radius)
        local("hub-"+end,wheel,"sunflower","alloy",(0,0,0),(.061,.061,.045))
        for i,(a,b) in enumerate(((1,0),(0,1),(.707,.707),(-.707,.707))[:pick(4,3,2,2)]):
            k.own_rope("spoke-"+end+"-"+str(i),wheel,"shade","spoke-wire",(-a*reach,-b*reach,0),(a*reach,b*reach,0),pick(.009,.013,.018,.024))
    for name,p,q,r in (
        ("seat-post",(-.11,.29,-.135),(-.32,.862,-.135),.028),
        ("rear-stay",(-.577,.347,-.135),(-.284,.76,-.135),.026),
        ("chain-stay",(-.58,.346,-.135),(-.103,.3,-.135),.025),
        ("step-through",(-.108,.313,-.135),(.182,.51,-.135),.046),
        ("head-tube",(.182,.51,-.135),(.307,.902,-.135),.041)):
        k.rope(name,"frame","cherry","paint",p,q,r*pick(1,1.05,1.2,1.36))
    k.rope("fork","steer","cherry","paint",(.324,.876,-.135),(.56,.345,-.135),pick(.028,.03,.036,.042))
    k.rope("stem","steer","shade","chrome",(.302,.927,-.135),(.255,1.056,-.135),.026)
    k.rope("handlebar","steer","shade","chrome",(.258,1.056,-.414),(.258,1.056,.145),pick(.018,.021,.028,.034))
    for label,z in (("l",.13),("r",-.398)):
        bead("grip-"+label,"steer","sunflower","rubber",(.258,1.057,z),(.042,.036,.055))
    bead("saddle","frame","shade","saddle-skin",(-.316,.896,-.135),(.133,.042,.084))
    k.own_rope("crank-arms","crank","shade","alloy",(-.172,0,.052),(.172,0,-.052),.025)
    for name,z in (("n",-.081),("f",.081)):
        local("pedal-"+name,"pedal-"+name,"sunflower","plastic",(0,0,z),(.048,.025,.054))
    hose("parking-stand","stand","shade","alloy",0,.224,pick(.018,.02,.025,.029))
    if scale<=100:
        bead("chain-guard","frame","grass","paint",(-.326,.34,-.173),(.262,.069,.035))
        k.rope("luggage-rack","frame","shade","alloy",(-.934,.729,-.135),(-.408,.729,-.135),.024)
        bead("bell","steer","sunflower","chrome",(.259,1.085,-.242),(.043,.031,.043))
    if scale==50:
        for i,z in enumerate((-.206,-.064)):
            k.rope("rack-brace-"+str(i),"frame","shade","alloy",(-.579,.355,z),(-.767,.721,z),.014)
        bead("reflector","frame","cherry","plastic",(-.924,.717,-.135),(.028,.036,.045))
    for side,sign in (("l",1),("r",-1)):
        z=.205+sign*.095
        hose("thigh-"+side,"thigh-"+side,"ink","denim",0,.422,pick(.032,.035,.04,.05))
        hose("shank-"+side,"shank-"+side,"ink","denim",0,.445,pick(.029,.031,.037,.045))
        hose("sleeve-"+side,"upper-arm-"+side,"ink","winter-jacket",0,.317,pick(.031,.033,.039,.045))
        hose("lower-sleeve-"+side,"forearm-"+side,"ink","winter-jacket",0,.275,pick(.028,.03,.035,.042))
        bead("heel-"+side,"foot-"+side,"cream","leather-shoe",(-.24,.073,z),(.111,.073,.079))
        bead("toe-"+side,"toe-"+side,"cream","leather-shoe",(-.086,.059,z),(.097,.059,.084))
        local("mitt-"+side,"hand-"+side,"cream","skin",(.066,0,0),(.085,.061,.055))
        if scale<=100:
            k.own_rope("thumb-"+side,"hand-"+side,"cream","skin",(.028,.04,0),(.068,.086,0),.026)
        if scale<=200:
            bead("eye-"+side,"head","ink","skin",(-.108,1.593,.205+.073*sign),(.018,.035,.024))
    bead("jeans","pelvis","sky","denim",(-.254,.898,.205),(.142,.177,.18))
    bead("jacket","torso","grass","winter-jacket",(-.263,1.223,.205),(.161,.253,.183))
    bead("scarf","neck","sunflower","sweater-wool",(-.244,1.427,.205),(.146,.051,.157))
    bead("head","head","cream","skin",(-.259,1.573,.205),(.177,.193,.198))
    bead("hair","head","shade","hair",(-.276,1.714,.205),(.17,.089,.195))
    bead("nose","head","cherry","skin",(-.081,1.557,.205),(.049,.045,.054))
    if scale<=100:
        bead("scarf-tail","torso","sunflower","sweater-wool",(-.135,1.338,.186),(.036,.116,.048))
    if scale==50:
        for i,y in enumerate((1.095,1.211)):
            bead("stud-"+str(i),"torso","sunflower","winter-jacket",(-.11,y,.204),(.023,.023,.024))
    k.carried()
    k.finish()
    story = text("A green-jacketed walker pushes a cherry step-through bicycle.","Eine Figur in grüner Jacke schiebt ein kirschrotes Rad mit tiefem Einstieg.")
    decisions = dict(essence=story, proportions=text("Open ink hoops, a dipped frame and a yellow bell give the bicycle its profile.","Offene Tuschereifen, tiefer Rahmen und gelbe Klingel prägen das Rad."), simplified=pick(text("Spokes, bell, rack braces and reflector.","Speichen, Klingel, Gepäckträgerstreben und Rückstrahler."),text("Three spoke pairs per wheel and one luggage rail.","Drei Speichenpaare pro Rad und eine Gepäckstrebe."),text("Two crossed spokes carry each wide tyre.","Zwei gekreuzte Speichen tragen jeden breiten Reifen."),text("Thick open tyres and a low red frame.","Dicke offene Reifen und ein tiefer roter Rahmen.")), omitted=text("Fabric grain and stitching.", "Gewebestruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
