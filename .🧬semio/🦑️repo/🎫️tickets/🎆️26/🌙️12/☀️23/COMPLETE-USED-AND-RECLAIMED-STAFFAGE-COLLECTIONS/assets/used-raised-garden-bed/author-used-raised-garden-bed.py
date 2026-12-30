"""🥬️ Authoritative author script of `used-raised-garden-bed`: states every hand-chosen number and writes `🔣️.json` next to it.

Run: python3 author-used-raised-garden-bed.py  (prints the volumes, areas and masses the document is built on).

@see ../../brief.md
@see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/README.md
"""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))

L = 2.0
HW = 0.5
TB = 0.04
BH = 0.15
ROWS = 5
WALL_H = ROWS * BH
CAP_T = 0.04
CAP_W = 0.15
CAP_OUT = 0.02
TOP = WALL_H + CAP_T
POST = 0.09
BOW_S = [0.012, 0.024, 0.030, 0.022, 0.008]
BOW_N = [0.008, 0.016, 0.020, 0.014, 0.005]
FRESH_ROW = 4
FILL_TOP = 0.30
SOIL_TOP = 0.73
RISE = 0.05
RHO_LARCH = 620.0
RHO_FILL = 450.0
RHO_SOIL = 1200.0
G = 9.80665
M_PLANTS = 5.0
M_SCREWS = 1.4
INSET_S = [0.0, 0.003, 0.0, 0.004, 0.0]
INSET_N = [0.002, 0.0, 0.004, 0.0, 0.003]
INSET_W = [0.003, 0.0, 0.002, 0.0, 0.004]
INSET_E = [0.0, 0.003, 0.0, 0.004, 0.0]
S100 = [0.0, 0.025, 0.030, 0.020, 0.0]
N100 = [0.0, 0.015, 0.020, 0.015, 0.0]
Y100 = 0.6
T_GREY, T_FRESH, T_CAP, T_SOIL, T_FILL, T_LETTUCE, T_CHARD, T_HERB, T_ALGAE, T_STEEL = 0.6, 0.84, 0.66, 0.28, 0.36, 0.58, 0.42, 0.5, 0.4, 0.2
GREY = {"region": "boards-greyed", "material": "larch-weathered"}
FRESH = {"region": "board-fresh", "material": "larch-fresh"}
SOIL = {"region": "soil", "material": "soil-moist"}
LEAF = {"region": "foliage", "material": "leaf-green"}


