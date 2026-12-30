"""🍂️ Texts, materials, regions and references of the used three-bay compost bin row, English first and German second."""
import json
import pathlib

HERE = pathlib.Path(__file__).resolve().parent


def t(en, de):
    """💬️ A bilingual text."""
    return {"en": en, "de": de}


TITLE = t("Used Compost Bin Row", "Gebrauchte Kompostanlage")
SUMMARY = t(
    "A three-bay slatted compost bin row of untreated larch as it stands behind a municipal park depot after some twelve years: eight 90 mm posts in galvanised ground sleeves, walls of 24 x 120 mm slats with 45 mm air gaps, fronts of loose 160 mm boards stacked in batten channels. Bay 1 is heaped with fresh green waste, bay 2 holds the hot rotting heap that steams on cool mornings, bay 3 the dark mature compost, half dug out, with its upper boards stacked on the ground. The foot slats and bottom boards are black with rot, one slat is broken out, one slat and one board are fresh timber.",
    "Eine dreikammerige Latten-Kompostanlage aus unbehandelter Lärche, wie sie nach rund zwölf Jahren hinter dem Betriebshof eines Stadtparks steht: acht 90-mm-Pfosten in verzinkten Einschlaghülsen, Wände aus Latten 24 x 120 mm mit 45 mm Luftspalt, Fronten aus losen 160-mm-Brettern, in Leistenführungen gestapelt. Kammer 1 ist mit frischem Grünschnitt gehäuft, in Kammer 2 liegt die heiße Rotte, die an kühlen Morgen dampft, in Kammer 3 der dunkle Reifkompost, zur Hälfte entnommen, die oberen Bretter davor am Boden gestapelt. Fußlatten und unterste Bretter sind schwarz verrottet, eine Latte ist herausgebrochen, eine Latte und ein Brett sind frisches Holz.",
)

_KNOWN = json.loads((HERE.parent.parent / "tags.json").read_text(encoding="utf-8"))
_NEW = {
    "compost": t("compost", "Kompost"),
    "compost-bin": t("compost bin", "Kompostbehälter"),
    "composting": t("composting", "Kompostierung"),
    "three-bay": t("three-bay", "dreikammerig"),
    "timber-slats": t("timber slats", "Holzlatten"),
    "removable-boards": t("removable boards", "herausnehmbare Bretter"),
    "green-waste": t("green waste", "Grünschnitt"),
    "decomposition-heat": t("decomposition heat", "Rottewärme"),
    "rot": t("rot", "Fäulnis"),
}
TAGS = [{"id": k, "title": _KNOWN.get(k) or _NEW[k]} for k in ("used", "park", "public-space", "garden", "maintenance", "waste", "compost", "compost-bin", "composting", "three-bay", "timber", "larch", "timber-slats", "removable-boards", "board", "ground-sleeve", "green-waste", "decomposition-heat", "heat-source", "steam", "rot", "weathered", "outdoor")]

REFERENCES = [
    {"id": "din-en-338", "citation": "DIN EN 338:2016 Structural timber - Strength classes (C24: characteristic bending strength 24 N/mm2, mean modulus of elasticity parallel to the grain 11 000 N/mm2)."},
    {"id": "din-en-350", "citation": "DIN EN 350:2016 Durability of wood and wood-based products - Testing and classification of the durability to biological agents of wood and wood-based materials (European larch heartwood: durability class 3 to 4 against fungi, moderately to slightly durable in ground contact)."},
    {"id": "din-en-1995-1-1", "citation": "DIN EN 1995-1-1:2010 Eurocode 5: Design of timber structures - Part 1-1: General - Common rules and rules for buildings (rectangular sections, service class 3 for timber exposed to the weather)."},
    {"id": "din-en-1991-1-1", "citation": "DIN EN 1991-1-1:2010 Eurocode 1: Actions on structures - Part 1-1: Densities, self-weight, imposed loads (Annex A: densities of timber and stored materials; horizontal loads from persons leaning on barriers)."},
    {"id": "din-en-1991-4", "citation": "DIN EN 1991-4:2010 Eurocode 1: Actions on structures - Part 4: Silos and tanks (horizontal pressure of a stored bulk solid as lateral pressure ratio times unit weight times depth; used here as the method for the heaps against slats and boards, ratio 0.35 as an authored estimate)."},
    {"id": "din-en-iso-1461", "citation": "DIN EN ISO 1461:2022 Hot dip galvanized coatings on fabricated iron and steel articles (zinc coat of thin sheet articles; white and red rust after years in wet soil contact)."},
    {"id": "iso-10456-2007", "citation": "DIN EN ISO 10456:2010 Building materials and products - Hygrothermal properties - Tabulated design values (timber 500 to 700 kg/m3: 0.13 to 0.18 W/(m K), 1600 J/(kg K); steel 50 W/(m K), 450 J/(kg K))."},
    {"id": "vdi-heat-atlas-2010", "citation": "VDI e. V. (2010). VDI Heat Atlas, 2nd ed., Springer, sections D6 (thermophysical properties of solids) and K1 (emissivities: planed and weathered wood 0.85 to 0.94, weathered zinc 0.2 to 0.3, rusted steel 0.6 to 0.85, moist soil 0.93 to 0.96)."},
    {"id": "haug-1993", "citation": "Haug, R. T. (1993). The Practical Handbook of Compost Engineering. Lewis Publishers, Boca Raton: thermophilic phase 55 to 65 degC, heat of degradation about 17 to 21 MJ per kg of degraded volatile solids, bulk densities 200 to 300 kg/m3 for loose green waste and 500 to 800 kg/m3 for rotting and mature compost, most heat leaving as latent heat of evaporated water."},
    {"id": "epstein-1997", "citation": "Epstein, E. (1997). The Science of Composting. Technomic Publishing, Lancaster: temperature course of a batch heap (mesophilic, thermophilic, cooling, maturation), moisture 50 to 60 %, turning and aeration through slatted walls."},
    {"id": "bioabfv", "citation": "Bioabfallverordnung (BioAbfV), Germany, as amended 2022, Annex 2: thermophilic hygienisation of compost at 55 degC over two weeks, 60 degC over six days or 65 degC over three days (the temperatures a well-built hot heap reaches in its core)."},
    {"id": "compost-bin-typical", "citation": "Catalogue-typical data of German municipal and allotment three-chamber slatted composters (types, not brands): bays of 1.2 x 1.2 m clear and 1.0 m fill height, posts 9 x 9 cm of larch or pressure-treated spruce in 91 mm drive-in ground sleeves, slats 24 x 120 mm with 40 to 50 mm gaps, loose front boards 24 x 160 x 1190 mm in channels of two 30 x 30 mm battens; authored estimate where not taken from a standard."},
]

