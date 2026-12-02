"""🎨 A sleeper rests on a cream pillow under a broad blue quilt."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/sleeping-person", scale, pen=.04 if scale == 500 else None)
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod = k.own_bead, k.noodle, k.own_rope
    k.own("pillow","pillow","cream","duvet-cover",[(0,.037,.036,.211),(.042,.057,.051,.267),(.171,.068,.067,.292),(.308,.064,.061,.282),(.395,.033,.031,.202)],exponent=2.7)
    k.own("down-quilt","duvet","sky","duvet-cover",[(-.024,.102,.091,.396),(.035,.123,.123,.484),(.179,.14,.139,.513),(.374,.15,.149,.518),(.571,.141,.14,.517),(.809,.113,.112,.512),(1.004,.095,.094,.502),(1.16,.071,.07,.485),(1.209,.039,.037,.443)],exponent=2.25)
    for flank,sgn in (("l",1),("r",-1)):
        k.own("hanging-hem-"+flank,"duvet","sky","duvet-cover",[(.012,.03,.044,.038),(.083,.012,.073,.047),(.341,-.007,.093,.047),(.613,-.014,.094,.049),(.872,-.009,.081,.047),(1.107,-.004,.064,.043),(1.182,.016,.042,.03)],w=sgn*.465,exponent=2.2)
    b("sleeping-face","head","cream","skin",(-.027,-.023,0),(.143,.121,.133))
    b("fringe","head","shade","hair",(.073,.004,0),(.072,.127,.137))
    b("sleepy-nose","head","cherry","skin",(-.021,-.131,0),(.044,.045,.045))
    b("nightshirt","torso","cream","cotton-underwear",(.215,.005,0),(.249,.102,.143))
    b("hip","pelvis","cream","cotton-underwear",(-.014,0,0),(.131,.109,.138))
    for side,sgn in (("l",1),("r",-1)):
        h("reclining-arm-"+side,"arm-"+side,"cream","skin",0,.314,pick(.031,.033,.037,.041))
        h("forearm-"+side,"forearm-"+side,"cream","skin",0,.248,pick(.025,.027,.03,.035))
        b("loose-hand-"+side,"hand-"+side,"cream","skin",(.062,.009,0),(.079,.042,.044))
        h("thigh-"+side,"thigh-"+side,"cream","skin",0,.40,pick(.041,.045,.05,.056))
        h("calf-"+side,"shank-"+side,"cream","skin",0,.419,pick(.03,.033,.036,.041))
        b("bare-foot-"+side,"foot-"+side,"cream","skin",(.076,.007,0),(.101,.044,.055))
        if scale<=200:
            rod("closed-eye-"+side,"head","ink","skin",(.009,-.128,sgn*.046),(.004,-.116,sgn*.083),.009)
        if scale<=100:
            b("ear-"+side,"head","cream","skin",(-.032,.001,.128*sgn),(.035,.026,.023))
    for i,(bone,length) in enumerate((("quilt-1-4-2",.33),("quilt-4-4-2",.42),("quilt-7-4-2",.36))):
        b("quilt-roll-"+str(i),bone,"sky","duvet-fill",(.016,.006,-.035),(.064,.037,length))
    if scale<=200:
        b("folded-hem","quilt-1-4-2","cream","duvet-cover",(-.017,.026,-.036),(.047,.031,.334))
    if scale<=100:
        for i,z in enumerate((-.224,.137)):
            b("patch-"+str(i),"quilt-4-4-2","sunflower","duvet-cover",(.008,.045,z),(.042,.008,.052))
    if scale==50:
        b("cheek","head","cherry","skin",(-.068,-.114,.061),(.024,.012,.024))
    details=pick(text("Closed lids, cheek, pillow and quilt patches.","Geschlossene Lider, Wange, Kissen und Deckenflicken."),text("Separate pillow and two yellow patches.","Getrenntes Kissen und zwei gelbe Flicken."),text("Folded hem and three quilt rolls.","Umschlag und drei Steppwülste."),text("Blue duvet, pillow and resting head.","Blaue Decke, Kissen und ruhender Kopf."))
    k.carried()
    k.finish()
    story = text("A sleeper rests on a cream pillow under a broad blue quilt.","Eine schlafende Figur ruht unter einer breiten blauen Decke auf einem cremefarbenen Kissen.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