def with_source_statement(provenance):
    """🪶️ The provenance with the statement in its notes that the cited documents were not opened."""
    notes = provenance.get("notes")
    if notes and "general knowledge" in notes["en"]:
        return provenance
    return {**provenance, "notes": {language: f"{notes[language]} {sentence}" if notes else sentence for language, sentence in (("en", "Standards and literature are cited from general knowledge; the documents were not opened for this model."), ("de", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."))}}


def t(en, de):
    """🗣️ One bilingual text."""
    return {"en": en, "de": de}


def r(x, n=5):
    """🎯️ Rounds a number for the document."""
    return round(x + 0.0, n)


def pts(points):
    """📍️ Rounds a point list."""
    return [[r(a), r(b)] for a, b in points]


def poly_area(p):
    """📐️ Shoelace area of a polygon."""
    return abs(sum(p[i][0] * p[(i + 1) % len(p)][1] - p[(i + 1) % len(p)][0] * p[i][1] for i in range(len(p)))) / 2


def bow_at(bow, u):
    """🏹️ Outward deflection of a long board at u: a parabola between the corner posts."""
    return bow * 4 * (u - POST) * (L - POST - u) / ((L - 2 * POST) ** 2) if POST < u < L - POST else 0.0


def band(side, bow, n=10, inset=0.0):
    """🪵️ Plan outline (w, u) of one bowed long board between the corner posts: side -1 south, +1 north; `inset` sets its face back from the post face."""
    us = [POST + (L - 2 * POST) * i / n for i in range(n + 1)]
    return [(side * (HW - inset + bow_at(bow, u)), u) for u in us] + [(side * (HW - inset - TB + bow_at(bow, u)), u) for u in reversed(us)]


def earth(bow_s, bow_n, n=10):
    """🌱️ Plan outline (w, u) of the earth between the bowed long boards."""
    us = [TB + (L - 2 * TB) * i / n for i in range(n + 1)]
    return [(-(HW - TB) - bow_at(bow_s, u), u) for u in us] + [((HW - TB) + bow_at(bow_n, u), u) for u in reversed(us)]


CAP_S = [(-HW - CAP_OUT, -CAP_OUT), (-HW - CAP_OUT, L + CAP_OUT), (-HW - CAP_OUT + CAP_W, L + CAP_OUT - CAP_W), (-HW - CAP_OUT + CAP_W, -CAP_OUT + CAP_W)]
CAP_N = [(-w, u) for w, u in reversed(CAP_S)]
CAP_W_ = [(-HW - CAP_OUT, -CAP_OUT), (-HW - CAP_OUT + CAP_W, -CAP_OUT + CAP_W), (HW + CAP_OUT - CAP_W, -CAP_OUT + CAP_W), (HW + CAP_OUT, -CAP_OUT)]
CAP_E = [(w, L - u) for w, u in reversed(CAP_W_)]
CAPS = {"south": CAP_S, "north": CAP_N, "west": CAP_W_, "east": CAP_E}
CIN = HW + CAP_OUT - CAP_W
EARTH_FILL = earth(BOW_S[1], BOW_N[1])
EARTH_SOIL = earth(BOW_S[2], BOW_N[2])

V_LONG = sum(poly_area(band(-1, b)) * BH for b in BOW_S) + sum(poly_area(band(1, b)) * BH for b in BOW_N)
V_FRESH = poly_area(band(-1, BOW_S[FRESH_ROW])) * BH
V_END = 2 * ROWS * (2 * HW - 2 * POST) * BH * TB
V_POSTS = 4 * POST * POST * WALL_H
V_CAP = sum(poly_area(p) for p in CAPS.values()) * CAP_T
V_TIMBER = V_LONG + V_END + V_POSTS + V_CAP
V_FILL = poly_area(EARTH_FILL) * FILL_TOP
V_SOIL = poly_area(EARTH_SOIL) * (SOIL_TOP - FILL_TOP)
M_FRAME = V_TIMBER * RHO_LARCH + M_SCREWS
M_FILL = V_FILL * RHO_FILL
M_SOIL = V_SOIL * RHO_SOIL
M_TOTAL = M_FRAME + M_FILL + M_SOIL + M_PLANTS
COM_FRAME_Y = ((V_LONG + V_END + V_POSTS) * WALL_H / 2 + V_CAP * (WALL_H + CAP_T / 2)) / V_TIMBER
DEPTH = 2 * HW + max(BOW_S) + CAP_OUT
WIDTH = L + 2 * CAP_OUT
AREA_GREY = 10.68
AREA_FRESH = 0.76
AREA_SOIL = 7.8
AREA_LEAF = 3.2
HAND_N = 250.0
CAN_N = round(11 * G, 1)
COMPOST_N = round(60 * G, 1)
SITTER_N = round(75 * G, 1)

REFS = [
    ("din-en-350-2016", "DIN EN 350:2016 Durability of wood and wood-based products (European larch heartwood, Larix decidua: durability class 3-4 against fungi; used untreated in ground-near garden construction with a service life of about 8-15 years)."),
    ("en-338-2016", "EN 338:2016 Structural timber - Strength classes (softwood class C24: characteristic bending strength 24 MPa, E0,mean 11 GPa, mean density 420 kg/m3 for spruce; larch boards graded C24 at their own density)."),
    ("wagenfuehr-holzatlas-2007", "Wagenfuehr, R. (2007). Holzatlas, 6th ed., Fachbuchverlag Leipzig (Larix decidua: density 0.55-0.59 g/cm3 at 12 % moisture content; outdoors at 18-22 % about 0.62 g/cm3)."),
    ("din-68800-2-2022", "DIN 68800-2:2022 Wood preservation - Part 2: Preventive constructional measures in buildings (use classes; boards with earth contact on one face are use class 4, protected here only by the dimpled membrane and by the durability of the heartwood)."),
    ("en-1991-1-1-2002", "EN 1991-1-1:2002 Eurocode 1: Actions on structures, Part 1-1: Densities, self-weight, imposed loads (Annex A: timber and soil weights)."),
    ("din-1055-2-2010", "DIN 1055-2:2010 Actions on structures - Part 2: Soil properties (unit weights of loose and medium dense topsoil and humus soils 12-17 kN/m3, angle of friction 25-30 degrees; earth pressure at rest K0 = 1 - sin phi)."),
    ("fll-substrate-2018", "FLL (2018). Dachbegruenungsrichtlinien - Richtlinien fuer Planung, Bau und Instandhaltung von Dachbegruenungen, Forschungsgesellschaft Landschaftsentwicklung Landschaftsbau (bulk densities of vegetation substrates: 0.8-1.2 t/m3 dry, 1.1-1.6 t/m3 at maximum water capacity)."),
    ("seipel-hochbeet-2019", "Seipel, H. (2019). Fachkunde fuer Garten- und Landschaftsbau, 7th ed., Dr. Felix Buechner (raised beds: working height 0.75-0.85 m, width 1.0-1.2 m so that the middle is reached from both sides, layered fill of branches, chopped wood, turves, raw compost and topsoil that settles 0.1-0.2 m in a year and is topped up)."),
    ("din-18040-3-2014", "DIN 18040-3:2014 Construction of accessible buildings - Public traffic and open space (reach ranges and working heights for standing and seated users: 0.7-0.85 m)."),
    ("iso-10456-2007", "ISO 10456:2007 Building materials and products - Hygrothermal properties - Tabulated design values (softwood 500-700 kg/m3: 0.13-0.18 W/mK, 1600 J/kgK)."),
    ("incropera-2018", "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2018). Fundamentals of Heat and Mass Transfer, 8th ed., Wiley (total hemispherical emissivity of wood 0.82-0.92, soil 0.93-0.96, vegetation 0.92-0.96; thermal properties of soil)."),
    ("feist-hon-1984", "Feist, W. C., Hon, D. N.-S. (1984). Chemistry of weathering and protection. In: Rowell, R. (ed.), The Chemistry of Solid Wood, Advances in Chemistry 207, American Chemical Society, 401-451 (photodegradation and leaching turn exposed wood silver-grey with surface checks; fresh wood is lighter and more reflective)."),
    ("monteith-unsworth-2013", "Monteith, J. L., Unsworth, M. H. (2013). Principles of Environmental Physics, 4th ed., Academic Press (evaporation from wet soil, leaf energy balance, stomatal conductance of herbaceous crops 5-10 mm/s, albedo of moist dark soil 0.08-0.15 and of leafy crops 0.2-0.25)."),
    ("jones-2014", "Jones, H. G. (2014). Plants and Microclimate, 3rd ed., Cambridge University Press (leaf emissivity 0.95-0.97, leaf area index of leafy vegetable crops 2-4, transpiration and leaf temperature)."),
    ("community-garden-practice", "Catalogue-typical data of German community gardens and of timber suppliers (no brand): raised beds of untreated larch planks 40 x 150 mm between four corner posts 90 x 90 mm 90 x 90 mm, 2.0 x 1.0 m, 0.75-0.85 m high, a flat cap board as an arm rest and seat, lined with dimpled HDPE membrane, vole mesh under the fill, screwed with stainless screws 6 x 140 mm through the posts; long sides without a tie bow outwards by 10-30 mm within a few seasons."),
]


def mat(i, en, de, eps, alpha, rho=None, k=None, cp=None, e=None, fs=None, src="literature", ref="iso-10456-2007"):
    """🧱️ One material."""
    m = {"id": i, "title": t(en, de), "emissivity": eps, "solarAbsorptivity": alpha}
    for key, value in (("densityKgM3", rho), ("conductivityWmK", k), ("specificHeatJKgK", cp), ("elasticModulusPa", e), ("strengthPa", fs)):
        if value is not None:
            m[key] = value
    m["source"] = src
    m["reference"] = ref
    return m


MATERIALS = [
    mat("larch-weathered", "Greyed, checked larch", "Vergraute, rissige Lärche", 0.9, 0.62, RHO_LARCH, 0.13, 1600, 11e9, 24e6, "authored-estimate", "feist-hon-1984"),
    mat("larch-fresh", "Fresh larch of the replaced board", "Frische Lärche des ersetzten Bretts", 0.88, 0.5, RHO_LARCH, 0.13, 1600, 11e9, 24e6, "authored-estimate", "feist-hon-1984"),
    mat("soil-moist", "Moist humus topsoil with compost", "Feuchte Humuserde mit Kompost", 0.94, 0.88, RHO_SOIL, 1.0, 1800, None, None, "literature", "monteith-unsworth-2013"),
    mat("woody-fill", "Rotting branches and chopped wood", "Verrottende Äste und Häckselgut", 0.93, 0.85, RHO_FILL, 0.25, 1900, None, None, "authored-estimate", "seipel-hochbeet-2019"),
    mat("leaf-green", "Leaves of lettuce, kale and herbs", "Blätter von Salat, Grünkohl und Kräutern", 0.96, 0.5, None, None, None, None, None, "literature", "jones-2014"),
    mat("stainless-a2", "Stainless steel screw A2", "Edelstahlschraube A2", 0.35, 0.6, 7900, 15, 500, 200e9, None, "literature", "iso-10456-2007"),
]

RIG = {
    "kind": "structural",
    "root": "ground",
    "bones": [
        {"id": "ground", "parent": None, "title": t("Standing place on the garden path (stays)", "Standplatz am Gartenweg (bleibt)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "fixed"}},
        {"id": "frame", "parent": "ground", "title": t("Larch frame: boards, corner posts and cap", "Lärchenrahmen: Bretter, Eckpfosten und Abdeckung"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": L, "joint": {"type": "fixed"},
         "mass": {"kg": r(M_FRAME, 1), "comX": L / 2, "comY": r(COM_FRAME_Y, 4), "distribution": "uniform", "source": "literature", "reference": "wagenfuehr-holzatlas-2007"},
         "section": {"areaM2": r(2 * TB * WALL_H, 5), "secondMomentM4": r(2 * TB * WALL_H ** 3 / 12, 7), "extremeFibreM": r(WALL_H / 2, 4), "material": "larch-weathered", "title": t("Two long walls of five planks 40 x 150 mm (C24)", "Zwei Längswände aus je fünf Bohlen 40 x 150 mm (C24)")}},
        {"id": "fill", "parent": "ground", "title": t("Woody bottom layer of branches and chopped wood", "Holzige Unterlage aus Ästen und Häckselgut"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.04, "joint": {"type": "fixed"},
         "mass": {"kg": r(M_FILL, 1), "comX": L / 2, "comY": FILL_TOP / 2, "distribution": "point", "source": "authored-estimate", "reference": "seipel-hochbeet-2019"}},
        {"id": "soil", "parent": "fill", "title": t("Compost and topsoil (settled, topped up every year)", "Kompost und Oberboden (gesackt, wird jedes Jahr aufgefüllt)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.04, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 0.1},
         "mass": {"kg": r(M_SOIL, 1), "comX": L / 2, "comY": r((FILL_TOP + SOIL_TOP) / 2, 4), "distribution": "point", "source": "literature", "reference": "fll-substrate-2018"}},
        {"id": "plants", "parent": "soil", "title": t("Planting: lettuces, kale, chives, thyme, nasturtium", "Bepflanzung: Salate, Grünkohl, Schnittlauch, Thymian, Kapuzinerkresse"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.04, "joint": {"type": "fixed"},
         "mass": {"kg": M_PLANTS, "comX": 0.99, "comY": 0.777, "distribution": "point", "source": "authored-estimate", "reference": "jones-2014"}},
    ],
}

TP = [("tp-lettuce-a", 0.30, SOIL_TOP + 0.09, -0.1), ("tp-lettuce-b", 0.66, SOIL_TOP + 0.09, 0.0), ("tp-kale-1", 1.12, 1.0, -0.16), ("tp-kale-2", 1.22, 0.93, 0.18), ("tp-herbs", 1.68, SOIL_TOP + 0.12, 0.14)]
EVAP = (1.42, SOIL_TOP, -0.02)
ANCHORS = [
    {"id": "base-west", "bone": "frame", "x": TB / 2, "y": 0, "kind": "contact", "title": t("West half of the boards standing on the ground", "Westliche Hälfte der Bretter auf dem Boden"), "support": "contact", "normalDeg": 90, "footprintLengthM": TB, "footprintWidthM": 2.92, "frictionCoefficient": 0.5},
    {"id": "base-east", "bone": "frame", "x": L - TB / 2, "y": 0, "kind": "contact", "title": t("East half of the boards standing on the ground", "Östliche Hälfte der Bretter auf dem Boden"), "support": "contact", "normalDeg": 90, "footprintLengthM": TB, "footprintWidthM": 2.92, "frictionCoefficient": 0.5},
    {"id": "fill-bed", "bone": "fill", "x": L / 2, "y": 0, "kind": "contact", "title": t("Fill resting on the vole mesh and the subsoil", "Füllung auf Wühlmausgitter und Unterboden"), "support": "contact", "normalDeg": 90, "footprintLengthM": L - 2 * TB, "footprintWidthM": 2 * HW - 2 * TB, "frictionCoefficient": 0.6},
    {"id": "cap-south", "bone": "frame", "x": L / 2, "y": TOP, "z": -(HW - 0.055), "kind": "load", "title": t("Middle of the south cap where gardeners lean and sit", "Mitte der südlichen Abdeckung, wo man sich aufstützt und sitzt")},
    {"id": "cap-corner", "bone": "frame", "x": L - 0.1, "y": TOP, "z": HW - 0.055, "kind": "load", "title": t("North-east corner of the cap where the watering can is set down", "Nordostecke der Abdeckung, auf der die Gießkanne steht")},
    {"id": "soil-top", "bone": "soil", "x": 1.0, "y": SOIL_TOP, "kind": "load", "title": t("Soil surface where compost is tipped", "Erdoberfläche, auf die Kompost gekippt wird")},
    {"id": "evap-soil", "bone": "soil", "x": EVAP[0], "y": EVAP[1], "z": EVAP[2], "kind": "emitter", "title": t("Bare wet soil between the plants", "Offene nasse Erde zwischen den Pflanzen")},
] + [{"id": i, "bone": "plants", "x": x, "y": r(y), "z": z, "kind": "emitter", "title": t("Leaf canopy", "Blattwerk")} for i, x, y, z in TP]

REGION_IDS = ["boards-greyed", "board-fresh", "soil", "foliage"]


def bind(grey, fresh, soil, leaf, evap, tp):
    """🌡️ The region and emitter bindings of one pose."""
    return {"regions": {"boards-greyed": grey, "board-fresh": fresh, "soil": soil, "foliage": leaf}, "emitters": {"evaporation-soil": evap, "transpiration-plants": tp}}


B_GREY = {"exposedFraction": 0.6, "sunlitFraction": 0.2, "contact": {"fraction": 0.38, "tempC": 19}}
B_FRESH = {"exposedFraction": 0.55, "sunlitFraction": 0.4, "contact": {"fraction": 0.4, "tempC": 20}}
B_SOIL = {"exposedFraction": 0.23, "sunlitFraction": 0.12, "wettedness": 0.35, "contact": {"fraction": 0.77, "tempC": 17}}
B_LEAF = {"exposedFraction": 1, "sunlitFraction": 0.6}
CONTACTS = ["base-west", "base-east", "fill-bed"]

POSES = [
    {"id": "in-service", "title": t("In service", "Im Einsatz"), "description": t("The bed stands by its own weight on the trodden ground of the community garden, filled to 60 mm under the cap and planted with lettuces, kale, chives, thyme and a trailing nasturtium; summer afternoon sun on the south side, the soil moist from the morning watering.", "Das Beet steht durch sein Eigengewicht auf dem festgetretenen Boden des Gemeinschaftsgartens, bis 60 mm unter die Abdeckung gefüllt und mit Salat, Grünkohl, Schnittlauch, Thymian und einer rankenden Kapuzinerkresse bepflanzt; Sommernachmittagssonne auf der Südseite, die Erde vom morgendlichen Gießen feucht."),
     "bones": {}, "ground": "auto", "contacts": CONTACTS, "thermal": bind(B_GREY, B_FRESH, B_SOIL, B_LEAF, 0.4, 0.8), "loads": []},
    {"id": "maintenance", "title": t("Topped up with compost", "Mit Kompost aufgefüllt"), "description": t("Every spring the garden group makes up for what the rotting bottom layer let the soil sink: a barrow of sieved compost is tipped on and raked level, the plants are lifted and set again 50 mm higher, the bed is full to 10 mm under the top of the cap.", "Jedes Frühjahr gleicht die Gartengruppe aus, was die Erde über der verrottenden Unterlage gesackt ist: Eine Schubkarre gesiebter Kompost wird aufgekippt und eingeebnet, die Pflanzen werden herausgenommen und 50 mm höher wieder gesetzt, das Beet ist bis 10 mm unter die Oberkante der Abdeckung gefüllt."),
     "bones": {"soil": {"dy": RISE}}, "ground": "auto", "contacts": CONTACTS,
     "thermal": bind(B_GREY, B_FRESH, {"exposedFraction": 0.23, "sunlitFraction": 0.16, "wettedness": 0.55, "contact": {"fraction": 0.77, "tempC": 16}}, B_LEAF, 0.6, 0.7),
     "loads": [{"id": "compost-barrow", "kind": "imposed", "title": t("One barrow of sieved compost tipped on the soil (60 kg)", "Eine Schubkarre gesiebter Kompost auf die Erde gekippt (60 kg)"), "anchor": "soil-top", "fxN": 0, "fyN": -COMPOST_N, "source": "authored-estimate", "reference": "seipel-hochbeet-2019"}]},
    {"id": "in-use", "title": t("Watering and weeding", "Gießen und Jäten"), "description": t("A gardener leans with one hand on the south cap and weeds between the lettuces; the full watering can stands on the cap corner, the freshly watered soil is dark and evaporates in the sun.", "Eine Gärtnerin stützt sich mit einer Hand auf die südliche Abdeckung und jätet zwischen den Salaten; die volle Gießkanne steht auf der Ecke der Abdeckung, die frisch gegossene Erde ist dunkel und verdunstet in der Sonne."),
     "bones": {}, "ground": "auto", "contacts": CONTACTS,
     "thermal": bind(B_GREY, B_FRESH, {"exposedFraction": 0.23, "sunlitFraction": 0.12, "wettedness": 0.95, "contact": {"fraction": 0.77, "tempC": 17}}, {"exposedFraction": 1, "sunlitFraction": 0.55, "wettedness": 0.3}, 1, 1),
     "loads": [{"id": "hand-on-cap", "kind": "occupant", "title": t("Gardener leaning on one hand (about a third of the body weight)", "Aufgestützte Hand der Gärtnerin (etwa ein Drittel des Körpergewichts)"), "anchor": "cap-south", "fxN": 0, "fyN": -HAND_N, "source": "authored-estimate", "reference": "din-18040-3-2014"},
               {"id": "watering-can", "kind": "equipment", "title": t("Full 10 l watering can on the cap corner (11 kg)", "Volle 10-l-Gießkanne auf der Abdeckungsecke (11 kg)"), "anchor": "cap-corner", "fxN": 0, "fyN": -CAN_N, "source": "authored-estimate", "reference": "community-garden-practice"}]},
    {"id": "sitting-on-rim", "title": t("Sitting on the rim", "Auf dem Rand sitzen"), "description": t("During the break a gardener sits on the middle of the south cap, which years of sitting and leaning have polished smooth; the bowed boards below carry the load into the corner posts.", "In der Pause sitzt eine Person mitten auf der südlichen Abdeckung, die vom jahrelangen Sitzen und Aufstützen glatt poliert ist; die ausgebauchten Bretter darunter tragen die Last in die Eckpfosten."),
     "bones": {}, "ground": "auto", "contacts": CONTACTS,
     "thermal": bind({"exposedFraction": 0.52, "sunlitFraction": 0.2, "contact": {"fraction": 0.45, "tempC": 20}}, B_FRESH, B_SOIL, B_LEAF, 0.4, 0.8),
     "loads": [{"id": "sitter", "kind": "occupant", "title": t("Adult sitting on the south cap (75 kg)", "Erwachsene Person auf der südlichen Abdeckung (75 kg)"), "anchor": "cap-south", "fxN": 0, "fyN": -SITTER_N, "source": "authored-estimate", "reference": "en-1991-1-1-2002"}]},
]

ALL_S = lambda a, b: [{"anchor": c, "fromS": a, "toS": b} for c in CONTACTS]
CLIPS = [
    {"id": "maintenance", "title": t("Topping up", "Auffüllen"), "description": t("The garden group tips a barrow of sieved compost onto the settled soil and rakes it level; the surface rises 50 mm and the plants are set again on the new level.", "Die Gartengruppe kippt eine Schubkarre gesiebten Kompost auf die gesackte Erde und ebnet ihn ein; die Oberfläche steigt um 50 mm und die Pflanzen werden auf der neuen Höhe wieder gesetzt."),
     "durationS": 12, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "in-service", "ease": "smooth"}, {"t": 3, "pose": "in-service", "ease": "smooth"}, {"t": 9, "pose": "maintenance", "ease": "smooth"}, {"t": 12, "pose": "maintenance", "ease": "smooth"}],
     "contacts": ALL_S(0, 12),
     "phases": [{"id": "tipping", "fromS": 0, "toS": 3, "title": t("Compost is tipped on", "Kompost wird aufgekippt")}, {"id": "raking", "fromS": 3, "toS": 9, "title": t("Raked level, the surface rises", "Eingeebnet, die Oberfläche steigt")}, {"id": "replanted", "fromS": 9, "toS": 12, "title": t("Plants set again", "Pflanzen wieder gesetzt")}],
     "events": [{"t": 2, "kind": "load-on", "title": t("Barrow of compost tipped", "Schubkarre Kompost gekippt"), "target": "compost-barrow"}, {"t": 9, "kind": "motion", "title": t("New level, 10 mm under the top of the cap", "Neue Höhe, 10 mm unter Oberkante Abdeckung")}],
     "tracks": [{"target": "load:compost-barrow", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 2, "v": 1}, {"t": 12, "v": 1}]},
                {"target": "emitter:evaporation-soil", "ease": "smooth", "keys": [{"t": 0, "v": 0.4}, {"t": 9, "v": 0.6}, {"t": 12, "v": 0.6}]}]},
    {"id": "watering", "title": t("Watering on a summer evening", "Gießen am Sommerabend"), "description": t("The gardener sets the full can on the cap corner, leans on the south cap and waters the bed; the soil darkens, cools and gives its water back to the warm air, strongest right after the watering.", "Die Gärtnerin stellt die volle Kanne auf die Ecke der Abdeckung, stützt sich auf die südliche Abdeckung und gießt das Beet; die Erde wird dunkel, kühlt ab und gibt ihr Wasser an die warme Luft zurück, am stärksten gleich nach dem Gießen."),
     "durationS": 40, "fps": 30, "loop": False, "rootMotion": "none",
     "keys": [{"t": 0, "pose": "in-service", "ease": "smooth"}, {"t": 4, "pose": "in-use", "ease": "smooth"}, {"t": 28, "pose": "in-use", "ease": "smooth"}, {"t": 40, "pose": "in-service", "ease": "smooth"}],
     "contacts": ALL_S(0, 40),
     "phases": [{"id": "arriving", "fromS": 0, "toS": 4, "title": t("Can set down, hand on the cap", "Kanne abgestellt, Hand auf der Abdeckung")}, {"id": "watering", "fromS": 4, "toS": 16, "title": t("Watering", "Gießen")}, {"id": "evaporating", "fromS": 16, "toS": 40, "title": t("The wet soil evaporates", "Die nasse Erde verdunstet")}],
     "events": [{"t": 2, "kind": "load-on", "title": t("Watering can set on the cap", "Gießkanne auf die Abdeckung gestellt"), "target": "watering-can"}, {"t": 4, "kind": "load-on", "title": t("Gardener leans on the cap", "Gärtnerin stützt sich auf"), "target": "hand-on-cap"}, {"t": 16, "kind": "thermal", "title": t("Soil soaked, strongest evaporation", "Erde durchfeuchtet, stärkste Verdunstung")}, {"t": 28, "kind": "load-off", "title": t("Gardener leaves", "Gärtnerin geht"), "target": "hand-on-cap"}],
     "tracks": [{"target": "load:watering-can", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 2, "v": 1}, {"t": 16, "v": 0.1}, {"t": 28, "v": 0.1}, {"t": 40, "v": 0}]},
                {"target": "load:hand-on-cap", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 2, "v": 0}, {"t": 4, "v": 1}, {"t": 28, "v": 1}, {"t": 40, "v": 0}]},
                {"target": "region:soil:wettedness", "ease": "smooth", "keys": [{"t": 0, "v": 0.35}, {"t": 4, "v": 0.4}, {"t": 16, "v": 0.95}, {"t": 28, "v": 0.9}, {"t": 40, "v": 0.8}]},
                {"target": "emitter:evaporation-soil", "ease": "smooth", "keys": [{"t": 0, "v": 0.4}, {"t": 4, "v": 0.45}, {"t": 16, "v": 1}, {"t": 28, "v": 0.95}, {"t": 40, "v": 0.85}]},
                {"target": "emitter:transpiration-plants", "ease": "smooth", "keys": [{"t": 0, "v": 0.8}, {"t": 16, "v": 1}, {"t": 40, "v": 0.9}]}]},
]


def layer(i, en, de, kind, m, thick, k, rho, cp, ref="iso-10456-2007"):
    """🧶️ One region layer with its one-hour areal heat capacity rho*cp*min(d, sqrt(alpha*3600))."""
    dpen = min(thick, math.sqrt(k / (rho * cp) * 3600))
    return {"id": i, "title": t(en, de), "kind": kind, "material": m, "thicknessM": thick, "resistanceM2KW": r(thick / k, 5), "heatCapacityJM2K": round(rho * cp * dpen), "source": "literature", "reference": ref}


L_GREY = layer("larch-plank", "Larch plank 40 mm", "Lärchenbohle 40 mm", "timber", "larch-weathered", TB, 0.13, RHO_LARCH, 1600)
L_FRESH = layer("larch-plank-fresh", "Fresh larch plank 40 mm", "Frische Lärchenbohle 40 mm", "timber", "larch-fresh", TB, 0.13, RHO_LARCH, 1600)
L_SOIL = layer("topsoil", "Moist compost and topsoil", "Feuchter Kompost und Oberboden", "masonry", "soil-moist", r(SOIL_TOP - FILL_TOP), 1.0, RHO_SOIL, 1800, "monteith-unsworth-2013")

THERMAL = {
    "environment": {"airTempC": 27, "meanRadiantTempC": 31, "skyTempC": 14, "groundTempC": 34, "relativeHumidity": 0.45, "windMS": 1.2, "windDirectionDeg": 90, "solarWM2": 780, "diffuseFraction": 0.15, "pressurePa": 101325},
    "referenceEnvironment": "summer-hot-sun",
    "passengers": [],
    "operating": [],
    "regions": [
        {"id": "boards-greyed", "title": t("Greyed larch boards and cap", "Vergraute Lärchenbretter und Abdeckung"), "kind": "wall", "model": "passive", "material": "larch-weathered", "areaM2": AREA_GREY, "characteristicLengthM": WALL_H, "geometry": "vertical-plate", "skyViewFactor": 0.5, "layers": [L_GREY], "heatCapacityJM2K": L_GREY["heatCapacityJM2K"], "source": "authored-estimate", "reference": "feist-hon-1984"},
        {"id": "board-fresh", "title": t("Replaced top board in fresh larch", "Ersetztes oberstes Brett aus frischer Lärche"), "kind": "wall", "model": "passive", "material": "larch-fresh", "areaM2": AREA_FRESH, "characteristicLengthM": BH, "geometry": "vertical-plate", "skyViewFactor": 0.5, "layers": [L_FRESH], "heatCapacityJM2K": L_FRESH["heatCapacityJM2K"], "source": "authored-estimate", "reference": "feist-hon-1984"},
        {"id": "soil", "title": t("Moist soil and fill", "Feuchte Erde und Füllung"), "kind": "surface", "model": "passive", "material": "soil-moist", "areaM2": AREA_SOIL, "characteristicLengthM": 0.92, "geometry": "horizontal-plate-up", "skyViewFactor": 0.75, "layers": [L_SOIL], "heatCapacityJM2K": L_SOIL["heatCapacityJM2K"], "source": "literature", "reference": "monteith-unsworth-2013"},
        {"id": "foliage", "title": t("Leaves of the planting", "Blätter der Bepflanzung"), "kind": "foliage", "model": "leaf", "material": "leaf-green", "areaM2": AREA_LEAF, "areaBasis": "exchange", "characteristicLengthM": 0.08, "geometry": "horizontal-plate-up", "skyViewFactor": 0.85, "layers": [], "heatCapacityJM2K": 700, "leaf": {"stomatalConductanceMaxMS": 0.008, "leafAreaIndex": 2.5, "photosynthesis": "c3"}, "source": "authored-estimate", "reference": "jones-2014"},
    ],
    "emitters": [
        {"id": "evaporation-soil", "kind": "vent", "title": t("Evaporation from the wet soil", "Verdunstung der nassen Erde"), "anchor": "evap-soil", "directionDeg": 90, "diameterM": 0.6, "temperatureRiseK": 1, "vapourKgPerKg": 0.02, "region": "soil", "source": "authored-estimate", "reference": "monteith-unsworth-2013"},
        {"id": "transpiration-plants", "kind": "transpiration", "title": t("Transpiration of the leaves", "Transpiration der Blätter"), "anchor": TP[0][0], "anchors": [a[0] for a in TP], "directionDeg": 90, "diameterM": 0.3, "region": "foliage", "source": "authored-estimate", "reference": "monteith-unsworth-2013"},
    ],
    "assumptions": [
        t("Passive timber and soil surfaces with absorbed sun, long-wave exchange, convection and heat capacity; the soil is a wetted surface whose evaporation leaves through the emitter above it, the leaves are a leaf-model canopy that transpires. The bed draws no power (0 W).", "Passive Holz- und Erdflächen mit absorbierter Sonne, Langwellenaustausch, Konvektion und Wärmekapazität; die Erde ist eine benetzte Fläche, deren Verdunstung über den Emitter darüber abgeht, die Blätter sind ein transpirierendes Blattmodell. Das Beet nimmt keine Leistung auf (0 W)."),
        t("Weathered surfaces differ from new ones: larch greyed by UV and leaching absorbs about 0.62 of the sun, the replaced board in fresh yellow-red larch about 0.5 (Feist and Hon 1984, authored estimate); moist dark humus soil absorbs about 0.88 (albedo 0.12, Monteith and Unsworth 2013).", "Verwitterte Flächen unterscheiden sich von neuen: durch UV und Auswaschung vergraute Lärche absorbiert etwa 0,62 der Sonne, das ersetzte Brett aus frischer gelbroter Lärche etwa 0,5 (Feist und Hon 1984, Schätzwert); feuchte dunkle Humuserde absorbiert etwa 0,88 (Albedo 0,12, Monteith und Unsworth 2013)."),
        t("areaM2 is the total outer surface of each region's 1:50 solids: the boards and cap with both faces, the earth block with its sides against the boards and its base on the ground; the pose states how much of it meets the air (the soil only with its top, 23 %) and what it touches (boards against moist earth at 19 degC, earth against earth at 17 degC). The leaf area is an exchange area from a leaf area index of 2.5 over about 1.3 m2 of planted ground.", "areaM2 ist die gesamte Außenfläche der 1:50-Körper jeder Region: Bretter und Abdeckung mit beiden Seiten, der Erdkörper mit seinen Seiten an den Brettern und seiner Sohle auf dem Boden; die Pose sagt, wie viel davon an der Luft liegt (die Erde nur mit ihrer Oberseite, 23 %) und was sie berührt (Bretter an feuchter Erde bei 19 degC, Erde an Erde bei 17 degC). Die Blattfläche ist eine Austauschfläche aus einem Blattflächenindex von 2,5 über etwa 1,3 m2 bepflanztem Boden."),
        t("Areal heat capacity is rho*cp*min(thickness, sqrt(alpha*3600 s)): the larch takes part with 22 mm within an hour, the moist soil with 41 mm, so the watered bed stays cool under the sun while the dry greyed boards of the south side heat up.", "Die flächenbezogene Wärmekapazität ist rho*cp*min(Dicke, sqrt(alpha*3600 s)): Die Lärche nimmt binnen einer Stunde mit 22 mm teil, die feuchte Erde mit 41 mm, so dass das gegossene Beet unter der Sonne kühl bleibt, während die trockenen vergrauten Bretter der Südseite sich aufheizen."),
        t("Reference case: a German summer afternoon, 27 degC air, 780 W/m2 sun from the south-west, light breeze; wettedness 0.35 a few hours after watering, 0.95 right after it. Sunlit fractions and wettedness are scenario data of each pose and clip.", "Referenzfall: deutscher Sommernachmittag, 27 degC Luft, 780 W/m2 Sonne aus Südwest, leichter Wind; Benetzung 0,35 einige Stunden nach dem Gießen, 0,95 unmittelbar danach. Besonnte Anteile und Benetzung sind Szenariodaten jeder Pose und jedes Clips."),
    ],
}

STRUCTURE = {
    "gravityMS2": G,
    "dynamics": "quasi-static",
    "supports": CONTACTS,
    "assumptions": [
        t("The bed is freestanding by its own weight of about 1.3 t: the frame stands with the lower edges of its boards on the ground (two unilateral contacts, each the west or east end wall with the adjoining halves of the long walls, developed 2.92 x 0.04 m), the fill rests on the vole mesh and the subsoil (1.92 x 0.92 m); nothing is anchored.", "Das Beet steht frei durch sein Eigengewicht von etwa 1,3 t: Der Rahmen steht mit den Unterkanten seiner Bretter auf dem Boden (zwei einseitige Kontakte, je die westliche oder östliche Stirnwand mit den angrenzenden Hälften der Längswände, abgewickelt 2,92 x 0,04 m), die Füllung liegt auf Wühlmausgitter und Unterboden (1,92 x 0,92 m); nichts ist verankert."),
        t("What bowed the boards is the earth pressure at rest, which the sagittal model does not carry: with 14 kN/m3 and K0 = 0.5 (DIN 1055-2) it is 0.5 x 14 x 0.73^2 / 2 = 1.9 kN per metre of wall, about 0.37 kN/m on a middle plank spanning 1.82 m between the corner posts; a 40 x 150 mm C24 plank bends about 6 mm elastically under it and creeps wet to the 8-30 mm modelled (bending stress about 4 MPa, far below 24 MPa: bowed, not unsafe).", "Ausgebaucht hat die Bretter der Erdruhedruck, den das sagittale Modell nicht führt: Mit 14 kN/m3 und K0 = 0,5 (DIN 1055-2) sind es 0,5 x 14 x 0,73^2 / 2 = 1,9 kN je Meter Wand, etwa 0,37 kN/m auf einer mittleren Bohle, die 1,82 m zwischen den Eckpfosten spannt; eine Bohle 40 x 150 mm C24 biegt sich darunter elastisch etwa 6 mm und kriecht feucht auf die modellierten 8-30 mm (Biegespannung etwa 4 MPa, weit unter 24 MPa: ausgebaucht, nicht unsicher)."),
        t("Loads in use are service loads, not test loads: a gardener leaning on one hand (250 N), a full 10 l watering can (108 N), an adult sitting on the cap (75 kg) and a barrow of compost (60 kg) on the soil.", "Lasten im Gebrauch sind Gebrauchslasten, keine Prüflasten: eine aufgestützte Hand (250 N), eine volle 10-l-Gießkanne (108 N), eine auf der Abdeckung sitzende erwachsene Person (75 kg) und eine Schubkarre Kompost (60 kg) auf der Erde."),
        t("Members: the two long walls of five larch planks 40 x 150 mm (C24, E 11 GPa) as the section of the frame bone, held between four corner posts 90 x 90 mm by two stainless screws 6 x 140 mm through the post into each plank end; masses are volume times density (larch 620 kg/m3 at outdoor moisture, woody fill 450, moist soil 1200 kg/m3).", "Glieder: die zwei Längswände aus je fünf Lärchenbohlen 40 x 150 mm (C24, E 11 GPa) als Querschnitt des Rahmenknochens, zwischen vier Eckpfosten 90 x 90 mm mit je zwei Edelstahlschrauben 6 x 140 mm durch den Pfosten in jedes Bohlenende gehalten; Massen sind Volumen mal Dichte (Lärche 620 kg/m3 bei Außenfeuchte, holzige Füllung 450, feuchte Erde 1200 kg/m3)."),
    ],
    "clinical": False,
}

TAG_IDS = ["used", "park", "public-space", "garden", "timber", "larch", "softwood", "solid-wood", "weathered", "bowed", "herb", "moisture-source", "transpiration", "wet-surface", "landscaping", "outdoor"]
NEW_TAGS = {"raised-bed": t("Raised bed", "Hochbeet"), "community-garden": t("Community garden", "Gemeinschaftsgarten"), "soil": t("Soil", "Erde"), "vegetables": t("Vegetables", "Gemüse")}


def tags():
    """🏷️ The tag objects: existing ids with their catalog titles, new ids with handwritten ones."""
    with open(os.path.join(HERE, "..", "..", "tags.json"), encoding="utf-8") as f:
        known = json.load(f)
    return [{"id": i, "title": known[i]} for i in TAG_IDS[:4]] + [{"id": i, "title": ti} for i, ti in NEW_TAGS.items()] + [{"id": i, "title": known[i]} for i in TAG_IDS[4:]]


SUMMARY = t(
    "A raised bed of a German community garden, built by the garden group from untreated larch planks 40 x 150 mm between four corner posts 90 x 90 mm: 2.0 x 1.0 m, 0.79 m high to the cap board that serves as arm rest and seat, about 1.3 t with its fill of branches, compost and topsoil, planted with lettuces, kale, chives, thyme and a trailing nasturtium. Some seasons of earth pressure have bowed the long sides outwards by up to 30 mm, the larch is greyed and checked with a dark splash zone at its foot, the top board of the south side was replaced in fresh wood, one lettuce is already cut, a nasturtium has crept onto the cap; every spring the settled soil is topped up with a barrow of compost, and after watering the dark soil and the leaves give their water back to the summer air.",
    "Ein Hochbeet eines deutschen Gemeinschaftsgartens, von der Gartengruppe aus unbehandelten Lärchenbohlen 40 x 150 mm zwischen vier Eckpfosten 90 x 90 mm gebaut: 2,0 x 1,0 m, 0,79 m hoch bis zum Abdeckbrett, das als Armauflage und Sitz dient, etwa 1,3 t mit seiner Füllung aus Ästen, Kompost und Oberboden, bepflanzt mit Salat, Grünkohl, Schnittlauch, Thymian und einer rankenden Kapuzinerkresse. Einige Jahre Erddruck haben die Längsseiten um bis zu 30 mm ausgebaucht, die Lärche ist vergraut und rissig mit dunkler Spritzwasserzone am Fuß, das oberste Brett der Südseite wurde in frischem Holz ersetzt, ein Salat ist schon geschnitten, eine Kapuzinerkresse ist auf die Abdeckung gekrochen; jedes Frühjahr wird die gesackte Erde mit einer Schubkarre Kompost aufgefüllt, und nach dem Gießen geben die dunkle Erde und die Blätter ihr Wasser an die Sommerluft zurück.")

PROVENANCE = {
    "author": "Semio staffage content (used and reclaimed completion)",
    "method": "handcrafted",
    "created": "2026-12-23",
    "references": [{"id": i, "citation": c} for i, c in REFS],
    "notes": t(
        f"Type of the self-built raised beds of German community gardens (no brand): walls of five untreated larch planks 40 x 150 mm, the long ones 1.82 m and the end ones 0.82 m between four corner posts 90 x 90 x 750 mm, fixed by two stainless screws through the post into each plank end; a mitred cap 40 x 150 mm overhanging 20 mm, top at 0.79 m; no tie across the middle, which is why the long sides bowed: south 12, 24, 30, 22, 8 mm and north 8, 16, 20, 14, 5 mm from the bottom plank to the top one. Fill: 0.30 m of branches and chopped wood, then compost and topsoil to 0.73 m. Masses from the modelled 1:50 volumes: timber {V_TIMBER:.4f} m3 x 620 = {V_TIMBER * RHO_LARCH:.1f} kg plus screws {M_SCREWS} kg, woody fill {V_FILL:.3f} m3 x 450 = {M_FILL:.1f} kg, soil {V_SOIL:.3f} m3 x 1200 = {M_SOIL:.1f} kg, plants {M_PLANTS} kg, total {M_TOTAL:.1f} kg. The dimpled membrane inside the boards and the vole mesh under the fill are hidden and not modelled. All numbers are literature or authored estimates; nothing is measured.",
        f"Typ der selbstgebauten Hochbeete deutscher Gemeinschaftsgärten (ohne Marke): Wände aus je fünf unbehandelten Lärchenbohlen 40 x 150 mm, die langen 1,82 m und die kurzen 0,82 m zwischen vier Eckpfosten 90 x 90 x 750 mm, mit je zwei Edelstahlschrauben durch den Pfosten in jedes Bohlenende befestigt; eine auf Gehrung geschnittene Abdeckung 40 x 150 mm mit 20 mm Überstand, Oberkante 0,79 m; kein Zugband in der Mitte, weshalb die Längsseiten ausgebaucht sind: Süd 12, 24, 30, 22, 8 mm und Nord 8, 16, 20, 14, 5 mm von der untersten zur obersten Bohle. Füllung: 0,30 m Äste und Häckselgut, darüber Kompost und Oberboden bis 0,73 m. Massen aus den modellierten 1:50-Volumen: Holz {V_TIMBER:.4f} m3 x 620 = {V_TIMBER * RHO_LARCH:.1f} kg plus Schrauben {M_SCREWS} kg, holzige Füllung {V_FILL:.3f} m3 x 450 = {M_FILL:.1f} kg, Erde {V_SOIL:.3f} m3 x 1200 = {M_SOIL:.1f} kg, Pflanzen {M_PLANTS} kg, zusammen {M_TOTAL:.1f} kg. Die Noppenbahn hinter den Brettern und das Wühlmausgitter unter der Füllung sind verdeckt und nicht modelliert. Alle Zahlen sind Literatur- oder Schätzwerte; nichts ist gemessen."),
}


def shape(i, bone, role, z, filled, tone, geom, kw=GREY, **more):
    """✏️ One 2D shape."""
    s = {"id": i, "bone": bone, "role": role, "z": z, "filled": filled, "tone": tone}
    s.update(geom)
    s.update(kw)
    s.update(more)
    return s


def poly(points, closed=True):
    """🔺️ Poly geometry."""
    return {"kind": "poly", "points": pts(points), "closed": closed}


def rect(x, y, w, h):
    """⬛️ Rect geometry."""
    return {"kind": "rect", "x": r(x), "y": r(y), "w": r(w), "h": r(h)}


def ell(cx, cy, rx, ry):
    """⚪️ Ellipse geometry."""
    return {"kind": "ellipse", "cx": r(cx), "cy": r(cy), "rx": r(rx), "ry": r(ry)}


def path(segments):
    """〰️ Path geometry of open strokes."""
    return {"kind": "path", "d": " ".join("M " + " L ".join(f"{r(a)} {r(b)}" for a, b in seg) for seg in segments)}


def soil_side(view, pen, x0=TB, z0=HW - TB, y0=FILL_TOP):
    """🌱️ The soil behind the boards in a side view."""
    return shape("soil", "soil", "body", 0.3, True, T_SOIL, rect(x0, y0, L - 2 * x0, SOIL_TOP - y0) if view == "elevation" else rect(-z0, y0, 2 * z0, SOIL_TOP - y0), SOIL, penMm=pen)


def decisions(silhouette, retained, merged, omitted, thin, hatching, styles):
    """📝️ The eight decision texts of a representation."""
    return {"silhouette": silhouette, "retained": retained, "merged": merged, "omitted": omitted, "thinElements": thin, "hatching": hatching, "styles": styles,
            "overlays": t("Every shape carries one region (boards-greyed, board-fresh, soil or foliage) and its material, so the thermal view paints the greyed larch, the fresh board, the wet soil and the leaves apart.", "Jede Form trägt eine Region (boards-greyed, board-fresh, soil oder foliage) und ihr Material, so dass die thermische Ansicht vergraute Lärche, frisches Brett, nasse Erde und Blätter getrennt färbt.")}


HATCH_GRAIN = {"id": "grain", "title": t("Weathered grain", "Verwitterte Maserung"), "pattern": "lines", "angleDeg": 0, "spacingMm": 0.55, "penMm": 0.1}
HATCH_SOIL = {"id": "soil-stipple", "title": t("Soil", "Erde"), "pattern": "stipple", "angleDeg": 0, "spacingMm": 0.8, "penMm": 0.13}
JIT = [0.0, 7.0, -9.0, 4.0, -5.0, 11.0, -3.0, 8.0, -11.0, 2.0, 6.0, -7.0]
HEADS = [("a1", 0.30, -0.20, 20.0, 1.0), ("a2", 0.31, 0.01, 65.0, 0.92), ("b1", 0.66, -0.21, 40.0, 0.95), ("b2", 0.65, 0.0, 5.0, 1.05), ("b3", 0.67, 0.21, 80.0, 0.9)]
STUMP = (0.30, 0.22)
KALES = [("1", 1.10, -0.16, 0.98, 0.02, 9, 1.0, 10.0), ("2", 1.24, 0.19, 0.91, -0.025, 7, 0.85, 75.0)]
STAKE = ((1.135, 0.56, -0.125), (1.142, 1.142, -0.128))
TUFTS = [("1", 1.62, 0.24, 9, 1.0), ("2", 1.75, 0.05, 7, 0.85)]
THYME = (1.70, -0.25)
VINE_ROOT = (1.86, SOIL_TOP, -0.03)
VINES = [("1", [(1.93, 0.775, -0.12), (1.985, 0.8, -0.2)]), ("2", [(1.94, 0.78, 0.06), (1.99, 0.8, 0.14)]), ("3", [(1.8, 0.745, -0.1)])]
DISCS = [(1.985, 0.806, -0.2, 0.045, 200.0, 22.0), (1.955, 0.796, -0.15, 0.04, 140.0, 28.0), (1.99, 0.806, 0.14, 0.045, 330.0, 20.0), (1.955, 0.796, 0.09, 0.035, 60.0, 30.0), (1.9, 0.775, -0.07, 0.04, 100.0, 25.0), (1.8, 0.755, -0.1, 0.04, 250.0, 18.0), (1.9, 0.775, 0.02, 0.035, 10.0, 32.0), (1.83, 0.76, -0.07, 0.03, 300.0, 24.0), (1.86, 0.765, -0.03, 0.035, 170.0, 15.0)]
LETTUCE_W = [0.5, 0.88, 1.0, 0.86, 0.5]
STRAP_W = [0.45, 0.8, 1.0, 0.92, 0.6]
H = 1.15


def closed(vertices, triangles):
    """🧿️ Orients a closed triangle mesh outward by its signed volume."""
    vol = sum(a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0]) for a, b, c in ((vertices[i], vertices[j], vertices[k]) for i, j, k in triangles))
    return triangles if vol > 0 else [[i, k, j] for i, j, k in triangles]