MATERIALS = [
    {"id": "larch-weathered", "title": t("European larch, untreated, weathered silver-grey with drying checks", "Europäische Lärche, unbehandelt, silbergrau verwittert mit Trockenrissen"), "emissivity": 0.9, "solarAbsorptivity": 0.75, "densityKgM3": 600, "conductivityWmK": 0.15, "specificHeatJKgK": 1600, "elasticModulusPa": 11000000000, "strengthPa": 24000000, "source": "authored-estimate", "reference": "iso-10456-2007"},
    {"id": "larch-rotten", "title": t("Larch in soil and compost contact, wet, black-brown with soft rot", "Lärche im Erd- und Kompostkontakt, nass, schwarzbraun mit Moderfäule"), "emissivity": 0.93, "solarAbsorptivity": 0.88, "densityKgM3": 700, "conductivityWmK": 0.22, "specificHeatJKgK": 2100, "elasticModulusPa": 5000000000, "strengthPa": 8000000, "source": "authored-estimate", "reference": "din-en-350"},
    {"id": "larch-new", "title": t("European larch, rough-sawn, fresh reddish-yellow replacement timber", "Europäische Lärche, sägerau, frisches rötlich-gelbes Ersatzholz"), "emissivity": 0.88, "solarAbsorptivity": 0.55, "densityKgM3": 590, "conductivityWmK": 0.15, "specificHeatJKgK": 1600, "elasticModulusPa": 11000000000, "strengthPa": 24000000, "source": "authored-estimate", "reference": "iso-10456-2007"},
    {"id": "galv-rusted", "title": t("Hot-dip galvanised sheet steel 2 mm, dull zinc with red rust at the soil line", "Feuerverzinktes Stahlblech 2 mm, stumpfes Zink mit Rotrost an der Erdlinie"), "emissivity": 0.45, "solarAbsorptivity": 0.75, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 460, "elasticModulusPa": 210000000000, "strengthPa": 235000000, "source": "authored-estimate", "reference": "vdi-heat-atlas-2010"},
    {"id": "green-waste", "title": t("Fresh green waste: grass clippings, leaves and hedge trimmings, loose", "Frischer Grünschnitt: Rasenschnitt, Laub und Heckenschnitt, locker"), "emissivity": 0.95, "solarAbsorptivity": 0.78, "densityKgM3": 250, "conductivityWmK": 0.1, "specificHeatJKgK": 2600, "source": "authored-estimate", "reference": "haug-1993"},
    {"id": "compost-hot", "title": t("Rotting compost in the thermophilic phase, moist, brown", "Kompost in der Heißrotte, feucht, braun"), "emissivity": 0.95, "solarAbsorptivity": 0.88, "densityKgM3": 550, "conductivityWmK": 0.25, "specificHeatJKgK": 2900, "source": "authored-estimate", "reference": "haug-1993"},
    {"id": "compost-mature", "title": t("Mature compost, crumbly, black-brown", "Reifkompost, krümelig, schwarzbraun"), "emissivity": 0.95, "solarAbsorptivity": 0.92, "densityKgM3": 750, "conductivityWmK": 0.35, "specificHeatJKgK": 2100, "source": "authored-estimate", "reference": "haug-1993"},
]

REGIONS = {
    "timber-posts": {"title": t("Posts and channel battens, weathered larch", "Pfosten und Führungsleisten, verwitterte Lärche"), "kind": "surface", "material": "larch-weathered", "L": 1.1, "geometry": "vertical-plate", "sky": 0.5, "ref": "vdi-heat-atlas-2010"},
    "timber-slats": {"title": t("Wall slats, weathered larch", "Wandlatten, verwitterte Lärche"), "kind": "surface", "material": "larch-weathered", "L": 0.12, "geometry": "vertical-plate", "sky": 0.4, "ref": "vdi-heat-atlas-2010"},
    "timber-rotten": {"title": t("Foot slats and bottom boards, wet and rotten", "Fußlatten und unterste Bretter, nass und verrottet"), "kind": "surface", "material": "larch-rotten", "L": 0.12, "geometry": "vertical-plate", "sky": 0.3, "ref": "din-en-350"},
    "timber-new": {"title": t("Replaced slat and board, fresh larch", "Ersetzte Latte und ersetztes Brett, frische Lärche"), "kind": "surface", "material": "larch-new", "L": 0.14, "geometry": "vertical-plate", "sky": 0.4, "ref": "vdi-heat-atlas-2010"},
    "front-boards": {"title": t("Loose front boards, in the channels and stacked on the ground", "Lose Frontbretter, in den Führungen und am Boden gestapelt"), "kind": "surface", "material": "larch-weathered", "L": 0.96, "geometry": "vertical-plate", "sky": 0.45, "ref": "vdi-heat-atlas-2010"},
    "sleeves": {"title": t("Ground-sleeve collars, galvanised steel with rust", "Kragen der Einschlaghülsen, verzinkter Stahl mit Rost"), "kind": "surface", "material": "galv-rusted", "L": 0.15, "geometry": "vertical-plate", "sky": 0.3, "ref": "vdi-heat-atlas-2010"},
    "heap-fresh": {"title": t("Fresh green waste in bay 1", "Frischer Grünschnitt in Kammer 1"), "kind": "surface", "material": "green-waste", "L": 1.2, "geometry": "horizontal-plate-up", "sky": 0.9, "ref": "haug-1993"},
    "heap-hot": {"title": t("Hot rotting heap in bay 2", "Heiße Rotte in Kammer 2"), "kind": "surface", "material": "compost-hot", "L": 1.2, "geometry": "horizontal-plate-up", "sky": 0.85, "ref": "haug-1993"},
    "heap-mature": {"title": t("Mature compost in bay 3", "Reifkompost in Kammer 3"), "kind": "surface", "material": "compost-mature", "L": 1.2, "geometry": "horizontal-plate-up", "sky": 0.6, "ref": "haug-1993"},
}

