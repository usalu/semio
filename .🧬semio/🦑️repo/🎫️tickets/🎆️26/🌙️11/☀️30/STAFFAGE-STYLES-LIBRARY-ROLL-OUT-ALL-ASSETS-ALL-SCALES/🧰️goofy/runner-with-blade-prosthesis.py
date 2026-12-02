"""🎨 A yellow-singlet sprinter drives off a dark hooked blade with a red tread."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/runner-with-blade-prosthesis", scale, pen=.04 if scale == 500 else None)
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod = k.own_bead, k.noodle, k.own_rope
    b("shorts","pelvis","cherry","compression-shorts",(-.027,.007,0),(.143,.126,.159))
    k.own("racing-vest","torso","sunflower","running-singlet",[(-.086,.008,.112,.132),(.047,.002,.122,.143),(.27,-.01,.133,.154),(.399,0,.117,.167),(.46,.005,.083,.113)])
    b("face","head","cream","skin",(-.038,-.012,0),(.161,.131,.147))
    b("cropped-hair","head","shade","hair",(.068,.025,0),(.094,.131,.147))
    b("snub-nose","head","cherry","skin",(-.05,-.137,0),(.046,.044,.044))
    for s,sgn in (("l",1),("r",-1)):
        h("stride-"+s,"thigh-"+s,"ink","skin",0,.433,pick(.041,.045,.049,.057))
        b("shorts-leg-"+s,"thigh-"+s,"cherry","compression-shorts",(.082,0,0),(.105,.068,.075))
        h("upper-arm-"+s,"arm-"+s,"ink","skin",0,.33,pick(.032,.035,.039,.045))
        h("swing-"+s,"forearm-"+s,"ink","skin",0,.26,pick(.027,.03,.034,.04))
        b("fist-"+s,"hand-"+s,"cream","skin",(.052,.012,0),(.07,.053,.05))
        if scale<=200:
            b("eye-"+s,"head","ink","skin",(-.008,-.124,.059*sgn),(.027,.018,.023))
        if scale<=100:
            b("sweatband-"+s,"forearm-"+s,"sky","running-singlet",(.221,0,0),(.035,.044,.045))
    h("calf","shank-l","ink","skin",0,.425,pick(.031,.035,.04,.046))
    b("trainer","foot-l","sky","running-shoe",(.044,.014,0),(.1,.058,.065))
    b("shoe-toe","toe-l","sky","running-shoe",(.012,.036,0),(.081,.036,.067))
    k.own("socket","shank-r","shade","carbon-socket",[(-.008,0,.053,.059),(.04,0,.058,.06),(.153,0,.045,.043),(.19,0,.034,.031)],exponent=2.3)
    k.own("spring-back","blade-r","ink","carbon-blade",[(-.018,0,.024,.038),(.047,.014,.023,.04),(.114,.012,.02,.039),(.178,0,.023,.039)])
    k.own("spring-toe","blade-tip-r","ink","carbon-blade",[(-.016,0,.028,.041),(.025,-.017,.024,.039),(.098,-.034,.021,.037),(.18,-.033,.02,.039),(.246,-.018,.017,.041),(.307,.001,.017,.043)])
    b("tread","blade-tip-r","cherry","carbon-blade",(.2773,-.007,0),(.035,.019,.045))
    if scale<=200:
        b("race-bib","torso","cream","running-singlet",(.249,-.137,0),(.077,.015,.076))
    if scale<=100:
        rod("bib-seven","torso","shade","running-singlet",(.294,-.153,-.026),(.294,-.153,.027),.009)
        rod("bib-stem","torso","shade","running-singlet",(.294,-.153,.027),(.216,-.153,-.012),.009)
        b("liner","shank-r","sky","silicone-liner",(.006,0,0),(.022,.061,.064))
    if scale==50:
        for i,u in enumerate((.019,.052,.086)):
            rod("lace-"+str(i),"foot-l","cream","running-shoe",(u,.061,-.035),(u+.009,.061,.032),.006)
    details=pick(text("Bib seven, laces, liner and wristbands.","Startnummer sieben, Schnürsenkel, Liner und Schweißbänder."),text("Bib number, wristbands and socket liner.","Startnummer, Schweißbänder und Liner."),text("White bib and two-part carbon spring.","Weißes Startnummernfeld und zweiteilige Carbonfeder."),text("Yellow singlet and red-tipped blade.","Gelbes Trikot und Prothese mit roter Spitze."))
    k.carried()
    k.finish()
    story = text("A yellow-singlet sprinter drives off a dark hooked blade with a red tread.","Ein Sprinter im gelben Trikot stößt sich mit einer dunklen gebogenen Prothese mit roter Sohle ab.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