def polyhedron(i, tone, vertices, triangles):
    """💎️ A polyhedron solid of the planting."""
    v = [[r(a) for a in p] for p in vertices]
    return {"id": i, "kind": "polyhedron", "bone": "plants", "material": "leaf-green", "role": "body", "tone": tone, "vertices": v, "triangles": closed(v, triangles)}


def rings_mesh(first, rings, last):
    """🕸️ Triangles of a spindle: a first point, rings of equal size and a last point."""
    m = len(rings[0])
    vertices = [first] + [p for ring in rings for p in ring] + [last]
    tris = [[0, 1 + k, 1 + (k + 1) % m] for k in range(m)]
    for j in range(len(rings) - 1):
        a, b = 1 + j * m, 1 + (j + 1) * m
        for k in range(m):
            tris += [[a + k, b + k, b + (k + 1) % m], [a + k, b + (k + 1) % m, a + (k + 1) % m]]
    a, end = 1 + (len(rings) - 1) * m, len(vertices) - 1
    tris += [[a + (k + 1) % m, a + k, end] for k in range(m)]
    return vertices, tris


def blade(i, tone, base, az, el, length, width, thick, droop, cup, widths):
    """🍃️ One leaf blade: a midrib that starts at `base` towards azimuth `az` (degrees from +x to +z) at `el` above the horizon and droops by `droop` to its tip; diamond sections, margins lifted by `cup`. Returns the solid and its midrib."""
    hx, hz = math.cos(math.radians(az)), math.sin(math.radians(az))
    n = len(widths)
    pos, rib, rings = list(base), [tuple(base)], []
    for j in range(1, n + 2):
        a = math.radians(el - droop * (j - 0.5) / (n + 1))
        step = length / (n + 1)
        pos = [pos[0] + step * math.cos(a) * hx, pos[1] + step * math.sin(a), pos[2] + step * math.cos(a) * hz]
        rib.append(tuple(pos))
        if j <= n:
            nx, ny, nz = -math.sin(a) * hx, math.cos(a), -math.sin(a) * hz
            half, lift = width * widths[j - 1] / 2, cup * widths[j - 1]
            rings.append([[pos[0] - hz * half + nx * lift, pos[1] + ny * lift, pos[2] + hx * half + nz * lift], [pos[0] + nx * thick / 2, pos[1] + ny * thick / 2, pos[2] + nz * thick / 2],
                          [pos[0] + hz * half + nx * lift, pos[1] + ny * lift, pos[2] - hx * half + nz * lift], [pos[0] - nx * thick / 2, pos[1] - ny * thick / 2, pos[2] - nz * thick / 2]])
    vertices, tris = rings_mesh(list(base), rings, pos)
    return polyhedron(i, tone, vertices, tris), rib