OPERATING = {"id": "decomposition", "title": t("Decomposition heat of the rotting heap", "Rottewärme des Komposthaufens"), "levels": [
    {"v": 0, "title": t("Cold: the heap has cooled to the soil temperature", "Kalt: der Haufen ist auf Bodentemperatur abgekühlt")},
    {"v": 0.5, "title": t("Mesophilic: core about 40 degC, 225 W through the surface", "Mesophil: Kern etwa 40 Grad C, 225 W über die Oberfläche")},
    {"v": 1, "title": t("Thermophilic peak: core 55 to 65 degC, 450 W through the surface", "Heißrotte: Kern 55 bis 65 Grad C, 450 W über die Oberfläche")},
]}
EMITTER_TEXT = t("Water vapour and warm air rising from the crown of the hot heap", "Wasserdampf und warme Luft über der Kuppe der heißen Rotte")
HATCH_TEXT = {
    "litter": t("Loose leaves and clippings", "Loses Laub und Schnittgut"),
    "crumb": t("Moist rotting compost", "Feuchte Rotte"),
    "humus": t("Mature compost", "Reifkompost"),
}
SECTION_TEXT = {
    "post": t("Larch post 90 x 90 mm, C24", "Lärchenpfosten 90 x 90 mm, C24"),
    "slat": t("Larch slat 24 x 120 mm, bending about its weak axis, C24", "Lärchenlatte 24 x 120 mm, Biegung um die schwache Achse, C24"),
}
SYMBOL_TEXT = {
    "title": t("Compost bin row, true extent", "Kompostanlage, wahre Ausdehnung"),
    "description": t("The row as one outline with its three bays toned from fresh to mature, for site plans.", "Die Anlage als ein Umriss mit ihren drei Kammern, von frisch bis reif getönt, für Lagepläne."),
    "note": t("True size: 1.41 m deep, 4.02 m long, posts 1.10 m high.", "Wahre Größe: 1,41 m tief, 4,02 m lang, Pfosten 1,10 m hoch."),
}


def BONE_TEXT(bid):
    """🦴️ The title of a bone."""
    if bid == "ground":
        return t("Ground reference: the soil the row stands on and the driven spikes of the ground sleeves that stay behind", "Bodenbezug: der Boden, auf dem die Anlage steht, und die eingeschlagenen Dorne der Bodenhülsen, die zurückbleiben")
    if bid.startswith("post-"):
        side, i = bid[5], bid[6]
        return t(f"{'Rear' if side == 'r' else 'Front'} post {i} from the soil line up, with its sleeve collar{'' if side == 'r' else ' and channel battens'}", f"{'Hinterer' if side == 'r' else 'Vorderer'} Pfosten {i} ab der Erdlinie, mit Hülsenkragen{'' if side == 'r' else ' und Führungsleisten'}")
    if bid == "wall-rear":
        return t("Rear wall: the long slats across all four rear posts", "Rückwand: die langen Latten über alle vier hinteren Pfosten")
    if bid.startswith("wall-"):
        i = int(bid[5])
        en = {1: "Right outer wall", 2: "Partition between bay 1 and bay 2", 3: "Partition between bay 2 and bay 3", 4: "Left outer wall"}[i]
        de = {1: "Rechte Außenwand", 2: "Trennwand zwischen Kammer 1 und 2", 3: "Trennwand zwischen Kammer 2 und 3", 4: "Linke Außenwand"}[i]
        return t(f"{en}: slats from the rear post forward", f"{de}: Latten vom hinteren Pfosten nach vorn")
    if bid.startswith("boards-"):
        b = bid[7]
        return t(f"Front boards of bay {b} that stay in their channels", f"Frontbretter von Kammer {b}, die in ihren Führungen bleiben")
    if bid.startswith("lift-2"):
        return t(f"Channel travel of board {bid[6].upper()} of bay 2: it slides up between the battens", f"Führungsweg von Brett {bid[6].upper()} der Kammer 2: es gleitet zwischen den Leisten nach oben")
    if bid.startswith("board-2"):
        return t(f"Removable board {bid[7].upper()} of bay 2, swung from the lifted position down onto the stack", f"Herausnehmbares Brett {bid[7].upper()} der Kammer 2, aus der angehobenen Lage auf den Stapel geschwenkt")
    if bid.startswith("heap-"):
        b = int(bid[5])
        return t({1: "Fresh green waste heaped in bay 1", 2: "Hot rotting heap in bay 2", 3: "Rest of the mature compost in bay 3"}[b], {1: "Frischer Grünschnitt, in Kammer 1 gehäuft", 2: "Heiße Rotte in Kammer 2", 3: "Rest des Reifkomposts in Kammer 3"}[b])
    return t("Stack of the three boards taken out of bay 3, on the ground in front of it", "Stapel der drei aus Kammer 3 genommenen Bretter, davor am Boden")


