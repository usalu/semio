"""🎨 A peaked cap and an oversized envelope announce the blue-coated postal carrier."""
import sys

from e_kit import Carry, text


def build(scale):
    k = Carry("👤️humans/postal-carrier", scale, pen=.04 if scale == 500 else None)
    def pick(*values):
        return values[(50, 100, 200, 500).index(scale)]
    b, h, rod = k.own_bead, k.noodle, k.own_rope
    for end,sign in (("l",1),("r",-1)):
        h("trouser-"+end,"thigh-"+end,"ink","service-trouser",0,.435,pick(.038,.041,.045,.054))
        h("sock-"+end,"shank-"+end,"ink","service-trouser",0,.425,pick(.031,.035,.041,.047))
        b("laceup-"+end,"foot-"+end,"shade","leather-shoe",(.044,0,0),(.103,.061,.071))
        b("toe-"+end,"toe-"+end,"shade","leather-shoe",(.012,.046,0),(.091,.046,.075))
        h("coat-arm-"+end,"arm-"+end,"sky","service-coat",0,.328,pick(.042,.046,.05,.058))
        h("glove-line-"+end,"forearm-"+end,"ink","service-coat",0,.259,pick(.03,.034,.039,.043))
        b("hand-"+end,"hand-"+end,"cream","skin",(.062,.001,0),(.077,.049,.048))
        if scale<=200:
            b("eye-"+end,"head","ink","skin",(-.018,-.153,.068*sign),(.028,.017,.024))
        if scale<=100:
            b("gold-cuff-"+end,"forearm-"+end,"sunflower","service-coat",(.23,0,0),(.022,.042,.044))
    k.own("greatcoat","lumbar","sky","service-coat",[(-.254,.003,.121,.155),(-.203,.01,.147,.175),(.086,0,.135,.157),(.32,.008,.156,.186),(.391,.004,.094,.133)],exponent=2.2)
    b("collar","torso","cherry","service-scarf",(.252,.006,0),(.057,.119,.13))
    b("face","head","cream","skin",(-.052,-.014,0),(.173,.15,.164))
    b("nose","head","cherry","skin",(-.047,-.166,0),(.053,.054,.054))
    b("service-cap","head","sky","service-coat",(.101,.004,0),(.077,.174,.181))
    b("visor","head","shade","service-coat",(.059,-.11,0),(.025,.128,.145))
    rod("bag-strap","satchel","shade","satchel-canvas",(0,.013,0),(.486,-.054,-.082),pick(.02,.023,.028,.034))
    k.own("postbag","satchel","sunflower","satchel-canvas",[(.382,-.056,.116,.044),(.411,-.062,.153,.065),(.594,-.06,.144,.069),(.62,-.064,.115,.056)],w=-.102,exponent=3.1)
    k.own("envelope","letter","cream","paper",[(-.045,0,.084,.013),(.093,0,.084,.013)],exponent=5)
    if scale<=200:
        b("cap-badge","head","sunflower","service-coat",(.111,-.165,0),(.027,.014,.028))
    if scale<=100:
        for i,v in enumerate((-.073,.073)):
            rod("envelope-flap-"+str(i),"letter","sky","paper",(-.036,v,-.014),(.029,0,-.015),.006)
        b("satchel-clasp","satchel","shade","satchel-canvas",(.466,-.056,-.17),(.024,.024,.01))
    if scale==50:
        for i,u in enumerate((.015,.116,.214)):
            b("coat-button-"+str(i),"lumbar","sunflower","service-coat",(u,-.14,.027),(.014,.011,.014))
    details=pick(text("Brass buttons, cap badge and envelope flap.","Messingknöpfe, Mützenabzeichen und Briefklappe."),text("Cuffs, clasp and folded envelope.","Manschetten, Schnalle und gefalteter Brief."),text("Badge and peaked cap.","Abzeichen und Schirmmütze."),text("Envelope, bag and visor.","Brief, Tasche und Mützenschirm."))
    k.carried()
    k.finish()
    story = text("A peaked cap and an oversized envelope announce the blue-coated postal carrier.","Schirmmütze und ein übergroßer Umschlag kennzeichnen den Postboten im blauen Mantel.")
    decisions = dict(essence=story, proportions=story, simplified=details, omitted=text("Surface grain and stitching.", "Oberflächenstruktur und Nähte."))
    k.write(decisions, decisions, story, created="2026-12-01")


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