def lump(i, tone, cx, cz, y0, levels, apex, jit, sx=1.0, sz=1.0, lean=(0.0, 0.0)):
    """🌳️ An irregular leafy mass: rings of `len(jit)` points at the `levels` (height, radius), each radius scaled by its jitter, leaning by `lean` at the apex."""
    m = len(jit)
    rings = [[[cx + lean[0] * h / apex + sx * rad * jit[(k + j) % m] * math.cos(2 * math.pi * k / m), y0 + h, cz + lean[1] * h / apex + sz * rad * jit[(k + 2 * j) % m] * math.sin(2 * math.pi * k / m)] for k in range(m)] for j, (h, rad) in enumerate(levels)]
    vertices, tris = rings_mesh([cx, y0 - 0.02, cz], rings, [cx + lean[0], y0 + apex, cz + lean[1]])
    return polyhedron(i, tone, vertices, tris)


def disc(i, tone, c, rad, az, tilt, thick):
    """🪷️ A round nasturtium leaf: an eight-sided lens of radius `rad` whose face tilts by `tilt` towards azimuth `az`."""
    hx, hz = math.cos(math.radians(az)), math.sin(math.radians(az))
    ct, st = math.cos(math.radians(tilt)), math.sin(math.radians(tilt))
    normal = [st * hx, ct, st * hz]
    e1 = [ct * hx, -st, ct * hz]
    e2 = [-hz, 0.0, hx]
    ring = [[c[n] + rad * (math.cos(math.pi * k / 4) * e1[n] + math.sin(math.pi * k / 4) * e2[n]) for n in range(3)] for k in range(8)]
    vertices, tris = rings_mesh([c[n] - normal[n] * thick / 2 for n in range(3)], [ring], [c[n] + normal[n] * thick / 2 for n in range(3)])
    return polyhedron(i, tone, vertices, tris)


def rod(i, tone, p0, p1, rad):
    """🎋️ A slender rod of the planting: a chive blade, a vine or the stake."""
    return {"id": i, "kind": "capsule", "bone": "plants", "material": "leaf-green", "role": "detail", "tone": tone, "slender": True, "p0": [r(a) for a in p0], "p1": [r(a) for a in p1], "r0": rad, "r1": rad}


