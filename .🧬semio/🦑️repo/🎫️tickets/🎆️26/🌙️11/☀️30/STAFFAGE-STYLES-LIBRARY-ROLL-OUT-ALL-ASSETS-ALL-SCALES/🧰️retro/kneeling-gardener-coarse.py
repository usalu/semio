"""🌱 Coarse volume-only seed-packet gardener, measured in metres."""
import json
from retro_c_kit import CATALOG, Fig, decisions, dump, taper

SLUG = "kneeling-gardener"
FOLDER = "👤️humans/" + SLUG


def gardener(scale):
    fine = scale == 200
    f = Fig(SLUG, FOLDER, scale)
    def turn(bone, profile, ink, material, flat=1):
        f.turned(bone, bone, profile, ink, material, 0, flat=flat, views=())
    def stack(name, bone, stations, ink, material):
        f.stack(name, bone, stations, ink, material, 0, views=())
    f.board("kneeler", "pad", [(-.56,-.11),(-.49,-.18),(-.11,-.20),(.15,-.15),(.20,.01),(.12,.16),(-.20,.20),(-.52,.14)], 0, .043 if fine else .052, "teal-flat", "eva-foam", 0, views=())
    f.run("gathering-trug", "trug", [(.766,.154,.059,.136,3),(.91,.105,.099,.23,3),(1.095,.108,.103,.25,3),(1.271,.155,.067,.145,3)] if fine else [(.77,.15,.07,.155,3),(1.01,.108,.105,.25,3),(1.27,.15,.07,.155,3)], "mustard-flat", "polyethylene", 0, views=())
    if fine:
        f.path("trug-bail","trug",[(1.02,.16,-.238,.023),(1.02,.30,-.14,.023),(1.02,.33,0,.023),(1.02,.30,.14,.023),(1.02,.16,.238,.023)],"brown-black","polyethylene",0,views=(),slender=True)
    f.ball("cuttings","trug",(1.025,.243,0),(.125,.07 if fine else .09,.11),"teal-flat","polyethylene")
    f.board("trowel-spade","trowel", [(-.06,-.022),(.08,-.028),(.12,-.055),(.21,-.048),(.265,.003),(.19,.052),(.106,.049),(.061,.024),(-.06,.022)],-.016,.016,"cream","steel",0,views=())
    for side, z in (("l",.09),("r",-.09)):
        for bone,length,start,end,ink,material in [
            ("thigh",.41,.082,.062,"burnt-orange-flat","canvas"),
            ("shank",.40,.065,.044,"burnt-orange-flat","canvas"),
            ("upper-arm",.294,.054 if fine else .06,.041,"teal-flat","linen"),
            ("forearm",.267,.046,.032,"cream","skin"),
            ("hand",.183,.041,.027,"brown-black","glove")]:
            turn(bone+"-"+side,taper(length,start,end,n=2 if fine else 1),ink,material,.69 if bone=="hand" else 1)
        f.run("clog-"+side,"foot-"+side,[(-.071,-.338,.042,.049,3),(.037,-.333,.048,.057,4),(.126,-.345,.035,.052,3)],"brown-black","rubber-clog",0,zc=z,views=())
        f.run("clog-tip-"+side,"toe-"+side,[(.117,-.344,.036,.054,3),(.211,-.352,.027,.039,3)],"brown-black","rubber-clog",0,zc=z,views=())
    stack("seat","pelvis",[(.397,-.019,.112,.166,3),(.617,-.012,.108,.152,3)],"burnt-orange-flat","canvas")
    stack("shirt-tail","lumbar",[(.548,-.012,.108,.153,3),(.792,0,.114,.163,3)],"teal-flat","linen")
    stack("seed-packet-shirt","torso",[(.748,0,.113,.156,3),(.991,0,.124,.181,3),(1.075,0,.063,.087,3)],"teal-flat","linen")
    turn("neck",taper(.103,.047,.042,n=1),"cream","skin")
    f.ball("face","head",(.012,1.103,0),(.099,.106,.078),"cream","skin")
    turn("head",[(-.013,0),(-.013,.187),(.019,.193),(.034,.106),(.08,.091),(.108,.047),(.108,0)] if fine else [(-.016,0),(-.016,.19),(.03,.192),(.04,.097),(.108,.066),(.108,0)],"mustard-flat","straw")
    return f.body


if __name__ == "__main__":
    target = CATALOG / FOLDER / "🎭️styles" / "retro" / "🔣️.json"
    doc = json.loads(target.read_text())
    for scale in (200, 500):
        fine = scale == 200
        doc["rendition"]["volumes"][str(scale)] = dict(status="authored", denominator=scale, body=gardener(scale), decisions=decisions(
            ("Seed-packet gardener under a saucer hat, with a foam kneeler and boat-shaped trug.", "Samentüten-Gärtner mit Untertassenhut, Kniekissen und bootförmigem Korb."),
            ("The hat overhangs the shoulders and the low trug balances the kneeling figure.", "Die Krempe überragt die Schultern, der flache Korb hält der knienden Figur das Gleichgewicht."),
            ("The trug has one sturdy arch." if fine else "One mound of cuttings rises above the trug.", "Ein kräftiger Bogen bildet den Korbgriff." if fine else "Das Schnittgut ragt als ein Hügel aus dem Korb."),
            ("Facial features, straw weave and separate fingers are omitted.", "Gesichtszüge, Strohgeflecht und einzelne Finger entfallen.")))
    target.write_text(dump(doc) + "\n")