ANCHOR_TEXT = {
    "foot": lambda side, i: t(f"Foot of {'rear' if side == 'r' else 'front'} post {i} clamped in its ground sleeve", f"Fuß des {'hinteren' if side == 'r' else 'vorderen'} Pfostens {i}, in der Bodenhülse geklemmt"),
    "press": lambda side, i: t(f"Resultant of the heap pressure on {'rear' if side == 'r' else 'front'} post {i}, a third of the fill height up", f"Resultierende des Haufendrucks am {'hinteren' if side == 'r' else 'vorderen'} Pfosten {i}, auf einem Drittel der Füllhöhe"),
    "heap": lambda b: t(f"Heap of bay {b} resting on the open soil", f"Haufen der Kammer {b} auf dem offenen Boden"),
    "stack": t("Stack of boards on the ground in front of bay 3", "Bretterstapel am Boden vor Kammer 3"),
    "laid": t("First board of bay 2 laid on the ground in front of the bay", "Erstes Brett der Kammer 2, vor der Kammer auf den Boden gelegt"),
    "grip": lambda side: t(f"{'Left' if side == 'l' else 'Right'} hand of the worker on the top edge of board C", f"{'Linke' if side == 'l' else 'Rechte'} Hand der Arbeitskraft an der Oberkante von Brett C"),
    "steam": t("Crown of the hot heap where the vapour rises", "Kuppe der heißen Rotte, an der der Dampf aufsteigt"),
    "tip": t("Where a barrow load lands on the fresh heap", "Auftreffpunkt einer Schubkarrenladung auf dem frischen Haufen"),
    "fork": t("Face of the hot heap where the digging fork goes in", "Anschnitt der heißen Rotte, an dem die Grabegabel einsticht"),
    "lean": t("Top of front post 3 where a gardener leans", "Kopf des vorderen Pfostens 3, an dem sich eine Gärtnerin abstützt"),
}
LOAD_TEXT = {
    "pressure": lambda key: t(f"Heap pressure carried by {'rear' if key[0] == 'r' else 'front'} post {key[1]}", f"Haufendruck, vom {'hinteren' if key[0] == 'r' else 'vorderen'} Pfosten {key[1]} getragen"),
    "hold": lambda side: t(f"{'Left' if side == 'l' else 'Right'} hand carrying half of the 2.7 kg board", f"{'Linke' if side == 'l' else 'Rechte'} Hand trägt die Hälfte des 2,7-kg-Bretts"),
    "fork": t("Thrust of the digging fork into the opened heap", "Stoß der Grabegabel in den geöffneten Haufen"),
    "tip": t("A 60 kg barrow load of clippings tipped onto the fresh heap", "Eine Schubkarrenladung von 60 kg Schnittgut, auf den frischen Haufen gekippt"),
    "lean": t("A gardener leaning on the post while watching the heap", "Eine Gärtnerin stützt sich am Pfosten ab und betrachtet den Haufen"),
}
POSE_TEXT = {
    "in-service": (t("In service behind the depot", "Im Einsatz hinter dem Betriebshof"), t("The row stands in its ground sleeves on open soil: bay 1 heaped with fresh green waste above the posts, bay 2 full with the warm rotting heap behind six boards, bay 3 half emptied behind three boards, its other three stacked on the ground. The heaps press on fronts, rear wall and outer walls; a thin plume rises from bay 2.", "Die Anlage steht in ihren Bodenhülsen auf offenem Boden: Kammer 1 mit frischem Grünschnitt über die Pfosten gehäuft, Kammer 2 voll mit der warmen Rotte hinter sechs Brettern, Kammer 3 halb geleert hinter drei Brettern, die anderen drei am Boden gestapelt. Die Haufen drücken auf Fronten, Rückwand und Außenwände; über Kammer 2 steigt eine dünne Fahne auf.")),
    "maintenance": (t("Turning: the front of bay 2 opened", "Umsetzen: Front der Kammer 2 geöffnet"), t("The depot turns the hot heap into bay 3: the three upper boards of bay 2 are lifted out of their channels and laid on the ground, the fourth is clear of the posts in the worker's hands, the fork goes into the opened, steaming face. The two bottom boards stay and hold the foot of the heap.", "Der Betriebshof setzt die heiße Rotte in Kammer 3 um: die drei oberen Bretter der Kammer 2 sind aus den Führungen gehoben und am Boden abgelegt, das vierte ist über den Pfosten in den Händen der Arbeitskraft, die Gabel sticht in den geöffneten, dampfenden Anschnitt. Die zwei untersten Bretter bleiben und halten den Haufenfuß.")),
    "in-use": (t("In use on a cool morning", "In Benutzung an einem kühlen Morgen"), t("A barrow load of clippings is tipped onto the heap of bay 1 while a gardener leans on a front post; bay 2 is at its thermophilic peak and steams in the low sun.", "Eine Schubkarrenladung Schnittgut wird auf den Haufen der Kammer 1 gekippt, während sich eine Gärtnerin an einen vorderen Pfosten lehnt; Kammer 2 ist in der Heißrotte und dampft in der tiefen Sonne.")),
}
CLIP_TEXT = {
    "m": (t("Opening bay 2 for turning", "Kammer 2 zum Umsetzen öffnen"), t("Board by board the upper front of bay 2 is lifted out of its channels and swung down onto a stack in front of the bay; the last board ends in the worker's hands.", "Brett für Brett wird die obere Front der Kammer 2 aus den Führungen gehoben und auf einen Stapel vor der Kammer geschwenkt; das letzte Brett endet in den Händen der Arbeitskraft.")),
    "u": (t("A steaming morning", "Ein dampfender Morgen"), t("The plume over bay 2 swells and thins with the breeze, a barrow load lands on bay 1, a gardener leans on the post for a moment.", "Die Fahne über Kammer 2 schwillt und verweht mit dem Wind, eine Schubkarrenladung landet in Kammer 1, eine Gärtnerin lehnt sich kurz an den Pfosten.")),
    "ph-approach": t("Stepping up to the front", "An die Front treten"),
    "ph-f": t("Top board lifted out and laid down", "Oberstes Brett herausgehoben und abgelegt"),
    "ph-e": t("Second board lifted out and laid down", "Zweites Brett herausgehoben und abgelegt"),
    "ph-d": t("Third board lifted out and laid down", "Drittes Brett herausgehoben und abgelegt"),
    "ph-c": t("Fourth board lifted and held", "Viertes Brett angehoben und gehalten"),
    "ev-first": t("The top board starts to slide up", "Das oberste Brett beginnt zu gleiten"),
    "ev-laid": t("The first board lies on the ground", "Das erste Brett liegt am Boden"),
    "ev-hold": t("Both hands carry the fourth board", "Beide Hände tragen das vierte Brett"),
    "ev-open": t("The hot face of the heap is open to the air", "Der heiße Anschnitt des Haufens liegt frei"),
    "ph-steam": t("Steaming in still air", "Dampfen bei Windstille"),
    "ph-tip": t("A barrow load is tipped in", "Eine Schubkarre wird gekippt"),
    "ph-rest": t("Leaning and looking", "Anlehnen und Schauen"),
    "ev-tip-on": t("The load lands on the fresh heap", "Die Ladung trifft den frischen Haufen"),
    "ev-tip-off": t("The load has settled into the heap", "Die Ladung hat sich gesetzt"),
    "ev-lean-on": t("The gardener leans on the post", "Die Gärtnerin lehnt sich an den Pfosten"),
    "ev-lean-off": t("The gardener steps back", "Die Gärtnerin tritt zurück"),
    "ev-gust": t("A breath of wind thins the plume", "Ein Windhauch verdünnt die Fahne"),
}
THERMAL_ASSUMPTIONS = [
    t("Reference case: a cool, humid spring morning (9 degC air, low sun 350 W/m2), the weather in which a hot heap visibly steams; every value is an engineering estimate, nothing is measured.", "Bezugsfall: ein kühler, feuchter Frühlingsmorgen (9 Grad C Luft, tiefe Sonne 350 W/m2), das Wetter, in dem eine heiße Rotte sichtbar dampft; alle Werte sind Ingenieurschätzungen, nichts ist gemessen."),
    t("Decomposition heat: about 220 kg of dry matter in bay 2, half of it degraded within two months at 17 MJ/kg, gives a mean of about 360 W and a thermophilic peak of about 900 W; half of the peak leaves as latent heat with the vapour plume, 450 W is released through the heap surface at level 1 (Haug 1993, authored estimate). The heap has no nameplate: its rated power is passive, 0 W.", "Rottewärme: etwa 220 kg Trockenmasse in Kammer 2, davon die Hälfte in zwei Monaten mit 17 MJ/kg abgebaut, ergibt im Mittel etwa 360 W und in der Heißrotte etwa 900 W; die Hälfte der Spitze geht als latente Wärme mit der Dampffahne ab, 450 W treten bei Stufe 1 über die Haufenoberfläche aus (Haug 1993, Schätzung). Der Haufen hat kein Typenschild: seine Nennleistung ist passiv, 0 W."),
    t("Heap areas are the whole outer surface of each heap including the faces against soil, slats and boards; the pose states the share in contact. The heat capacity of a heap counts its outer 50 mm, the layer that follows the weather.", "Die Haufenflächen sind die gesamte Außenfläche jedes Haufens einschließlich der Flächen an Boden, Latten und Brettern; die Pose nennt den Kontaktanteil. Die Wärmekapazität eines Haufens zählt seine äußeren 50 mm, die Schicht, die dem Wetter folgt."),
    t("Weathered grey larch absorbs more sun (0.75) than fresh larch (0.55); wet rotten timber is darker (0.88) and holds more heat. The galvanised collars have lost part of their zinc: emissivity 0.45 between zinc patina and rust.", "Grau verwitterte Lärche nimmt mehr Sonne auf (0,75) als frische Lärche (0,55); nasses, verrottetes Holz ist dunkler (0,88) und speichert mehr Wärme. Die verzinkten Kragen haben einen Teil ihres Zinks verloren: Emissionsgrad 0,45 zwischen Zinkpatina und Rost."),
]
STRUCTURE_ASSUMPTIONS = [
    t("Eight posts 90 x 90 mm of larch (C24 values, service class 3) are clamped in drive-in ground sleeves and act as cantilevers from the soil line; the 750 mm spikes of the sleeves stay in the ground and are not modelled.", "Acht Pfosten 90 x 90 mm aus Lärche (Werte C24, Nutzungsklasse 3) sind in Einschlaghülsen geklemmt und wirken als Kragarme ab der Erdlinie; die 750-mm-Dorne der Hülsen bleiben im Boden und sind nicht modelliert."),
    t("The heaps stand on the soil and carry their own weight there; on the timber they act only by horizontal pressure, taken as 0.35 times unit weight times depth (method of DIN EN 1991-4, ratio estimated): 0.48 kN on the front of bay 1, 1.04 kN on bay 2, 0.14 kN on the low front and 0.61 kN on the rear of bay 3, shared by the two posts of each field and applied at a third of the fill height; the outer walls pass 0.52 kN and 0.34 kN to their posts sideways.", "Die Haufen stehen auf dem Boden und tragen dort ihr Eigengewicht; auf das Holz wirken sie nur mit waagrechtem Druck, angesetzt mit 0,35 mal Wichte mal Tiefe (Verfahren nach DIN EN 1991-4, Beiwert geschätzt): 0,48 kN auf die Front der Kammer 1, 1,04 kN auf Kammer 2, 0,14 kN auf die niedrige Front und 0,61 kN auf die Rückwand der Kammer 3, je Feld auf zwei Pfosten verteilt und auf einem Drittel der Füllhöhe angesetzt; die Außenwände geben 0,52 kN und 0,34 kN seitlich an ihre Pfosten ab."),
    t("Slats 24 x 120 mm span 1.29 m between posts and bend about their weak axis; the loose front boards 24 x 160 mm span 1.19 m between the batten channels and transfer no moment. Masses are volume times density (weathered larch 600, rotten 700, fresh 590 kg/m3; green waste 250, rotting compost 550, mature compost 750 kg/m3; 0.86 kg per sleeve collar).", "Latten 24 x 120 mm spannen 1,29 m zwischen den Pfosten und biegen um die schwache Achse; die losen Frontbretter 24 x 160 mm spannen 1,19 m zwischen den Leistenführungen und übertragen kein Moment. Massen sind Volumen mal Dichte (verwitterte Lärche 600, verrottet 700, frisch 590 kg/m3; Grünschnitt 250, Rotte 550, Reifkompost 750 kg/m3; 0,86 kg je Hülsenkragen)."),
    t("In use a 60 kg barrow load lands on the heap of bay 1 and raises the pressure on the timber by about 8 %; a leaning person pushes 150 N on a post head (DIN EN 1991-1-1, estimate). In the turning pose the opened front of bay 2 carries only the pressure on its two bottom boards.", "In Benutzung trifft eine Schubkarrenladung von 60 kg den Haufen der Kammer 1 und erhöht den Druck auf das Holz um etwa 8 %; eine angelehnte Person drückt mit 150 N auf einen Pfostenkopf (DIN EN 1991-1-1, Schätzung). Beim Umsetzen trägt die geöffnete Front der Kammer 2 nur den Druck auf ihre zwei untersten Bretter."),
]