def planting(scale):
    """🌿️ The planting of one scale: filled solids, slender rods and the midribs of the leaves, each modelled for the smallest feature of that scale."""
    solids, rods, ribs = [], [], []
    if scale <= 100:
        fine = scale == 50
        thick = 0.008 if fine else 0.015
        for name, x, z, turn, k in HEADS:
            solids.append(ellipsoid(f"lettuce-{name}-heart", "plants", "leaf-green", T_LETTUCE + 0.1, (0.045 * k, 0.05 * k, 0.045 * k), (x, SOIL_TOP + 0.03, z)))
            outer = 6 if fine else 5
            for n in range(outer):
                az = turn + 360.0 * n / outer + JIT[(n + len(name) + int(turn)) % 12]
                s, rib = blade(f"lettuce-{name}-leaf-{n + 1}", T_LETTUCE, (x + 0.015 * math.cos(math.radians(az)), SOIL_TOP + 0.012, z + 0.015 * math.sin(math.radians(az))), az, 26 + JIT[(n + 3) % 12] * 0.6, (0.145 + JIT[n] * 0.001) * k, (0.125 if fine else 0.14) * k, thick, 38 + JIT[(n + 5) % 12], 0.03, LETTUCE_W if fine else LETTUCE_W[1:4])
                solids.append(s)
                ribs.append(rib)
            if fine:
                for n in range(4):
                    az = turn + 40 + 90.0 * n + JIT[(n + 7) % 12]
                    s, rib = blade(f"lettuce-{name}-inner-{n + 1}", T_LETTUCE + 0.06, (x, SOIL_TOP + 0.03, z), az, 62 + JIT[n + 2], 0.105 * k, 0.09 * k, thick, 24, 0.025, LETTUCE_W)
                    solids.append(s)
                    ribs.append(rib)
        for name, x, z, top, lean, count, k, turn in KALES:
            crown = (x + lean, top, z + lean * 0.6)
            solids.append({"id": f"kale-{name}-stem", "kind": "capsule", "bone": "plants", "material": "leaf-green", "role": "body", "tone": T_CHARD - 0.08, "p0": [x, SOIL_TOP - 0.03, z], "p1": [r(a) for a in crown], "r0": 0.016 if fine else 0.018, "r1": 0.012 if fine else 0.016})
            leaves = count if fine else (count + 1) // 2
            for n in range(leaves):
                f = n / (leaves - 1)
                az = turn + 137.5 * n
                start = (x + lean * (0.55 + 0.45 * f), SOIL_TOP + (top - SOIL_TOP) * (0.55 + 0.45 * f), z + lean * 0.6 * (0.55 + 0.45 * f))
                s, rib = blade(f"kale-{name}-leaf-{n + 1}", T_CHARD + 0.04 * (n % 3), start, az, 2 + 62 * f + JIT[(n + 4) % 12] * 0.5, (0.27 - 0.07 * f) * k, (0.085 if fine else 0.11) * k, thick, 52 - 26 * f, 0.022, STRAP_W if fine else STRAP_W[1:4])
                solids.append(s)
                ribs.append(rib)
        rods.append(rod("stake", 0.3, STAKE[0], STAKE[1], 0.008))
        for name, x, z, count, k in TUFTS:
            solids.append(ellipsoid(f"chives-{name}-base", "plants", "leaf-green", T_HERB, (0.035 * k, 0.03, 0.035 * k), (x, SOIL_TOP + 0.01, z)))
            blades = count if fine else (count + 1) // 2
            for n in range(blades):
                az, out = math.radians(40.0 * n * 9 / blades + 15 * len(name)), math.radians(6 + (31 * n) % 30)
                length = (0.22 + 0.01 * ((7 * n) % 8)) * k
                rods.append(rod(f"chives-{name}-blade-{n + 1}", T_HERB - 0.05, (x, SOIL_TOP + 0.01, z), (x + length * math.sin(out) * math.cos(az), SOIL_TOP + 0.01 + length * math.cos(out), z + length * math.sin(out) * math.sin(az)), 0.003))
        solids.append(ellipsoid("thyme", "plants", "leaf-green", T_HERB, (0.12, 0.05, 0.1), (THYME[0], SOIL_TOP + 0.025, THYME[1])))
        if fine:
            solids.append(ellipsoid("thyme-lobe-1", "plants", "leaf-green", T_HERB + 0.04, (0.07, 0.04, 0.06), (THYME[0] + 0.09, SOIL_TOP + 0.02, THYME[1] + 0.05)))
            solids.append(ellipsoid("thyme-lobe-2", "plants", "leaf-green", T_HERB - 0.04, (0.06, 0.045, 0.07), (THYME[0] - 0.08, SOIL_TOP + 0.022, THYME[1] + 0.04)))
        for name, way in VINES:
            line = [VINE_ROOT] + way
            for n in range(len(line) - 1):
                rods.append(rod(f"vine-{name}-{n + 1}", T_HERB - 0.1, line[n], line[n + 1], 0.002))
        for n, (x, y, z, rad, az, tilt) in enumerate(DISCS if fine else DISCS[::2]):
            solids.append(disc(f"nasturtium-leaf-{n + 1}", T_HERB + 0.08, (x, y + (0.0 if fine else 0.004), z), rad if fine else rad * 1.25, az, tilt, 0.008 if fine else 0.017))
    elif scale == 200:
        for name, x, z, turn, k in HEADS:
            solids.append(lump(f"lettuce-{name}", T_LETTUCE, x, z, SOIL_TOP, [(0.0, 0.06 * k), (0.05, 0.15 * k), (0.1, 0.11 * k)], 0.13, [1.0, 0.68, 1.05, 0.7, 0.95, 0.66, 1.08, 0.72, 1.0, 0.7]))
        for name, x, z, top, lean, count, k, turn in KALES:
            solids.append(lump(f"kale-{name}", T_CHARD, x, z, SOIL_TOP, [(0.0, 0.04), (0.14 * k, 0.07), (0.27 * k, 0.24 * k), (0.36 * k, 0.15 * k)], H - SOIL_TOP if name == "1" else 0.34, [1.0, 0.6, 1.1, 0.72, 0.9, 0.55, 1.12, 0.7], lean=(lean * 2, lean)))
        for name, x, z, count, k in TUFTS:
            solids.append(lump(f"chives-{name}", T_HERB, x, z, SOIL_TOP, [(0.0, 0.04), (0.14 * k, 0.085 * k), (0.23 * k, 0.07 * k)], 0.29 * k, [1.0, 0.7, 1.1, 0.75, 0.95, 0.65]))
        solids.append(lump("trailing-herbs", T_HERB + 0.06, 1.84, -0.12, SOIL_TOP, [(0.0, 0.1), (0.06, 0.17), (0.11, 0.1)], 0.14, [1.0, 0.72, 1.08, 0.7, 0.92, 0.78, 1.05, 0.68], sx=0.95, sz=1.4))
    else:
        solids.append(lump("salad-1", T_LETTUCE, 0.31, -0.08, SOIL_TOP, [(0.0, 0.17), (0.12, 0.2), (0.22, 0.14)], 0.27, [1.0, 0.72, 1.06, 0.76, 0.95, 0.7, 1.08, 0.78], sz=1.5))
        solids.append(lump("salad-2", T_LETTUCE, 0.66, 0.02, SOIL_TOP, [(0.0, 0.17), (0.13, 0.21), (0.23, 0.13)], 0.29, [0.95, 0.75, 1.08, 0.7, 1.0, 0.78, 1.04, 0.72], sz=1.7))
        solids.append(lump("kale-1", T_CHARD, 1.10, -0.14, SOIL_TOP, [(0.0, 0.12), (0.2, 0.24), (0.33, 0.17)], H - SOIL_TOP, [1.0, 0.7, 1.1, 0.74, 0.92, 0.68, 1.08, 0.76], lean=(0.04, 0.02)))
        solids.append(lump("kale-2", T_CHARD, 1.3, 0.17, SOIL_TOP, [(0.0, 0.12), (0.17, 0.21), (0.28, 0.14)], 0.35, [0.95, 0.72, 1.06, 0.7, 1.0, 0.76, 1.1, 0.7], lean=(-0.04, 0.02)))
        solids.append(lump("herbs", T_HERB, 1.72, 0.03, SOIL_TOP, [(0.0, 0.14), (0.13, 0.19), (0.22, 0.12)], 0.28, [1.0, 0.74, 1.08, 0.7, 0.94, 0.78, 1.05, 0.72], sz=1.6))
    return solids, rods, ribs


PLANTING = {}


def flat(p, view):
    """📽️ A point of the planting on the paper of a view."""
    return (p[0], p[1]) if view == "elevation" else (p[2], p[1]) if view == "front" else (p[0], p[2])


def plant2d(scale, view, pen):
    """🌿️ The planting of one scale in one view: its filled solids as one body shape, its rods as strokes, at 1:50 the midribs of the leaves."""
    solids, rods, ribs = PLANTING[scale]
    z = 4 if view == "plan" else 0.5
    out = [shape("planting", "plants", "body", z, True, T_LETTUCE - 0.06, {"kind": "body", "of": [s["id"] for s in solids]}, LEAF, penMm=pen)]
    if rods:
        out.append(shape("rods", "plants", "detail", z + 0.1, False, 0.25, path([[flat(s["p0"], view), flat(s["p1"], view)] for s in rods]), LEAF))
    if scale == 50:
        out.append(shape("midribs", "plants", "texture", z + 0.2, False, 0.2, path([[flat(p, view) for p in rib[:-1]] for rib in ribs]), LEAF))
        if view == "plan":
            out.append(shape("lettuce-stump", "plants", "texture", 2.5, False, 0.15, ell(STUMP[0], STUMP[1], 0.02, 0.02), SOIL))
    return out


SPLASH = [(0.0, 0.0), (L, 0.0), (L, 0.07), (1.82, 0.1), (1.6, 0.075), (1.36, 0.115), (1.1, 0.085), (0.84, 0.12), (0.6, 0.08), (0.35, 0.11), (0.14, 0.085), (0.0, 0.1)]
CHECKS = [[(0.22, 0.21), (0.61, 0.205)], [(0.9, 0.08), (1.3, 0.085)], [(1.25, 0.37), (1.72, 0.365)], [(0.4, 0.52), (0.78, 0.515)], [(1.05, 0.53), (1.4, 0.54)], [(0.16, 0.39), (0.44, 0.395)], [(1.5, 0.22), (1.86, 0.225)]]


def screws(points, d=0.008):
    """🔩️ Short strokes for screw heads."""
    return path([[(a - d, b), (a + d, b)] for a, b in points])


def post_shapes(view, tone, pen):
    """🪵️ The corner posts in a side view."""
    return [shape(f"post-{n}", "frame", "body", 1.1, True, tone, rect(a, 0, POST, WALL_H), penMm=pen) for n, a in ((("west", 0.0), ("east", L - POST)) if view == "elevation" else (("south", -HW), ("north", HW - POST)))]


def rep50():
    """🖨️ The 1:50 drawings."""
    row_y = [k * BH for k in range(ROWS)]
    span = L - 2 * POST
    elev = [soil_side("elevation", 0.25)] + plant2d(50, "elevation", 0.25) + [shape(f"board-south-{k + 1}", "frame", "body", 1 + 0.01 * k, True, T_FRESH if k == FRESH_ROW else T_GREY - 0.03 * (k % 2), rect(POST, row_y[k], span, BH), FRESH if k == FRESH_ROW else GREY, hatch="grain", penMm=0.35) for k in range(ROWS)] \
        + post_shapes("elevation", T_GREY - 0.1, 0.35) + [
        shape("cap-south", "frame", "body", 1.2, True, T_CAP, rect(-CAP_OUT, WALL_H, WIDTH, CAP_T), hatch="grain"),
        shape("splash-zone", "frame", "detail", 1.3, True, T_ALGAE, poly(SPLASH), penMm=0.13),
        shape("checks", "frame", "texture", 1.4, False, 0.2, path(CHECKS + [[(0.03, 0.12), (0.035, 0.5)], [(0.06, 0.3), (0.055, 0.68)], [(1.95, 0.08), (1.955, 0.42)], [(1.975, 0.36), (1.97, 0.7)]])),
        shape("screw-heads", "frame", "texture", 1.5, False, 0.15, screws([(x, y + d) for x in (0.045, L - 0.045) for y in row_y for d in (0.045, 0.105)])),
        shape("bow-shadow", "frame", "texture", 1.55, False, 0.3, path([[(0.55, row_y[k] + 0.004), (1.45, row_y[k] + 0.004)] for k in (2, 3)] + [[(0.7, WALL_H - 0.004), (1.3, WALL_H - 0.004)]])),
        shape("cap-wear", "frame", "texture", 1.6, False, 0.25, path([[(0.72, TOP - 0.006), (1.3, TOP - 0.006)]])),
    ]
    front = [soil_side("front", 0.25)] + plant2d(50, "front", 0.25) + [shape(f"bulge-{k + 1}", "frame", "body", 0.9 + 0.01 * k, True, T_FRESH if k == FRESH_ROW else T_GREY - 0.08, rect(-HW - BOW_S[k] + INSET_S[k], row_y[k], BOW_S[k] - INSET_S[k] + 0.02, BH), FRESH if k == FRESH_ROW else GREY, penMm=0.25) for k in range(ROWS)] \
        + [shape(f"bulge-north-{k + 1}", "frame", "body", 0.9 + 0.01 * k, True, T_GREY - 0.08, rect(HW - 0.02, row_y[k], BOW_N[k] - INSET_N[k] + 0.02, BH), penMm=0.25) for k in range(ROWS)] \
        + [shape(f"board-east-{k + 1}", "frame", "body", 1 + 0.01 * k, True, T_GREY - 0.03 * (k % 2), rect(-HW + POST, row_y[k], 2 * HW - 2 * POST, BH), hatch="grain", penMm=0.35) for k in range(ROWS)] + post_shapes("front", T_GREY - 0.1, 0.35) + [
        shape("cap-east", "frame", "body", 1.2, True, T_CAP, rect(-HW - CAP_OUT, WALL_H, 2 * HW + 2 * CAP_OUT, CAP_T), hatch="grain"),
        shape("splash-zone", "frame", "detail", 1.3, True, T_ALGAE, poly([(-HW, 0), (HW, 0), (HW, 0.11), (0.3, 0.08), (0.05, 0.1), (-0.22, 0.07), (-HW, 0.09)]), penMm=0.13),
        shape("checks", "frame", "texture", 1.4, False, 0.2, path([[(-0.3, 0.215), (0.05, 0.22)], [(0.1, 0.38), (0.36, 0.375)], [(-0.36, 0.53), (-0.08, 0.525)], [(-0.46, 0.1), (-0.455, 0.55)], [(0.45, 0.25), (0.455, 0.7)]])),
        shape("screw-heads", "frame", "texture", 1.5, False, 0.15, screws([(z, y + d) for z in (-HW + 0.045, HW - 0.045) for y in row_y for d in (0.06, 0.09)])),
    ]
    plan = [
        shape("wall-south", "frame", "body", 1, True, T_GREY - 0.08, poly([(u, w) for w, u in band(-1, max(BOW_S))]), penMm=0.25),
        shape("wall-north", "frame", "body", 1.01, True, T_GREY - 0.08, poly([(u, w) for w, u in band(1, max(BOW_N))]), penMm=0.25),
        shape("soil", "soil", "body", 2, True, T_SOIL, rect(TB, -HW + TB, L - 2 * TB, 2 * HW - 2 * TB), SOIL, hatch="soil-stipple", penMm=0.25),
    ] + [shape(f"cap-{n}", "frame", "body", 3, True, T_CAP, poly([(u, w) for w, u in p]), hatch="grain", penMm=0.35) for n, p in CAPS.items()] + [
        shape("mitre-gap", "frame", "texture", 3.1, False, 0.1, path([[(L + CAP_OUT, -HW - CAP_OUT), (L + CAP_OUT - CAP_W, -HW - CAP_OUT + CAP_W)]]), penMm=0.25),
        shape("cap-screws", "frame", "texture", 3.2, False, 0.15, screws([(x, z) for x in (0.045, 0.7, 1.3, L - 0.045) for z in (-HW + 0.045, HW - 0.045)] + [(x, z) for x in (0.045, L - 0.045) for z in (-0.2, 0.2)])),
        shape("cap-wear", "frame", "texture", 3.3, False, 0.3, path([[(0.72, -HW + 0.03), (1.3, -HW + 0.03)], [(0.8, -HW + 0.07), (1.22, -HW + 0.07)]])),
    ] + plant2d(50, "plan", 0.25)
    return {"status": "authored", "denominator": 50, "validRange": {"minDenominator": 20, "maxDenominator": 75},
            "pens": {"body": 0.5, "detail": 0.25, "texture": 0.13, "glazing": None, "ground": 0.7}, "hatches": [HATCH_GRAIN, HATCH_SOIL],
            "geometry": {"elevation": elev, "front": front, "plan": plan},
            "decisions": decisions(
                t("Bed 41 x 16 mm on paper, plank by plank. Elevation (the sunny south side): two corner posts 90 x 90 mm and between them five planks 40 x 150 mm, the top one in fresh wood, the cap over them; checks in planks and posts, two screw heads per plank end on the posts, shadow lines under the planks that bow out most, the dark splash zone creeping up from the ground and the polished stretch of the cap. Over the rim the planting as it is modelled, leaf by leaf: five lettuce rosettes, two kale plants on their stems with a stake, two chive tufts, a thyme cushion and a nasturtium trailing onto the east cap. Front (east end): the end planks between the posts, beside the posts the long planks standing out by their bow, up to 30 mm on the south and 20 mm on the north. Plan: the mitred cap with one mitre opened, the soil in it, the south wall bulging 10 mm past the cap in the middle, the rosettes with their midribs and the stump of the sixth lettuce.", "Beet 41 x 16 mm auf dem Papier, Bohle für Bohle. Ansicht (die sonnige Südseite): zwei Eckpfosten 90 x 90 mm und dazwischen fünf Bohlen 40 x 150 mm, die oberste aus frischem Holz, darüber die Abdeckung; Risse in Bohlen und Pfosten, zwei Schraubenköpfe je Bohlenende auf den Pfosten, Schattenlinien unter den am stärksten ausgebauchten Bohlen, die dunkle Spritzwasserzone vom Boden herauf und die blank polierte Strecke der Abdeckung. Über dem Rand die Bepflanzung, wie sie modelliert ist, Blatt für Blatt: fünf Salatrosetten, zwei Grünkohlpflanzen auf ihren Strünken mit einem Stab, zwei Schnittlauchhorste, ein Thymianpolster und eine Kapuzinerkresse, die auf die östliche Abdeckung rankt. Vorderansicht (Ostende): die Stirnbohlen zwischen den Pfosten, neben den Pfosten die langen Bohlen, die um ihre Ausbauchung vorstehen, bis 30 mm im Süden und 20 mm im Norden. Draufsicht: die auf Gehrung geschnittene Abdeckung mit einer geöffneten Gehrung, darin die Erde, die Südwand, die in der Mitte 10 mm über die Abdeckung hinaus baucht, die Rosetten mit ihren Mittelrippen und der Strunk des sechsten Salats."),
                t("Every plank and its own bow, the fresh board, the cap and its mitres, each plant, the cut lettuce.", "Jede Bohle mit ihrer eigenen Ausbauchung, das frische Brett, die Abdeckung mit ihren Gehrungen, jede Pflanze, der geschnittene Salat."),
                t("The filled plant solids are drawn as one body shape, the projection of the model in each view, so leaves that overlap share one outline; chive blades, vines and the stake are strokes on their axes, the leaf midribs texture strokes.", "Die gefüllten Pflanzenkörper sind als eine Körperform gezeichnet, die Projektion des Modells in jeder Ansicht, so dass sich überdeckende Blätter einen Umriss teilen; Schnittlauchhalme, Ranken und der Stab sind Striche auf ihren Achsen, die Mittelrippen Texturstriche."),
                t("The dimpled membrane behind the planks, the vole mesh, the screw shanks and the woody bottom layer of the fill (all hidden).", "Die Noppenbahn hinter den Bohlen, das Wühlmausgitter, die Schraubenschäfte und die holzige Unterlage der Füllung (alles verdeckt)."),
                t("Plank joints are the edges of the filled planks; checks, screw heads, leaf ribs and chive blades are strokes of 0.13 mm, the opened mitre a 0.25 mm stroke.", "Bohlenfugen sind die Kanten der gefüllten Bohlen; Risse, Schraubenköpfe, Blattrippen und Schnittlauchhalme sind Striche von 0,13 mm, die geöffnete Gehrung ein Strich von 0,25 mm."),
                t("Weathered grain lines every 0.55 mm along the planks and the cap; soil stipple every 0.8 mm.", "Verwitterte Maserungslinien alle 0,55 mm entlang der Bohlen und der Abdeckung; Erdpunktierung alle 0,8 mm."),
                t("Greyed larch 0.6, cap 0.66, fresh board 0.84, splash zone 0.4, soil dark 0.28, planting 0.52.", "Vergraute Lärche 0,6, Abdeckung 0,66, frisches Brett 0,84, Spritzwasserzone 0,4, Erde dunkel 0,28, Bepflanzung 0,52."))}


