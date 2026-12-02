"""🎨 A blue-coated commuter carries a red folio below a loose yellow scarf."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/walking-commuter", scale, pen={500:.04}.get(scale))
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod, loft = k.own_bead, k.noodle, k.own_rope, k.own
    b("pleats","pelvis","shade","wool-trouser",(-.018,.006,0),(.137,.127,.148))
    loft("overcoat","lumbar","sky","wool-coat",[(-.329,.027,.136,.164),(-.28,.018,.155,.171),(-.049,.011,.141,.161),(.191,0,.138,.156),(.323,.007,.145,.174),(.388,.009,.091,.124)],exponent=2.2)
    b("scarf-wrap","torso","sunflower","wool-scarf",(.241,-.004,0),(.065,.113,.133))
    b("scarf-tail","torso","sunflower","wool-scarf",(.151,-.123,.06),(.123,.025,.042))
    b("face","head","cream","skin",(-.042,-.009,0),(.162,.143,.152))
    b("swept-fringe","head","shade","hair",(.069,.019,0),(.088,.143,.157))
    b("nose","head","cherry","skin",(-.047,-.147,0),(.044,.045,.05))
    for s,sgn in (("l",1),("r",-1)):
        h("stride-"+s,"thigh-"+s,"ink","wool-trouser",0,.435,pick(.037,.04,.045,.053))
        h("lower-leg-"+s,"shank-"+s,"ink","wool-trouser",0,.425,pick(.028,.031,.037,.044))
        b("heel-"+s,"foot-"+s,"shade","leather-shoe",(.025,.003,0),(.094,.057,.067))
        b("oxford-"+s,"toe-"+s,"shade","leather-shoe",(.016,.043,0),(.089,.043,.071))
        h("blue-arm-"+s,"arm-"+s,"sky","wool-coat",0,.33,pick(.037,.04,.045,.053))
        h("forearm-"+s,"forearm-"+s,"ink","wool-coat",0,.26,pick(.027,.03,.035,.041))
        b("palm-"+s,"hand-"+s,"cream","skin",(.052,.006,0),(.074,.047,.044))
        if scale<=200:
            b("eye-"+s,"head","ink","skin",(-.014,-.132,.057*sgn),(.026,.017,.022))
        if scale<=100:
            b("cuff-"+s,"forearm-"+s,"sky","wool-coat",(.227,0,0),(.031,.041,.044))
    rod("strap","bag","shade","leather-bag",(.008,.003,0),(.423,-.067,-.066),pick(.018,.021,.025,.03))
    loft("leather-folio","bag","cherry","leather-bag",[(.369,-.058,.125,.043),(.394,-.059,.15,.057),(.571,-.064,.148,.061),(.597,-.068,.119,.046)],w=-.091,exponent=3.4)
    if scale<=200:
        b("brass-clasp","bag","sunflower","leather-bag",(.451,-.061,-.151),(.022,.023,.013))
    if scale==50:
        for i,u in enumerate((-.062,.033,.128,.223)):
            b("coat-button-"+str(i),"lumbar","shade","wool-coat",(u,-.137,.022),(.012,.009,.012))
    details=pick(text("Coat buttons, brass clasp and turned cuffs.","Mantelknöpfe, Messingverschluss und Manschetten."),text("Separate clasp and cuffs.","Separater Verschluss und Manschetten."),text("Scarf tail and red folio.","Schalende und rote Aktentasche."),text("Long blue coat and slung red bag.","Langer blauer Mantel und rote Umhängetasche."))
    k.carried()
    k.finish()
    story = text("A blue-coated commuter carries a red folio below a loose yellow scarf.","Eine Figur im blauen Mantel trägt eine rote Aktentasche unter einem lockeren gelben Schal.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface texture and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50,100,200,500):
    build(int(value))