REP_DECISIONS = {
    50: {
        "silhouette": t("True size: eight 90 mm posts with weathered sloping tops and sleeve collars, every 24 x 120 mm slat with its 45 mm gap, the 30 mm channel battens, every 160 mm front board, the heaps with their mounds, the stack of three boards.", "Wahre Größe: acht 90-mm-Pfosten mit verwitterten Schrägköpfen und Hülsenkragen, jede Latte 24 x 120 mm mit ihrem 45-mm-Spalt, die 30-mm-Führungsleisten, jedes 160-mm-Frontbrett, die Haufen mit ihren Kuppen, der Stapel aus drei Brettern."),
        "retained": t("Bays 1.20 m clear at 1.29 m centres, row 4.01 m long and 1.40 m deep, posts 1.10 m, slats to 0.985 m, six boards to 0.96 m; bay 3 with three boards.", "Kammern 1,20 m licht im Raster 1,29 m, Anlage 4,01 m lang und 1,40 m tief, Pfosten 1,10 m, Latten bis 0,985 m, sechs Bretter bis 0,96 m; Kammer 3 mit drei Brettern."),
        "merged": t("Each heap is a base with a mound; leaves, clippings and crumbs are a hatch.", "Jeder Haufen ist ein Sockel mit Kuppe; Laub, Schnittgut und Krümel sind eine Schraffur."),
        "omitted": t("Screw shanks, the spikes of the sleeves below ground, single leaves and twigs as bodies.", "Schraubenschäfte, die Dorne der Hülsen im Boden, einzelne Blätter und Zweige als Körper."),
        "thinElements": t("Screw heads are 10 mm discs, rot fringes, drying checks, twigs, fork marks and chalk marks are strokes inside the outlines.", "Schraubenköpfe sind 10-mm-Scheiben, Fäulnissäume, Trockenrisse, Zweige, Gabelspuren und Kreidezeichen sind Striche innerhalb der Umrisse."),
        "hatching": t("Stipple for the loose green waste, dots for the moist rotting heap, cross-hatch for the mature compost, in the plan and on the mounds.", "Punktierung für den lockeren Grünschnitt, Punkte für die feuchte Rotte, Kreuzschraffur für den Reifkompost, im Grundriss und auf den Kuppen."),
        "styles": t("Tones separate grey slats, black rotten foot timber, pale fresh timber and the three composts from olive to black-brown.", "Tonwerte trennen graue Latten, schwarzes verrottetes Fußholz, helles Frischholz und die drei Komposte von oliv bis schwarzbraun."),
        "overlays": t("The plume over bay 2 and the pressure on the posts come from the thermal and structural views.", "Die Fahne über Kammer 2 und der Druck auf die Pfosten kommen aus der Thermik- und der Tragwerksansicht."),
    },
    100: {
        "silhouette": t("Posts square with sleeve collars, each channel one 86 x 30 mm block, the walls typified to five slats of 125 mm with 87.5 mm gaps, the fronts as panels with the rotten bottom board and the fresh board apart, heaps as base and mound.", "Pfosten rechteckig mit Hülsenkragen, jede Führung ein Block 86 x 30 mm, die Wände auf fünf Latten von 125 mm mit 87,5 mm Spalt typisiert, die Fronten als Tafeln mit abgesetztem verrottetem Fußbrett und frischem Brett, Haufen als Sockel und Kuppe."),
        "retained": t("Bay grid 1.29 m, length 4.01 m, depth 1.40 m, post height 1.10 m, wall height 1.0 m, front heights 0.96, 0.96 and 0.48 m, the four removable boards of bay 2.", "Kammerraster 1,29 m, Länge 4,01 m, Tiefe 1,40 m, Pfostenhöhe 1,10 m, Wandhöhe 1,0 m, Fronthöhen 0,96, 0,96 und 0,48 m, die vier herausnehmbaren Bretter der Kammer 2."),
        "merged": t("Six slats became five so that the gaps print down to 1:150; the two battens of a channel are one block; fixed boards are panels; the stack is one block.", "Aus sechs Latten wurden fünf, damit die Spalte bis 1:150 drucken; die zwei Leisten einer Führung sind ein Block; feste Bretter sind Tafeln; der Stapel ist ein Block."),
        "omitted": t("Sloping post tops, screw heads, the small lumps on the fresh heap, chalk marks.", "Schräge Pfostenköpfe, Schraubenköpfe, die kleinen Buckel auf dem frischen Haufen, Kreidezeichen."),
        "thinElements": t("Board joints, rot fringe, the stumps of the broken slat and twigs are strokes.", "Brettfugen, Fäulnissaum, die Stümpfe der gebrochenen Latte und Zweige sind Striche."),
        "hatching": t("The three compost hatches of 1:50 at a spacing that prints.", "Die drei Kompostschraffuren aus 1:50 in druckbarem Abstand."),
        "styles": t("Same tone order as 1:50.", "Gleiche Tonfolge wie 1:50."),
        "overlays": t("Plume and loads from the thermal and structural views.", "Fahne und Lasten aus der Thermik- und der Tragwerksansicht."),
    },
    200: {
        "silhouette": t("Posts with 100 mm foot blocks, walls typified to four slats of 150 mm with 120 mm gaps drawn 30 mm thick, fronts as 30 mm panels reaching the posts, heaps as base and low mound.", "Pfosten mit 100-mm-Fußblöcken, Wände auf vier Latten von 150 mm mit 120 mm Spalt typisiert und 30 mm dick gezeichnet, Fronten als 30-mm-Tafeln bis an die Pfosten, Haufen als Sockel und flache Kuppe."),
        "retained": t("Three bays at 1.29 m, length 4.02 m, depth 1.41 m, heights 1.10 and 1.0 m, the low front of bay 3, the gap of the broken slat.", "Drei Kammern im Raster 1,29 m, Länge 4,02 m, Tiefe 1,41 m, Höhen 1,10 und 1,0 m, die niedrige Front der Kammer 3, die Lücke der gebrochenen Latte."),
        "merged": t("Channels are taken into the posts; slats and boards are widened from 24 to 30 mm; the mature heap is one wedge.", "Führungen gehen in den Pfosten auf; Latten und Bretter sind von 24 auf 30 mm verbreitert; der Reifkompost ist ein Keil."),
        "omitted": t("Battens, screw heads, rot fringes, hatches.", "Leisten, Schraubenköpfe, Fäulnissäume, Schraffuren."),
        "thinElements": t("One joint line on the full front and one twig stroke.", "Eine Fugenlinie auf der vollen Front und ein Zweigstrich."),
        "hatching": t("None: the composts read by tone.", "Keine: die Komposte lesen sich über den Ton."),
        "styles": t("Same tone order as 1:50.", "Gleiche Tonfolge wie 1:50."),
        "overlays": t("Plume and loads from the thermal and structural views.", "Fahne und Lasten aus der Thermik- und der Tragwerksansicht."),
    },
    500: {
        "silhouette": t("A comb of closed 75 mm wall slabs between eight 90 mm posts, three fronts of different height, three heaps, the stack as a 75 mm bar: 8 x 2.8 mm on paper.", "Ein Kamm aus geschlossenen 75-mm-Wandscheiben zwischen acht 90-mm-Pfosten, drei Fronten verschiedener Höhe, drei Haufen, der Stapel als 75-mm-Balken: 8 x 2,8 mm auf dem Papier."),
        "retained": t("Length 3.96 m, depth 1.38 m, post height 1.10 m, the three bays and the open front of bay 3.", "Länge 3,96 m, Tiefe 1,38 m, Pfostenhöhe 1,10 m, die drei Kammern und die offene Front der Kammer 3."),
        "merged": t("Slats and gaps are closed slabs widened from 24 to 75 mm and centred on the post lines; boards are 75 mm panels; the stack is widened from 72 to 75 mm; each heap is one mass.", "Latten und Spalte sind geschlossene Scheiben, von 24 auf 75 mm verbreitert und auf die Pfostenachsen gesetzt; Bretter sind 75-mm-Tafeln; der Stapel ist von 72 auf 75 mm verbreitert; jeder Haufen ist eine Masse."),
        "omitted": t("Air gaps, battens, the 3 mm step of the sleeves, every stroke.", "Luftspalte, Leisten, der 3-mm-Absatz der Hülsen, alle Striche."),
        "thinElements": t("None.", "Keine."),
        "hatching": t("None.", "Keine."),
        "styles": t("Rot band, grey field, fresh band and three compost tones.", "Fäulnisband, graues Feld, Frischholzband und drei Komposttöne."),
        "overlays": t("Plume and loads from the thermal and structural views.", "Fahne und Lasten aus der Thermik- und der Tragwerksansicht."),
    },
}
VOLUME_DECISIONS = {
    50: [
        t("Body for 7.5 mm: posts as prisms with a 15 mm top slope, sleeve collars 96 mm square and 150 mm high around the post feet, every slat and board a box at its true section, two 30 mm battens per channel with a 26 mm slot, heaps as a box base to the walls with ellipsoid mounds and two lumps on the fresh heap, three stacked boards.", "Körper für 7,5 mm: Pfosten als Prismen mit 15 mm Kopfschräge, Hülsenkragen 96 mm im Quadrat und 150 mm hoch um die Pfostenfüße, jede Latte und jedes Brett ein Quader im wahren Querschnitt, zwei 30-mm-Leisten je Führung mit 26 mm Schlitz, Haufen als Quadersockel bis an die Wände mit Ellipsoidkuppen und zwei Buckeln auf dem frischen Haufen, drei gestapelte Bretter."),
        t("Thermal: every body solid is the surface of its region; the plume outlet is a shallow cap on the crown of the hot heap. Structure: posts, slats and boards are the members, sleeve collars and battens the joints, one mass marker per loaded bone.", "Thermik: jeder Körper ist die Oberfläche seiner Region; der Fahnenauslass ist eine flache Kappe auf der Kuppe der heißen Rotte. Tragwerk: Pfosten, Latten und Bretter sind die Stäbe, Hülsenkragen und Leisten die Knoten, je belastetem Knochen eine Massenmarke."),
    ],
    100: [
        t("Body for 15 mm: square posts, the two battens of a channel merged into one 86 x 30 mm block, five typified slats of 125 mm per wall instead of six of 120 mm, fixed boards merged into panels with the rotten bottom board and the fresh board apart, the fresh heap without its lumps, the mature heap with a five-point profile, the stack one 72 mm block.", "Körper für 15 mm: rechteckige Pfosten, die zwei Leisten einer Führung zu einem Block 86 x 30 mm verschmolzen, fünf typisierte Latten von 125 mm je Wand statt sechs von 120 mm, feste Bretter zu Tafeln verschmolzen mit abgesetztem verrottetem Fußbrett und frischem Brett, der frische Haufen ohne Buckel, der Reifkompost mit Fünfpunktprofil, der Stapel ein 72-mm-Block."),
        t("Thermal and structure follow the merged body: panels and typified slats are the members.", "Thermik und Tragwerk folgen dem verschmolzenen Körper: Tafeln und typisierte Latten sind die Stäbe."),
    ],
    200: [
        t("Body for 30 mm: slats and boards widened from 24 to 30 mm, four typified slats of 150 mm per wall, no battens (the panels reach the posts), sleeves as 100 mm foot blocks, heaps with rounded numbers and a plain wedge in bay 3.", "Körper für 30 mm: Latten und Bretter von 24 auf 30 mm verbreitert, vier typisierte Latten von 150 mm je Wand, keine Leisten (die Tafeln reichen bis an die Pfosten), Hülsen als 100-mm-Fußblöcke, Haufen mit gerundeten Maßen und ein schlichter Keil in Kammer 3."),
        t("The front of bay 2 keeps its true outer face at 0.657 m and is widened towards the heap only (0.627 to 0.657 m): the outer face is the one a removed board lies on, so the laid boards rest on the ground instead of sinking 3 mm into it.", "Die Front der Kammer 2 behält ihre wahre Außenfläche bei 0,657 m und ist nur zum Haufen hin verbreitert (0,627 bis 0,657 m): auf der Außenfläche liegt ein herausgenommenes Brett, so ruhen die abgelegten Bretter auf dem Boden, statt 3 mm einzusinken."),
        t("Thermal and structure reference the widened solids; the outlet cap is 60 mm thick.", "Thermik und Tragwerk verweisen auf die verbreiterten Körper; die Auslasskappe ist 60 mm dick."),
    ],
    500: [
        t("Body for 75 mm: posts stand on sleeve feet of their own section, each wall is a closed slab widened from 24 to 75 mm on the post line and split into bands of rotten, grey and fresh timber so that every region keeps its surface (the gap of the broken slat is closed), fronts are 75 mm panels taking in their rotten bottom board, the removable boards are 75 mm thick, the heaps are plain masses (only the fresh heap keeps its mound above the posts), the stack is widened from 72 to 75 mm.", "Körper für 75 mm: die Pfosten stehen auf Hülsenfüßen ihres eigenen Querschnitts, jede Wand ist eine geschlossene, von 24 auf 75 mm verbreiterte Scheibe auf der Pfostenachse, geteilt in Bänder aus verrottetem, grauem und frischem Holz, damit jede Region ihre Fläche behält (die Lücke der gebrochenen Latte ist geschlossen), Fronten sind 75-mm-Tafeln samt verrottetem Fußbrett, die herausnehmbaren Bretter 75 mm dick, die Haufen schlichte Massen (nur der frische Haufen behält seine Kuppe über den Pfosten), der Stapel von 72 auf 75 mm verbreitert."),
        t("The front of bay 2 keeps its true outer face at 0.657 m and is widened towards the heap only (0.582 to 0.657 m, the heap ends there): the outer face is the one a removed board lies on, so the laid boards rest on the ground instead of sinking 25 mm into it.", "Die Front der Kammer 2 behält ihre wahre Außenfläche bei 0,657 m und ist nur zum Haufen hin verbreitert (0,582 bis 0,657 m, dort endet der Haufen): auf der Außenfläche liegt ein herausgenommenes Brett, so ruhen die abgelegten Bretter auf dem Boden, statt 25 mm einzusinken."),
        t("The model is minimal for this object: fewer solids would lose a bay, a region or a moving board.", "Das Modell ist für dieses Objekt minimal: weniger Körper würden eine Kammer, eine Region oder ein bewegliches Brett verlieren."),
    ],
}