def rep100():
    """🖨️ The 1:100 drawings."""
    row_y = [k * BH for k in range(ROWS)]
    span = L - 2 * POST
    elev = [soil_side("elevation", 0.18)] + plant2d(100, "elevation", 0.18) + [shape(f"board-south-{k + 1}", "frame", "body", 1 + 0.01 * k, True, T_FRESH if k == FRESH_ROW else T_GREY - 0.03 * (k % 2), rect(POST, row_y[k], span, BH), FRESH if k == FRESH_ROW else GREY, penMm=0.18) for k in range(ROWS)] \
        + post_shapes("elevation", T_GREY - 0.1, 0.25) + [
        shape("cap-south", "frame", "body", 1.2, True, T_CAP, rect(-CAP_OUT, WALL_H, WIDTH, CAP_T)),
        shape("splash-zone", "frame", "detail", 1.3, True, T_ALGAE, poly([(0, 0), (L, 0), (L, 0.08), (1.4, 0.11), (0.8, 0.09), (0.3, 0.11), (0, 0.09)]), penMm=0.1),
    ]
    front = [soil_side("front", 0.18)] + plant2d(100, "front", 0.18) + [shape(f"bulge-{k + 1}", "frame", "body", 0.9 + 0.01 * k, True, T_FRESH if k == FRESH_ROW else T_GREY - 0.08, rect(-HW - S100[k], row_y[k], S100[k] + 0.02, BH), FRESH if k == FRESH_ROW else GREY, penMm=0.18) for k in range(ROWS) if S100[k] > 0] \
        + [shape(f"bulge-north-{k + 1}", "frame", "body", 0.9 + 0.01 * k, True, T_GREY - 0.08, rect(HW - 0.02, row_y[k], N100[k] + 0.02, BH), penMm=0.18) for k in range(ROWS) if N100[k] > 0] + [
        shape("wall-east", "frame", "body", 1, True, T_GREY, rect(-HW + POST, 0, 2 * HW - 2 * POST, WALL_H)),
        shape("plank-joints", "frame", "detail", 1.05, False, 0.3, path([[(-HW + POST, k * BH), (HW - POST, k * BH)] for k in range(1, ROWS)]))] + post_shapes("front", T_GREY - 0.1, 0.25) + [
        shape("cap-east", "frame", "body", 1.2, True, T_CAP, rect(-HW - CAP_OUT, WALL_H, 2 * HW + 2 * CAP_OUT, CAP_T)),
    ]
    plan = [
        shape("wall-south", "frame", "body", 1, True, T_GREY - 0.08, poly([(u, w) for w, u in band(-1, max(S100), 6)])),
        shape("cap", "frame", "body", 2, True, T_CAP, rect(-CAP_OUT, -HW - CAP_OUT, WIDTH, 2 * HW + 2 * CAP_OUT)),
        shape("soil", "soil", "body", 3, True, T_SOIL, rect(0.13, -CIN, L - 0.26, 2 * CIN), SOIL, hatch="soil-stipple"),
        shape("mitres", "frame", "detail", 3.1, False, 0.3, path([[(-CAP_OUT, -HW - CAP_OUT), (0.13, -CIN)], [(L + CAP_OUT, -HW - CAP_OUT), (L - 0.13, -CIN)], [(-CAP_OUT, HW + CAP_OUT), (0.13, CIN)], [(L + CAP_OUT, HW + CAP_OUT), (L - 0.13, CIN)]])),
    ] + plant2d(100, "plan", 0.18)
    return {"status": "authored", "denominator": 100, "validRange": {"minDenominator": 75, "maxDenominator": 150},
            "pens": {"body": 0.35, "detail": 0.18, "texture": None, "glazing": None, "ground": 0.5}, "hatches": [dict(HATCH_SOIL, spacingMm=0.7, penMm=0.1)],
            "geometry": {"elevation": elev, "front": front, "plan": plan},
            "decisions": decisions(
                t("Bed 20 x 8 mm on paper: still plank by plank, five planks per side between the corner posts, each long plank with its own bow rounded to 5 mm (the bottom and top planks, which bow less than 15 mm, straight), the fresh top board of the south side, the cap as one frame with its four mitres. Plants with fewer and broader leaves: five leaves per lettuce, five per kale plant, four round nasturtium leaves, chives as five blades per tuft.", "Beet 20 x 8 mm auf dem Papier: weiterhin Bohle für Bohle, fünf Bohlen je Seite zwischen den Eckpfosten, jede Längsbohle mit ihrer eigenen, auf 5 mm gerundeten Ausbauchung (die unterste und die oberste Bohle, die weniger als 15 mm ausbauchen, gerade), das frische oberste Brett der Südseite, die Abdeckung als ein Rahmen mit seinen vier Gehrungen. Pflanzen mit weniger und breiteren Blättern: fünf Blätter je Salat, fünf je Grünkohlpflanze, vier runde Kapuzinerkresseblätter, Schnittlauch mit fünf Halmen je Horst."),
                t("The bow of the long sides, the fresh board, the cap frame, the splash zone, every plant.", "Die Ausbauchung der Längsseiten, das frische Brett, der Abdeckrahmen, die Spritzwasserzone, jede Pflanze."),
                t("The end planks of a wall are drawn as one panel with joint lines; the inner leaves of a lettuce merge into its heart; the thyme is one cushion.", "Die Stirnbohlen einer Wand sind als eine Tafel mit Fugenlinien gezeichnet; die inneren Blätter eines Salats gehen in seinem Herz auf; der Thymian ist ein Polster."),
                t("Checks, screw heads, cap wear, the opened mitre, leaf ribs, the lettuce stump (below 0.15 mm).", "Risse, Schraubenköpfe, Abnutzung der Abdeckung, die geöffnete Gehrung, Blattrippen, der Salatstrunk (unter 0,15 mm)."),
                t("Plank joints and mitres are 0.18 mm lines.", "Bohlenfugen und Gehrungen sind Linien von 0,18 mm."),
                t("Soil stipple every 0.7 mm; no grain.", "Erdpunktierung alle 0,7 mm; keine Maserung."),
                t("Greyed larch 0.6, cap 0.66, fresh board 0.84, splash zone 0.4, soil 0.28, planting 0.52.", "Vergraute Lärche 0,6, Abdeckung 0,66, frisches Brett 0,84, Spritzwasserzone 0,4, Erde 0,28, Bepflanzung 0,52."))}


def rep200():
    """🖨️ The 1:200 drawings."""
    elev = [soil_side("elevation", 0.13)] + plant2d(200, "elevation", 0.13) + [
        shape("wall-south", "frame", "body", 1, True, T_GREY, rect(0, 0, L, Y100)),
        shape("fresh-board", "frame", "body", 1.01, True, T_FRESH, rect(0, Y100, L, BH), FRESH),
        shape("cap-south", "frame", "body", 1.2, True, T_CAP, rect(-CAP_OUT, WALL_H, WIDTH, CAP_T)),
    ]
    front = [soil_side("front", 0.13)] + plant2d(200, "front", 0.13) + [
        shape("wall-east", "frame", "body", 1, True, T_GREY, rect(-HW, 0, 2 * HW, WALL_H)),
        shape("fresh-end", "frame", "body", 1.05, True, T_FRESH, rect(-HW, Y100, TB, BH), FRESH),
        shape("cap-east", "frame", "body", 1.2, True, T_CAP, rect(-HW - CAP_OUT, WALL_H, 2 * HW + 2 * CAP_OUT, CAP_T)),
    ]
    plan = [
        shape("cap", "frame", "body", 2, True, T_CAP, rect(-CAP_OUT, -HW - CAP_OUT, WIDTH, 2 * HW + 2 * CAP_OUT)),
        shape("soil", "soil", "body", 3, True, T_SOIL, rect(0.13, -CIN, L - 0.26, 2 * CIN), SOIL),
    ] + plant2d(200, "plan", 0.13)
    return {"status": "authored", "denominator": 200, "validRange": {"minDenominator": 150, "maxDenominator": 350},
            "pens": {"body": 0.25, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.35}, "hatches": [],
            "geometry": {"elevation": elev, "front": front, "plan": plan},
            "decisions": decisions(
                t("Bed 10 x 4 mm on paper: the wall as one straight box with the fresh top board as a 0.75 mm strip, the cap as a 0.2 mm strip of its own, the soil inside the cap frame; the planting as a broken leafy outline of lobed masses: one scalloped cushion per lettuce, a leaning lobed crown per kale plant, a lobed tuft per chive clump and a low mass for thyme and nasturtium.", "Beet 10 x 4 mm auf dem Papier: die Wand als ein gerader Kasten mit dem frischen obersten Brett als 0,75-mm-Streifen, die Abdeckung als eigener 0,2-mm-Streifen, die Erde im Abdeckrahmen; die Bepflanzung als gebrochener Blattumriss aus gelappten Massen: ein gewelltes Polster je Salat, eine geneigte gelappte Krone je Grünkohlpflanze, ein gelappter Schopf je Schnittlauchhorst und eine flache Masse für Thymian und Kapuzinerkresse."),
                t("Length, depth, height, the cap overhang, the fresh board, the three kinds of planting.", "Länge, Tiefe, Höhe, der Überstand der Abdeckung, das frische Brett, die drei Arten der Bepflanzung."),
                t("Planks and posts merge into the wall; the bow of 8-30 mm is below 0.15 mm and the walls are drawn straight on their nominal 2.0 x 1.0 m; the leaves of each plant merge into its lobed mass, thyme and nasturtium into one.", "Bohlen und Pfosten gehen in der Wand auf; die Ausbauchung von 8-30 mm liegt unter 0,15 mm, die Wände sind gerade auf ihrem Nennmaß 2,0 x 1,0 m gezeichnet; die Blätter jeder Pflanze gehen in ihrer gelappten Masse auf, Thymian und Kapuzinerkresse in einer."),
                t("Joints, mitres, splash zone and every texture.", "Fugen, Gehrungen, Spritzwasserzone und jede Textur."),
                t("The 40 mm cap is 0.2 mm on paper and stays a filled strip; no strokes remain.", "Die 40-mm-Abdeckung ist 0,2 mm auf dem Papier und bleibt ein gefüllter Streifen; es bleiben keine Striche."),
                t("No hatches.", "Keine Schraffuren."),
                t("Greyed larch 0.6, cap 0.66, fresh board 0.84, soil 0.28, planting 0.52.", "Vergraute Lärche 0,6, Abdeckung 0,66, frisches Brett 0,84, Erde 0,28, Bepflanzung 0,52."))}


W500 = 0.075
Y500 = 0.59
OUT500 = HW + CAP_OUT
def rep500():
    """🖨️ The 1:500 drawings."""
    elev = [soil_side("elevation", 0.1, W500 - CAP_OUT, OUT500 - W500, 0.0)] + plant2d(500, "elevation", 0.1) + [
        shape("frame", "frame", "body", 1, True, T_GREY, rect(-CAP_OUT, 0, WIDTH, Y500)),
        shape("fresh-course", "frame", "body", 1.01, True, T_FRESH, rect(-CAP_OUT, Y500, WIDTH, TOP - Y500), FRESH),
    ]
    front = [soil_side("front", 0.1, W500 - CAP_OUT, OUT500 - W500, 0.0)] + plant2d(500, "front", 0.1) + [
        shape("frame", "frame", "body", 1, True, T_GREY, rect(-OUT500, 0, 2 * OUT500, TOP)),
        shape("fresh-end", "frame", "body", 1.05, True, T_FRESH, rect(-OUT500, Y500, W500, TOP - Y500), FRESH),
    ]
    plan = [
        shape("frame", "frame", "body", 2, True, T_CAP, rect(-CAP_OUT, -OUT500, WIDTH, 2 * OUT500)),
        shape("soil", "soil", "body", 3, True, T_SOIL, rect(-CAP_OUT + W500, -OUT500 + W500, WIDTH - 2 * W500, 2 * OUT500 - 2 * W500), SOIL),
    ] + plant2d(500, "plan", 0.1)
    return {"status": "authored", "denominator": 500, "validRange": {"minDenominator": 350, "maxDenominator": 1000},
            "pens": {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.25}, "hatches": [],
            "geometry": {"elevation": elev, "front": front, "plan": plan},
            "decisions": decisions(
                t("Bed 4.1 x 1.6 mm on paper: one box of the outer cap size 2.04 x 1.04 x 0.79 m with the fresh top course of the south side, the soil as a rectangle inside a rim widened from 40 to 75 mm, and the planting as one broken outline of five lobed masses: two for the salad rows, two leaning ones for the kale, one for the herbs.", "Beet 4,1 x 1,6 mm auf dem Papier: ein Kasten im Außenmaß der Abdeckung 2,04 x 1,04 x 0,79 m mit der frischen obersten Lage der Südseite, die Erde als Rechteck in einem von 40 auf 75 mm verbreiterten Rand und die Bepflanzung als ein gebrochener Umriss aus fünf gelappten Massen: zwei für die Salatreihen, zwei geneigte für den Grünkohl, eine für die Kräuter."),
                t("Length, depth, height, the open soil, the fresh course, low and tall planting.", "Länge, Tiefe, Höhe, die offene Erde, die frische Lage, niedrige und hohe Bepflanzung."),
                t("Walls, posts and cap merge into the box; the fresh board and the cap over it into one course of 0.2 m; the lettuces into two masses, each kale plant into one, chives, thyme and nasturtium into one.", "Wände, Pfosten und Abdeckung gehen im Kasten auf; das frische Brett und die Abdeckung darüber in einer Lage von 0,2 m; die Salate in zwei Massen, jede Grünkohlpflanze in einer, Schnittlauch, Thymian und Kapuzinerkresse in einer."),
                t("Bow, cap overhang as a step, joints and every detail (all below 0.15 mm).", "Ausbauchung, Überstand der Abdeckung als Stufe, Fugen und jedes Detail (alles unter 0,15 mm)."),
                t("Widened for print: the rim from 40 to 75 mm (0.15 mm), the fresh course from 0.15 to 0.2 m so that it still prints 0.2 mm at 1:1000, the salad bed from 0.135 to 0.27 m high, so that 0.2 m of it stand over the rim.", "Für den Druck verbreitert: der Rand von 40 auf 75 mm (0,15 mm), die frische Lage von 0,15 auf 0,2 m, damit sie bei 1:1000 noch 0,2 mm druckt, das Salatbeet von 0,135 auf 0,27 m Höhe, so dass 0,2 m davon über dem Rand stehen."),
                t("No hatches.", "Keine Schraffuren."),
                t("Box 0.6, rim in plan 0.66, fresh course 0.84, soil 0.28, planting 0.52.", "Kasten 0,6, Rand in der Draufsicht 0,66, frische Lage 0,84, Erde 0,28, Bepflanzung 0,52."))}


def extrude(i, bone, material, tone, profile, plane, a, b, **kw):
    """🧊️ An extrude solid."""
    s = {"id": i, "kind": "extrude", "bone": bone, "material": material, "role": kw.pop("role", "body"), "tone": tone, "profile": pts(profile), "plane": plane, "from": r(a), "to": r(b)}
    s.update(kw)
    return s


def boxs(i, bone, material, tone, size, at, **kw):
    """📦️ A box solid."""
    s = {"id": i, "kind": "box", "bone": bone, "material": material, "role": kw.pop("role", "body"), "tone": tone, "size": [r(x) for x in size], "transform": {"translation": [r(x) for x in at]}}
    s.update(kw)
    return s


def ellipsoid(i, bone, material, tone, radii, at, **kw):
    """🥚️ An ellipsoid solid."""
    s = {"id": i, "kind": "ellipsoid", "bone": bone, "material": material, "role": kw.pop("role", "body"), "tone": tone, "radii": [r(x) for x in radii], "transform": {"translation": [r(x) for x in at]}}
    s.update(kw)
    return s


def rect_wu(w0, w1, u0, u1):
    """▭️ A rectangle (w, u) for plan extrusions."""
    return [(w0, u0), (w0, u1), (w1, u1), (w1, u0)]


def th(solids, region):
    """🌡️ Thermal references to body solids."""
    return [{"id": "th-" + s["id"], "of": s["id"], "region": region} for s in solids]


def members(solids):
    """🏗️ Structure references to body solids that are members of the frame."""
    return [{"id": "m-" + s["id"], "of": s["id"], "member": "frame", "part": "member"} for s in solids]


def emitters(f):
    """💨️ The emitter outlets of the thermal list: the wet soil patch and the leaf patches, sized for feature f."""
    rad = {0.0075: 0.03, 0.015: 0.035, 0.03: 0.04, 0.075: 0.05}[f]
    side = {0.0075: 0.3, 0.015: 0.32, 0.03: 0.36, 0.075: 0.45}[f]
    return [boxs("th-evaporation-patch", "soil", "soil-moist", T_SOIL, (side, 0.004, side), (EVAP[0], SOIL_TOP + 0.002, EVAP[2]), role="detail", sheet=True, region="soil", tags=["emitter", "evaporation-soil"])] \
        + [(ellipsoid("th-" + i, "plants", "leaf-green", T_CHARD, (rad, rad, rad), (x, y - rad, z), role="detail", region="foliage", tags=["emitter", "transpiration-plants"]) if f < 0.03 else boxs("th-" + i, "plants", "leaf-green", T_CHARD, (2 * rad, 2 * rad, 2 * rad), (x, y - rad, z), role="detail", region="foliage", tags=["emitter", "transpiration-plants"])) for i, x, y, z in TP]


def supports(f):
    """🪨️ The three contact pads on the ground, one feature thick."""
    w = max(TB, f)
    span = 2 * HW - 2 * POST if f < 0.03 else 2 * HW - 2 * TB
    return [boxs("support-base-west", "frame", "larch-weathered", 0.1, (w, f, span), (TB / 2, f / 2, 0), role="detail", member="frame", part="support", anchor="base-west"),
            boxs("support-base-east", "frame", "larch-weathered", 0.1, (w, f, span), (L - TB / 2, f / 2, 0), role="detail", member="frame", part="support", anchor="base-east"),
            boxs("support-fill-bed", "fill", "woody-fill", 0.1, (0.3, f, 0.3), (L / 2, f / 2, 0), role="detail", member="fill", part="support", anchor="fill-bed")]


def masses(rad, plants=True):
    """⚖️ The mass markers at the centres of mass."""
    out = [ellipsoid("mass-frame", "frame", "larch-weathered", 0.3, (rad, rad, rad), (L / 2, COM_FRAME_Y, -HW + TB / 2), role="detail", member="frame", part="mass"),
           ellipsoid("mass-fill", "fill", "woody-fill", 0.3, (rad, rad, rad), (L / 2, FILL_TOP / 2, 0), role="detail", member="fill", part="mass"),
           ellipsoid("mass-soil", "soil", "soil-moist", 0.3, (rad, rad, rad), (L / 2, (FILL_TOP + SOIL_TOP) / 2, 0), role="detail", member="soil", part="mass")]
    if plants:
        out.append(ellipsoid("mass-plants", "plants", "leaf-green", 0.3, (rad * 0.4, rad * 0.4, rad * 0.4), (0.99, 0.777, 0), role="detail", member="plants", part="mass"))
    return out


def screw_joints():
    """🔩️ The screw lines through the corner posts into the plank ends, five rows each."""
    out = []
    for n, (u0, u1, side) in enumerate([(0.004, 0.13, -1), (0.004, 0.13, 1), (L - 0.004, L - 0.13, -1), (L - 0.004, L - 0.13, 1)]):
        out.append({"id": f"j-long-{n + 1}", "kind": "capsule", "bone": "frame", "material": "stainless-a2", "role": "detail", "tone": T_STEEL, "p0": [u0, BH / 2 + 0.03, r(side * (HW - 0.024))], "p1": [u1, BH / 2 + 0.03, r(side * (HW - 0.024))], "r0": 0.004, "r1": 0.004, "member": "frame", "part": "joint", "repeat": {"count": ROWS, "translation": [0, BH, 0]}})
    for n, (u, side) in enumerate([(0.024, -1), (0.024, 1), (L - 0.024, -1), (L - 0.024, 1)]):
        out.append({"id": f"j-end-{n + 1}", "kind": "capsule", "bone": "frame", "material": "stainless-a2", "role": "detail", "tone": T_STEEL, "p0": [u, BH / 2 - 0.03, r(side * (HW - 0.004))], "p1": [u, BH / 2 - 0.03, r(side * (HW - 0.13))], "r0": 0.004, "r1": 0.004, "member": "frame", "part": "joint", "repeat": {"count": ROWS, "translation": [0, BH, 0]}})
    return out


def corner_joints(f, height):
    """🔩️ One merged screw line per corner post for the coarse scales."""
    return [boxs(f"j-corner-{n + 1}", "frame", "stainless-a2", T_STEEL, (f, height, f), (u, height / 2 + 0.05, w), role="detail", member="frame", part="joint")
            for n, (u, w) in enumerate([(TB / 2 + f / 2 - 0.0, -HW + TB / 2 + f / 2), (L - TB / 2 - f / 2, -HW + TB / 2 + f / 2), (TB / 2 + f / 2, HW - TB / 2 - f / 2), (L - TB / 2 - f / 2, HW - TB / 2 - f / 2)])]


def plant_lists(scale):
    """🌿️ The planting of a scale for the body and the thermal list."""
    solids, rods, _ = PLANTING[scale]
    return solids + rods


def vol50():
    """🧊️ The 1:50 model."""
    long_s = [extrude(f"board-south-{k + 1}", "frame", "larch-fresh" if k == FRESH_ROW else "larch-weathered", T_FRESH if k == FRESH_ROW else T_GREY - 0.03 * (k % 2), band(-1, BOW_S[k], 10, INSET_S[k]), "zx", k * BH, (k + 1) * BH) for k in range(ROWS)]
    long_n = [extrude(f"board-north-{k + 1}", "frame", "larch-weathered", T_GREY - 0.03 * (k % 2), band(1, BOW_N[k], 10, INSET_N[k]), "zx", k * BH, (k + 1) * BH) for k in range(ROWS)]
    ends = [boxs(f"board-{n}-{k + 1}", "frame", "larch-weathered", T_GREY - 0.03 * (k % 2), (TB, BH, 2 * HW - 2 * POST), (u + sign * inset[k], k * BH + BH / 2, 0)) for n, u, sign, inset in (("west", TB / 2, 1, INSET_W), ("east", L - TB / 2, -1, INSET_E)) for k in range(ROWS)]
    posts = [boxs(f"post-{n}", "frame", "larch-weathered", T_GREY - 0.1, (POST, WALL_H, POST), (u, WALL_H / 2, w)) for n, u, w in (("south-west", POST / 2, -HW + POST / 2), ("south-east", L - POST / 2, -HW + POST / 2), ("north-west", POST / 2, HW - POST / 2), ("north-east", L - POST / 2, HW - POST / 2))]
    caps = [extrude(f"cap-{n}", "frame", "larch-weathered", T_CAP, p, "zx", WALL_H, TOP) for n, p in CAPS.items()]
    earth_solids = [extrude("fill", "fill", "woody-fill", T_FILL, EARTH_FILL, "zx", 0, FILL_TOP), extrude("soil", "soil", "soil-moist", T_SOIL, EARTH_SOIL, "zx", FILL_TOP, SOIL_TOP)]
    plants = plant_lists(50)
    grey = [s for s in long_s if s["material"] == "larch-weathered"] + long_n + ends + posts + caps
    fresh = [s for s in long_s if s["material"] == "larch-fresh"]
    body = long_s + long_n + ends + posts + caps + earth_solids + plants
    thermal = th(grey, "boards-greyed") + th(fresh, "board-fresh") + th(earth_solids, "soil") + th(plants, "foliage") + emitters(0.0075)
    structure = members(long_s + long_n + ends + posts + caps) + screw_joints() + supports(0.0075) + masses(0.03)
    return {"status": "authored", "denominator": 50, "body": body, "thermal": thermal, "structure": structure, "decisions": [
        t("Body, authored for 7.5 mm: four corner posts 90 x 90 x 750 mm; between them ten long planks 40 x 150 x 1820 mm, each an extrusion of its own bowed plan outline (parabola between the posts; south 12, 24, 30, 22, 8 mm, north 8, 16, 20, 14, 5 mm from the bottom up) and set back 0 to 4 mm from the post faces plank by plank, the top south plank in fresh larch; ten end planks 820 mm, likewise set back; the cap as four mitred boards 40 x 150 mm overhanging 20 mm; the woody fill to 0.30 m and the soil to 0.73 m following the bowed walls. Planting as single leaves: five lettuces of six cupped outer and four inner leaves round a heart, two kale plants with a stem and nine and seven strap leaves in a 137.5 degree spiral, a stake, two chive tufts of nine and seven blades, a thyme cushion of three lobes, a nasturtium of three vines and nine round leaves trailing onto the east cap.", "Körper, für 7,5 mm gebaut: vier Eckpfosten 90 x 90 x 750 mm; dazwischen zehn Längsbohlen 40 x 150 x 1820 mm, jede eine Extrusion ihres eigenen ausgebauchten Grundrisses (Parabel zwischen den Pfosten; Süd 12, 24, 30, 22, 8 mm, Nord 8, 16, 20, 14, 5 mm von unten nach oben) und Bohle für Bohle 0 bis 4 mm hinter die Pfostenflächen zurückgesetzt, die oberste Südbohle aus frischer Lärche; zehn Stirnbohlen 820 mm, ebenso zurückgesetzt; die Abdeckung als vier Gehrungsbretter 40 x 150 mm mit 20 mm Überstand; die holzige Füllung bis 0,30 m und die Erde bis 0,73 m, den ausgebauchten Wänden folgend. Bepflanzung aus einzelnen Blättern: fünf Salate aus sechs gewölbten äußeren und vier inneren Blättern um ein Herz, zwei Grünkohlpflanzen mit Strunk und neun und sieben Riemenblättern in einer 137,5-Grad-Spirale, ein Stab, zwei Schnittlauchhorste mit neun und sieben Halmen, ein Thymianpolster aus drei Lappen, eine Kapuzinerkresse aus drei Ranken und neun runden Blättern, die auf die östliche Abdeckung rankt."),
        t("Thermal: planks and cap are the surface of their body solids (the posts stand in the earth and carry no surface of their own), the fresh plank its own region, fill and soil one earth region, every leaf, stem and blade the leaf canopy; the wet soil patch (a declared 4 mm sheet) and five leaf patches are the outlets of the evaporation and transpiration emitters. Structure: planks, posts and cap are the members of the frame, eight screw lines of five rows (8 mm) through the posts into the plank ends the joints, three contact pads the supports of frame and fill, four mass markers at the centres of frame, fill, soil and plants.", "Thermik: Bohlen und Abdeckung sind die Oberfläche ihrer Körper (die Pfosten stehen in der Erde und tragen keine eigene Fläche), die frische Bohle eine eigene Region, Füllung und Erde eine Erdregion, jedes Blatt, jeder Strunk und Halm das Blattwerk; der nasse Erdfleck (eine deklarierte 4-mm-Haut) und fünf Blattflecken sind die Auslässe der Verdunstungs- und Transpirationsemitter. Tragwerk: Bohlen, Pfosten und Abdeckung sind die Glieder des Rahmens, acht Schraubenreihen zu fünf Lagen (8 mm) die Gelenke von Bohlen und Pfosten, drei Kontaktplatten die Auflager von Rahmen und Füllung, vier Massenmarker in den Schwerpunkten von Rahmen, Füllung, Erde und Pflanzen.")]}


def vol100():
    """🧊️ The 1:100 model."""
    long_s = [extrude(f"board-south-{k + 1}", "frame", "larch-fresh" if k == FRESH_ROW else "larch-weathered", T_FRESH if k == FRESH_ROW else T_GREY - 0.03 * (k % 2), band(-1, S100[k], 4), "zx", k * BH, (k + 1) * BH) for k in range(ROWS)]
    long_n = [extrude(f"board-north-{k + 1}", "frame", "larch-weathered", T_GREY - 0.03 * (k % 2), band(1, N100[k], 4), "zx", k * BH, (k + 1) * BH) for k in range(ROWS)]
    ends = [boxs(f"board-{n}-{k + 1}", "frame", "larch-weathered", T_GREY, (TB, BH, 2 * HW - 2 * POST), (u, (k + 0.5) * BH, 0)) for n, u in (("west", TB / 2), ("east", L - TB / 2)) for k in range(ROWS)]
    posts = [boxs(f"posts-{n}", "frame", "larch-weathered", T_GREY - 0.1, (POST, WALL_H, POST), (POST / 2, WALL_H / 2, w), repeat={"count": 2, "translation": [L - POST, 0, 0]}) for n, w in (("south", -HW + POST / 2), ("north", HW - POST / 2))]
    cap = [extrude("cap", "frame", "larch-weathered", T_CAP, rect_wu(-HW - CAP_OUT, HW + CAP_OUT, -CAP_OUT, L + CAP_OUT), "zx", WALL_H, TOP, holes=[pts(rect_wu(-CIN, CIN, 0.13, L - 0.13))])]
    earth_solids = [extrude("fill", "fill", "woody-fill", T_FILL, earth(S100[1], N100[1], 4), "zx", 0, FILL_TOP), extrude("soil", "soil", "soil-moist", T_SOIL, earth(S100[2], N100[2], 4), "zx", FILL_TOP, SOIL_TOP)]
    plants = plant_lists(100)
    walls = [s for s in long_s if s["material"] == "larch-weathered"] + long_n + ends + posts
    fresh = [s for s in long_s if s["material"] == "larch-fresh"]
    body = long_s + long_n + ends + posts + cap + earth_solids + plants
    thermal = th(walls + cap, "boards-greyed") + th(fresh, "board-fresh") + th(earth_solids, "soil") + th(plants, "foliage") + emitters(0.015)
    structure = members(long_s + long_n + ends + posts) + corner_joints(0.015, 0.65) + supports(0.015) + masses(0.035)
    return {"status": "authored", "denominator": 100, "body": body, "thermal": thermal, "structure": structure, "decisions": [
        t("Body, authored anew for 15 mm: the planks stay single, ten long ones with bows rounded to 5 mm on four-segment outlines and without set-back, the ten end planks each a box of its own, the posts as repeated boxes, the cap as one frame with its opening; fill and soil with the bow of their planks. Planting with leaves 15 mm thick: five leaves and a heart per lettuce, five leaves per kale plant, five chive blades per tuft, four larger nasturtium leaves, one thyme cushion.", "Körper, neu für 15 mm gebaut: Die Bohlen bleiben einzeln, zehn lange mit auf 5 mm gerundeten Ausbauchungen auf Umrissen aus vier Abschnitten und ohne Rücksprung, die zehn Stirnbohlen je ein eigener Quader, die Pfosten als wiederholte Quader, die Abdeckung als ein Rahmen mit seiner Öffnung; Füllung und Erde mit der Ausbauchung ihrer Bohlen. Bepflanzung mit 15 mm dicken Blättern: fünf Blätter und ein Herz je Salat, fünf Blätter je Grünkohlpflanze, fünf Schnittlauchhalme je Horst, vier größere Kapuzinerkresseblätter, ein Thymianpolster."),
        t("Thermal: wall panels and cap frame, the fresh strip, the earth and the plant bodies as surfaces; the same outlets, the leaf patches at 15 mm. Structure: wall panels and posts as members (the cap carries nothing at this scale), one merged screw line of 15 mm per corner, three pads, four mass markers.", "Thermik: Wandtafeln und Abdeckrahmen, der frische Streifen, die Erde und die Pflanzenkörper als Flächen; dieselben Auslässe, die Blattflecken mit 15 mm. Tragwerk: Wandtafeln und Pfosten als Glieder (die Abdeckung trägt in diesem Maßstab nichts), je Ecke eine zusammengefasste Schraubenreihe von 15 mm, drei Platten, vier Massenmarker.")]}


def ushape(out_u0, out_u1, out_w, t_w):
    """🧲️ Plan outline (w, u) of the north, west and east walls as one U open to the south at w = -out_w + t_w."""
    return [(-out_w + t_w, out_u0), (out_w, out_u0), (out_w, out_u1), (-out_w + t_w, out_u1), (-out_w + t_w, out_u1 - t_w), (out_w - t_w, out_u1 - t_w), (out_w - t_w, out_u0 + t_w), (-out_w + t_w, out_u0 + t_w)]


def vol200():
    """🧊️ The 1:200 model."""
    ring = [extrude("wall", "frame", "larch-weathered", T_GREY, rect_wu(-HW, HW, 0, L), "zx", 0, Y100, holes=[pts(rect_wu(-HW + TB, HW - TB, TB, L - TB))]),
            extrude("wall-top", "frame", "larch-weathered", T_GREY, ushape(0, L, HW, TB), "zx", Y100, WALL_H)]
    fresh = [boxs("fresh-board", "frame", "larch-fresh", T_FRESH, (L, BH, TB), (L / 2, Y100 + BH / 2, -HW + TB / 2))]
    cap = [extrude("cap", "frame", "larch-weathered", T_CAP, rect_wu(-HW - CAP_OUT, HW + CAP_OUT, -CAP_OUT, L + CAP_OUT), "zx", WALL_H, TOP, holes=[pts(rect_wu(-CIN, CIN, 0.13, L - 0.13))])]
    earth_solids = [boxs("fill", "fill", "woody-fill", T_FILL, (L - 2 * TB, FILL_TOP, 2 * HW - 2 * TB), (L / 2, FILL_TOP / 2, 0)), boxs("soil", "soil", "soil-moist", T_SOIL, (L - 2 * TB, SOIL_TOP - FILL_TOP, 2 * HW - 2 * TB), (L / 2, (SOIL_TOP + FILL_TOP) / 2, 0))]
    plants = plant_lists(200)
    body = ring + fresh + cap + earth_solids + plants
    thermal = th(ring + cap, "boards-greyed") + th(fresh, "board-fresh") + th(earth_solids, "soil") + th(plants, "foliage") + emitters(0.03)
    structure = members(ring + fresh) + corner_joints(0.03, 0.6) + supports(0.03) + masses(0.04)
    return {"status": "authored", "denominator": 200, "body": body, "thermal": thermal, "structure": structure, "decisions": [
        t("Body, authored anew for 30 mm: the four walls as one straight ring 2.0 x 1.0 m, 40 mm thick, up to 0.60 m and a U of north, west and east wall above it, so that the fresh top board of the south side is its own box; the bow of 8-30 mm is below the feature and left out, the posts merge into the walls; cap frame; fill and soil as boxes; the planting as ten irregular lobed polyhedra: a scalloped cushion per lettuce, a leaning lobed crown per kale plant, a lobed tuft per chive clump, one low mass for thyme and nasturtium.", "Körper, neu für 30 mm gebaut: die vier Wände als ein gerader Ring 2,0 x 1,0 m, 40 mm dick, bis 0,60 m und darüber ein U aus Nord-, West- und Ostwand, so dass das frische oberste Brett der Südseite ein eigener Quader ist; die Ausbauchung von 8-30 mm liegt unter dem Merkmal und entfällt, die Pfosten gehen in den Wänden auf; Abdeckrahmen; Füllung und Erde als Quader; die Bepflanzung als zehn unregelmäßige gelappte Polyeder: ein gewelltes Polster je Salat, eine geneigte gelappte Krone je Grünkohlpflanze, ein gelappter Schopf je Schnittlauchhorst, eine flache Masse für Thymian und Kapuzinerkresse."),
        t("Thermal: ring, U and cap, the fresh box, the earth boxes and the plant masses; outlets at 30 mm. Structure: ring, U and fresh board as members, one 30 mm screw line per corner, three pads, four mass markers.", "Thermik: Ring, U und Abdeckung, der frische Quader, die Erdquader und die Pflanzenmassen; Auslässe mit 30 mm. Tragwerk: Ring, U und frisches Brett als Glieder, je Ecke eine 30-mm-Schraubenreihe, drei Platten, vier Massenmarker.")]}


def vol500():
    """🧊️ The 1:500 model."""
    u0, u1 = -CAP_OUT, L + CAP_OUT
    ring = [extrude("frame", "frame", "larch-weathered", T_GREY, rect_wu(-OUT500, OUT500, u0, u1), "zx", 0, Y500, holes=[pts(rect_wu(-OUT500 + W500, OUT500 - W500, u0 + W500, u1 - W500))]),
            extrude("frame-top", "frame", "larch-weathered", T_GREY, ushape(u0, u1, OUT500, W500), "zx", Y500, TOP)]
    fresh = [boxs("fresh-course", "frame", "larch-fresh", T_FRESH, (WIDTH, TOP - Y500, W500), (L / 2, (TOP + Y500) / 2, -OUT500 + W500 / 2))]
    earth_solids = [boxs("earth", "soil", "soil-moist", T_SOIL, (WIDTH - 2 * W500, SOIL_TOP, 2 * OUT500 - 2 * W500), (L / 2, SOIL_TOP / 2, 0))]
    plants = plant_lists(500)
    body = ring + fresh + earth_solids + plants
    thermal = th(ring, "boards-greyed") + th(fresh, "board-fresh") + th(earth_solids, "soil") + th(plants, "foliage") + emitters(0.075)[:3]
    sup = supports(0.075)
    sup[2] = boxs("support-fill-bed", "fill", "woody-fill", 0.1, (0.3, 0.075, 0.3), (L / 2, 0.0375, 0), role="detail", member="fill", part="support", anchor="fill-bed")
    structure = members(ring + fresh) + corner_joints(0.075, 0.5) + sup + masses(0.05, plants=False)
    return {"status": "authored", "denominator": 500, "body": body, "thermal": thermal, "structure": structure, "decisions": [
        t("Body, authored anew for 75 mm: the bed as a ring of the outer cap size 2.04 x 1.04 m with its rim widened from 40 to 75 mm, 0.59 m high, a U of north, west and east rim above it to 0.79 m and the fresh top course of the south side as its own box 0.2 m high and 75 mm thick (board and cap merged and widened so that it prints); fill and soil as one earth block; the planting as five irregular lobed polyhedra, the two salad masses raised from 0.135 to 0.27 and 0.29 m so that they print, the taller kale mass 0.42 m high.", "Körper, neu für 75 mm gebaut: das Beet als Ring im Außenmaß der Abdeckung 2,04 x 1,04 m mit von 40 auf 75 mm verbreitertem Rand, 0,59 m hoch, darüber ein U aus Nord-, West- und Ostrand bis 0,79 m und die frische oberste Lage der Südseite als eigener Quader, 0,2 m hoch und 75 mm dick (Brett und Abdeckung zusammengefasst und verbreitert, damit sie druckt); Füllung und Erde als ein Erdblock; die Bepflanzung als fünf unregelmäßige gelappte Polyeder, die zwei Salatmassen von 0,135 auf 0,27 und 0,29 m erhöht, damit sie drucken, die höhere Grünkohlmasse 0,42 m hoch."),
        t("Thermal: one surface per region (only the total area is compared at this scale); the soil outlet and two leaf outlets at 75 mm. Structure: ring, U and fresh course as members, one 75 mm joint per corner, three 75 mm pads, the mass markers of frame, fill and soil (the 5 kg of plants are below what this scale shows apart).", "Thermik: eine Fläche je Region (bei diesem Maßstab wird nur die Gesamtfläche verglichen); der Erdauslass und zwei Blattauslässe mit 75 mm. Tragwerk: Ring, U und frische Lage als Glieder, je Ecke ein 75-mm-Gelenk, drei 75-mm-Platten, die Massenmarker von Rahmen, Füllung und Erde (die 5 kg Pflanzen liegen unter dem, was dieser Maßstab getrennt zeigt).")]}


PLANTING.update({s: planting(s) for s in (50, 100, 200, 500)})

ASSET = {
    "id": "used-raised-garden-bed",
    "category": "objects",
    "title": t("Used Community Raised Bed", "Gebrauchtes Hochbeet"),
    "summary": SUMMARY,
    "tags": tags(),
    "provenance": with_source_statement(PROVENANCE),
    "dimensions": {"heightM": r(H, 4), "widthM": r(WIDTH, 4), "depthM": r(DEPTH, 4), "massKg": r(M_TOTAL, 1)},
    "materials": MATERIALS,
    "rig": RIG,
    "anchors": ANCHORS,
    "representations": {"50": rep50(), "100": rep100(), "200": rep200(), "500": rep500()},
    "symbols": [],
    "poses": POSES,
    "clips": CLIPS,
    "thermal": THERMAL,
    "structure": STRUCTURE,
    "volumes": {"50": vol50(), "100": vol100(), "200": vol200(), "500": vol500()},
    "presentation": {"defaultPose": "in-service", "defaultClip": "watering", "defaultScale": 50},
    "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
    "completion": "authored",
}

if __name__ == "__main__":
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": ASSET}
    with open(os.path.join(HERE, "🔣️.json"), "w", encoding="utf-8") as f:
        json.dump(doc, f, ensure_ascii=False, indent=1)
        f.write("\n")
    print(f"[DEBUG] timber {V_TIMBER:.4f} m3 (long {V_LONG:.4f}, end {V_END:.4f}, posts {V_POSTS:.4f}, cap {V_CAP:.4f}), fill {V_FILL:.4f}, soil {V_SOIL:.4f}")
    print(f"[DEBUG] masses frame {M_FRAME:.1f} fill {M_FILL:.1f} soil {M_SOIL:.1f} plants {M_PLANTS} total {M_TOTAL:.1f} kg; comY frame {COM_FRAME_Y:.4f}")
    print(f"[DEBUG] size {WIDTH:.3f} x {DEPTH:.3f} x {H:.3f} m; areas grey {AREA_GREY} fresh {AREA_FRESH} soil {AREA_SOIL} leaf {AREA_LEAF}")
