"""🗣️ The bilingual texts, materials and references of `used-motorised-valve-crate`, imported by its generator.

@see ./author-used-motorised-valve-crate.py
"""


def t(en, de):
    """📝 One bilingual text."""
    return {"en": en, "de": de}


def dez(x):
    """🇩🇪 A number with a decimal comma."""
    return str(x).replace(".", ",")


BONE_TEXT = {
    "yard": t("Hall floor of the component exchange", "Hallenboden der Bauteilbörse"),
    "pallet": t("EUR pallet 1200 x 800 x 144 mm", "Europalette 1200 x 800 x 144 mm"),
    "crate": t("Slatted crate with floor, corner posts and the wood-wool bed", "Lattenkiste mit Boden, Eckpfosten und Holzwollbett"),
    "valves-threaded": t("Seven threaded three-way valves with their actuators, standing in the wool", "Sieben Dreiwegeventile mit Außengewinde samt Antrieben, in der Holzwolle stehend"),
    "valves-flanged": t("Two flanged two-way valves DN 50 with their actuators, standing on their flange rims", "Zwei Durchgangsventile DN 50 mit Flanschen samt Antrieben, auf den Flanschrändern stehend"),
    "hero-shift": t("Way of the eighth three-way valve from the crate to the mixing loop (massless)", "Weg des achten Dreiwegeventils von der Kiste zum Mischkreis (masselos)"),
    "hero": t("Three-way valve DN 32 with yoke and actuator, the one that is lifted out and reinstalled", "Dreiwegeventil DN 32 mit Joch und Antrieb, das herausgehoben und wieder eingebaut wird"),
    "hero-stem": t("Stem with coupling, 15 mm stroke", "Spindel mit Kupplung, 15 mm Hub"),
    "stub-hot-shift": t("Way of the hot pipe offcut to port A (massless)", "Weg des heißen Rohrstücks zu Tor A (masselos)"),
    "stub-hot": t("Insulated pipe offcut DN 32, flow side (lies in the crate)", "Gedämmtes Rohrstück DN 32, Vorlaufseite (liegt in der Kiste)"),
    "stub-mixed-shift": t("Way of the mixed pipe offcut to port AB (massless)", "Weg des Mischwasser-Rohrstücks zu Tor AB (masselos)"),
    "stub-mixed": t("Insulated pipe offcut DN 32, mixed side (lies in the crate)", "Gedämmtes Rohrstück DN 32, Mischwasserseite (liegt in der Kiste)"),
    "stub-cool-shift": t("Way of the cool pipe offcut to port B (massless)", "Weg des kühlen Rohrstücks zu Tor B (masselos)"),
    "stub-cool": t("Insulated pipe offcut DN 32, bypass side (stands upright in the crate; its axis is vertical)", "Gedämmtes Rohrstück DN 32, Beimischseite (steht aufrecht in der Kiste; seine Achse ist senkrecht)"),
}

ANCHOR_TEXT = {
    "pallet-ground-rear": t("Floor under the rear row of pallet blocks", "Boden unter der hinteren Klotzreihe der Palette"),
    "pallet-ground-mid": t("Floor under the middle row of pallet blocks", "Boden unter der mittleren Klotzreihe der Palette"),
    "pallet-ground-front": t("Floor under the front row of pallet blocks", "Boden unter der vorderen Klotzreihe der Palette"),
    "hand-rear": t("Hand under the run at port A", "Hand unter dem Durchgang bei Tor A"),
    "hand-front": t("Hand under the run at port AB", "Hand unter dem Durchgang bei Tor AB"),
    "union-hot": t("Union at port A, carried by the hot pipe", "Verschraubung an Tor A, vom heißen Rohr getragen"),
    "union-mixed": t("Union at port AB, carried by the mixed pipe", "Verschraubung an Tor AB, vom Mischwasserrohr getragen"),
    "clamp-hot": t("Pipe clamp on the hot pipe", "Rohrschelle am heißen Rohr"),
    "clamp-mixed": t("Pipe clamp on the mixed pipe", "Rohrschelle am Mischwasserrohr"),
    "clamp-cool": t("Pipe clamp on the bypass pipe", "Rohrschelle am Beimischrohr"),
    "water-valve": t("Centre of the water in the valve body", "Schwerpunkt des Wassers im Ventilgehäuse"),
    "water-hot": t("Centre of the water in the hot offcut", "Schwerpunkt des Wassers im heißen Rohrstück"),
    "water-mixed": t("Centre of the water in the mixed offcut", "Schwerpunkt des Wassers im Mischwasser-Rohrstück"),
    "water-cool": t("Centre of the water in the cool offcut", "Schwerpunkt des Wassers im kühlen Rohrstück"),
}

REGION_TEXT = {
    "pallet": t("EUR pallet", "Europalette"),
    "crate": t("Crate slats, posts and floor", "Latten, Pfosten und Boden der Kiste"),
    "bedding": t("Wood-wool bed", "Holzwollbett"),
    "valve-bodies": t("Bodies, bonnets, yokes and stems of the nine stored valves (drained, no power)", "Gehäuse, Oberteile, Joche und Spindeln der neun gelagerten Ventile (entleert, ohne Leistung)"),
    "actuators": t("Actuator housings, hand levers and cut cables of the nine stored valves", "Antriebsgehäuse, Handhebel und gekappte Kabel der neun gelagerten Ventile"),
    "hero-body": t("Body, bonnet and yoke of the reinstalled valve (uninsulated, at the mixed temperature)", "Gehäuse, Oberteil und Joch des wieder eingebauten Ventils (ungedämmt, auf Mischtemperatur)"),
    "hero-actuator": t("Actuator of the reinstalled valve, 2.5 W while it runs", "Antrieb des wieder eingebauten Ventils, 2,5 W im Lauf"),
    "stub-hot": t("Insulated flow pipe at port A, 70 degC", "Gedämmtes Vorlaufrohr an Tor A, 70 °C"),
    "stub-mixed": t("Insulated mixed pipe at port AB, 40 to 70 degC", "Gedämmtes Mischwasserrohr an Tor AB, 40 bis 70 °C"),
    "stub-cool": t("Insulated bypass pipe at port B, 40 degC", "Gedämmtes Beimischrohr an Tor B, 40 °C"),
}

OPERATING_LEVELS = [
    {"v": 0, "title": t("Drained in the crate", "Entleert in der Kiste")},
    {"v": 0.5, "title": t("In service, stem down: port A shut, mixed water 40 degC", "In Betrieb, Spindel unten: Tor A zu, Mischwasser 40 °C")},
    {"v": 0.75, "title": t("Half stroke: mixed water 55 degC", "Halber Hub: Mischwasser 55 °C")},
    {"v": 1, "title": t("Full stroke of 15 mm: port A open, mixed water 70 degC", "Voller Hub von 15 mm: Tor A offen, Mischwasser 70 °C")},
]

POSE_TEXT = {
    "stored": (t("Stored in the crate", "In der Kiste gelagert"), t("Ten drained valves stand upright in 50 mm of wood wool in a slatted crate on a EUR pallet in the dealer's hall: two rows of four threaded three-way valves with port B pressed into the wool, between them two flanged two-way valves on their flange rims, beside those three insulated pipe offcuts, two lying and one upright. The actuators with their hand levers stand above the rim; every signal cable is cut a hand's breadth from its gland.", "Zehn entleerte Ventile stehen aufrecht in 50 mm Holzwolle in einer Lattenkiste auf einer Europalette in der Halle des Händlers: zwei Reihen aus je vier Dreiwegeventilen mit Außengewinde, das Tor B in die Wolle gedrückt, dazwischen zwei Flansch-Durchgangsventile auf ihren Flanschrändern, daneben drei gedämmte Rohrstücke, zwei liegend und eines aufrecht. Die Antriebe mit ihren Handhebeln stehen über den Kistenrand; jedes Signalkabel ist eine Handbreit hinter der Verschraubung gekappt.")),
    "lifted": (t("One valve held in two hands", "Ein Ventil in zwei Händen"), t("Two hands under the run lift the DN 32 three-way valve with its actuator, 3.1 kg, 450 mm straight up out of the wool; crate, pallet and the other nine valves stay where they are.", "Zwei Hände unter dem Durchgang heben das Dreiwegeventil DN 32 mit seinem Antrieb, 3,1 kg, 450 mm gerade aus der Holzwolle; Kiste, Palette und die anderen neun Ventile bleiben stehen.")),
    "reinstalled": (t("Reinstalled, mixing at half stroke", "Wieder eingebaut, mischt bei halbem Hub"), t("Beside the crate the valve sits again in a pipe loop 1.20 m above the floor, between the three insulated offcuts: flow water of 70 degC enters port A from behind, return water of 40 degC rises into port B from below, and at half stroke 55 degC leave port AB ahead. Unions and three pipe clamps carry valve and pipes.", "Neben der Kiste sitzt das Ventil wieder in einem Rohrkreis 1,20 m über dem Boden zwischen den drei gedämmten Rohrstücken: Vorlaufwasser mit 70 °C tritt von hinten in Tor A, Rücklaufwasser mit 40 °C steigt von unten in Tor B, und bei halbem Hub verlassen 55 °C das Tor AB nach vorn. Verschraubungen und drei Rohrschellen tragen Ventil und Rohre.")),
    "reinstalled-closed": (t("Reinstalled, stem down", "Wieder eingebaut, Spindel unten"), t("The same loop with the stem at the lower end of its stroke: port A is shut, only return water of 40 degC passes from B to AB.", "Derselbe Kreis mit der Spindel am unteren Hubende: Tor A ist geschlossen, nur Rücklaufwasser mit 40 °C fließt von B nach AB.")),
    "reinstalled-open": (t("Reinstalled, stem up", "Wieder eingebaut, Spindel oben"), t("The same loop with the stem raised by its full 15 mm: port B is shut, flow water of 70 degC passes straight from A to AB.", "Derselbe Kreis mit der um volle 15 mm gehobenen Spindel: Tor B ist geschlossen, Vorlaufwasser mit 70 °C fließt gerade von A nach AB.")),
}

CLIP_TEXT = {
    "lift": {"title": t("Lift one valve out of the crate", "Ein Ventil aus der Kiste heben"), "description": t("Two hands reach under the run of the DN 32 valve and raise it 450 mm out of the wood wool in three seconds.", "Zwei Hände greifen unter den Durchgang des Ventils DN 32 und heben es in drei Sekunden 450 mm aus der Holzwolle.")},
    "stem-stroke": {"title": t("Stem stroke of the reinstalled valve", "Spindelhub des wieder eingebauten Ventils"), "description": t("Time lapse of the 150 s running time in ten seconds: the actuator raises the stem by 15 mm, the coupling travels up the yoke, and the mixed water at port AB climbs from 40 to 70 degC.", "Zeitraffer der Laufzeit von 150 s in zehn Sekunden: der Antrieb hebt die Spindel um 15 mm, die Kupplung wandert im Joch nach oben, und das Mischwasser an Tor AB steigt von 40 auf 70 °C.")},
}

THERMAL_ASSUMPTIONS = [
    t("Stored and lifted, everything is drained and at the hall temperature of 12 degC. The nine stored valves draw no power (0 W passive, stated on their bodies); the only rated power of the asset is the 2.5 W the actuator of the reinstalled valve draws while it runs (24 V synchronous motor, electrical input).", "Gelagert und angehoben ist alles entleert und auf der Hallentemperatur von 12 °C. Die neun gelagerten Ventile nehmen keine Leistung auf (0 W passiv, an ihren Gehäusen angegeben); die einzige Nennleistung des Assets sind die 2,5 W, die der Antrieb des wieder eingebauten Ventils im Lauf aufnimmt (Synchronmotor 24 V, elektrische Aufnahme)."),
    t("Mixing loop: flow 70 degC at port A, return 40 degC at port B. The operating level states the stem position: 0.5 is the lower end (mixed water 40 degC), 1 the upper end (70 degC), linear in between as for a linear characteristic of the through path and a complementary bypass; 0.75 is half stroke with 55 degC.", "Mischkreis: Vorlauf 70 °C an Tor A, Rücklauf 40 °C an Tor B. Die Betriebsstufe nennt die Spindelstellung: 0,5 ist das untere Ende (Mischwasser 40 °C), 1 das obere (70 °C), dazwischen linear wie bei linearer Kennlinie des Durchgangs und komplementärem Beimischweg; 0,75 ist der halbe Hub mit 55 °C."),
    t("Each pipe offcut is water behind 3.25 mm of steel and 30 mm of foil-faced mineral wool (0.04 W/mK, 0.75 m2K/W on the flat equivalent); the valve body is bare bronze of about 5 mm and runs at the mixed temperature.", "Jedes Rohrstück ist Wasser hinter 3,25 mm Stahl und 30 mm alukaschierter Mineralwolle (0,04 W/mK, flächenäquivalent 0,75 m2K/W); das Ventilgehäuse ist blanker Rotguss von etwa 5 mm und liegt auf Mischtemperatur."),
    t("Aged surfaces: grey weathered softwood (emissivity 0.9), bronze with a brown oxide film (0.6 instead of 0.1 when polished), grey cast iron with chalked blue enamel and rust at the flange faces (0.9), yellowed ABS housings (0.92), dull zinc-plated yoke posts (0.28), dented aluminium foil on the pipe shells (0.2 instead of 0.05 when new).", "Gealterte Oberflächen: vergrautes Nadelholz (Emissionsgrad 0,9), Rotguss mit braunem Oxidfilm (0,6 statt 0,1 poliert), Grauguss mit gekreidetem blauem Lack und Rost an den Dichtflächen (0,9), vergilbte ABS-Gehäuse (0,92), matte verzinkte Jochsäulen (0,28), verbeulte Alufolie auf den Rohrschalen (0,2 statt 0,05 neu)."),
]


def structure_assumptions(pallet, crate, threaded, flanged, hero, stub, total):
    """🏗️ The structural assumptions with the masses of the generator."""
    return [
        t("Supports per pose: stored, the three rows of pallet blocks on the hall floor; lifted, in addition two hands under the run of the lifted valve; reinstalled, the two unions at ports A and AB and one clamp on each of the three pipes, while pallet and crate stay on the floor.", "Lager je Pose: gelagert die drei Klotzreihen der Palette auf dem Hallenboden; angehoben zusätzlich zwei Hände unter dem Durchgang des gehobenen Ventils; wieder eingebaut die zwei Verschraubungen an Tor A und AB und je eine Schelle an den drei Rohren, während Palette und Kiste am Boden bleiben."),
        t(f"Masses: pallet {pallet} kg (softwood at 550 kg/m3 with nails), crate with 2.6 kg of wood wool {crate} kg, seven threaded valves with actuators {threaded} kg (bodies 1.7, 2.2, 3.5 and 4.8 kg for DN 25 to DN 50, actuators 0.9 and 1.6 kg), two flanged valves with actuators {flanged} kg, the lifted valve {hero} kg, three pipe offcuts of {stub} kg; total {total} kg.", f"Massen: Palette {dez(pallet)} kg (Nadelholz mit 550 kg/m3 samt Nägeln), Kiste mit 2,6 kg Holzwolle {dez(crate)} kg, sieben Gewindeventile mit Antrieben {dez(threaded)} kg (Gehäuse 1,7, 2,2, 3,5 und 4,8 kg für DN 25 bis DN 50, Antriebe 0,9 und 1,6 kg), zwei Flanschventile mit Antrieben {dez(flanged)} kg, das gehobene Ventil {dez(hero)} kg, drei Rohrstücke von je {dez(stub)} kg; gesamt {dez(total)} kg."),
        t("Load path when stored: valves on the wood-wool bed, bed on the 20 mm crate floor, floor on the five deck boards, deck on three cross boards, nine blocks and three bottom boards. The slats and posts only keep the valves from tipping.", "Lastpfad im Lager: Ventile auf dem Holzwollbett, Bett auf dem 20 mm starken Kistenboden, Boden auf den fünf Deckbrettern, Deck auf drei Querbrettern, neun Klötzen und drei Bodenbrettern. Latten und Pfosten sichern die Ventile nur gegen Kippen."),
        t("Reinstalled, valve and pipes hold 1.1 l of water; the actuator thrust of 400 N on the stem is an internal force between yoke and body and is not drawn as a load.", "Wieder eingebaut fassen Ventil und Rohre 1,1 l Wasser; die Stellkraft des Antriebs von 400 N auf die Spindel ist eine innere Kraft zwischen Joch und Gehäuse und nicht als Last gezeichnet."),
    ]


def summary_text(total):
    """📰 The summary of the asset."""
    return t(
        f"Ten used motorised control valves in a slatted timber crate on a EUR pallet, 1.20 x 0.80 x 0.58 m, {total:.0f} kg: eight threaded three-way mixing valves DN 25 to DN 50 and two flanged two-way valves DN 50 stand upright in wood wool, each with its linear actuator, hand lever, hemp remnants on the threads and a cut signal cable; three insulated pipe offcuts lie beside them. One DN 32 valve is held in two hands and is reinstalled between the offcuts, mixing 70 degC flow and 40 degC return water over a stem stroke of 15 mm.",
        f"Zehn gebrauchte Motorregelventile in einer Lattenkiste aus Holz auf einer Europalette, 1,20 x 0,80 x 0,58 m, {total:.0f} kg: acht Dreiwege-Mischventile DN 25 bis DN 50 mit Außengewinde und zwei Flansch-Durchgangsventile DN 50 stehen aufrecht in Holzwolle, jedes mit linearem Stellantrieb, Handhebel, Hanfresten an den Gewinden und gekapptem Signalkabel; drei gedämmte Rohrstücke liegen daneben. Ein Ventil DN 32 wird in zwei Händen gehalten und zwischen den Rohrstücken wieder eingebaut, wo es über einen Spindelhub von 15 mm Vorlaufwasser mit 70 °C und Rücklaufwasser mit 40 °C mischt.",
    )


def notes_text(total):
    """🪶 The provenance notes of the asset."""
    return t(
        f"Typical PN 16 seat valves with linear actuators of the 1990s and 2000s: threaded three-way valves with external thread G 1 1/2 (DN 25), G 2 (DN 32), G 2 1/4 (DN 40) and G 2 3/4 (DN 50), 105, 120, 130 and 150 mm long, and flanged two-way valves DN 50 of 230 mm face to face with flanges of 165 mm. One product page of a threaded three-way seat valve PN 16 was opened on 2026-12-24 for the stroke (15 mm) and the weight of a DN 32 body (2.1 kg); every other dimension and mass is typical of the class (authored-estimate). Crate, wood-wool bed and the three pipe offcuts are authored; total {total} kg. Nothing is measured, no product is reproduced.",
        f"Typische Sitzventile PN 16 mit linearen Stellantrieben der 1990er und 2000er Jahre: Dreiwegeventile mit Außengewinde G 1 1/2 (DN 25), G 2 (DN 32), G 2 1/4 (DN 40) und G 2 3/4 (DN 50), 105, 120, 130 und 150 mm lang, sowie Flansch-Durchgangsventile DN 50 mit 230 mm Baulänge und Flanschen von 165 mm. Eine Produktseite eines Dreiwege-Sitzventils PN 16 mit Außengewinde wurde am 24.12.2026 für den Hub (15 mm) und das Gewicht eines Gehäuses DN 32 (2,1 kg) geöffnet; alle anderen Maße und Massen sind typisch für die Klasse (authored-estimate). Kiste, Holzwollbett und die drei Rohrstücke sind entworfen; gesamt {dez(total)} kg. Nichts ist gemessen, kein Produkt ist nachgebildet.",
    )


def material(id_, en, de, emissivity, absorptivity, density, conductivity, heat, reference, modulus=None, strength=None):
    """🧱 One material."""
    m = {"id": id_, "title": t(en, de), "emissivity": emissivity, "solarAbsorptivity": absorptivity, "densityKgM3": density, "conductivityWmK": conductivity, "specificHeatJKgK": heat}
    if modulus:
        m.update(elasticModulusPa=modulus, strengthPa=strength)
    m.update(source="literature", reference=reference)
    return m


MATERIALS = [
    material("pallet-timber", "Pallet softwood, grey and scuffed", "Paletten-Nadelholz, vergraut und abgestoßen", 0.9, 0.7, 550, 0.13, 1600, "en-13698-1", 9e9, 18e6),
    material("crate-timber", "Sawn spruce slats C16, weathered grey", "Sägeraue Fichtenlatten C16, vergraut", 0.9, 0.65, 450, 0.13, 1600, "en-338", 8e9, 16e6),
    material("wood-wool", "Wood wool, loose", "Holzwolle, lose", 0.9, 0.6, 60, 0.05, 1700, "en-iso-10456"),
    material("valve-bronze", "Gunmetal CC491K with a brown oxide film, hemp remnants on the threads", "Rotguss CC491K mit braunem Oxidfilm, Hanfreste an den Gewinden", 0.6, 0.6, 8700, 60, 380, "en-1982", 100e9, 90e6),
    material("grey-cast-iron", "Grey cast iron EN-GJL-250 with chalked blue enamel, rust at the sealing faces", "Grauguss EN-GJL-250 mit gekreidetem blauem Lack, Rost an den Dichtflächen", 0.9, 0.8, 7200, 50, 460, "en-1561", 110e9, 250e6),
    material("plated-steel", "Zinc-plated steel of yoke posts, stems and levers, dull", "Verzinkter Stahl der Jochsäulen, Spindeln und Hebel, matt", 0.28, 0.65, 7850, 50, 450, "ashrae-2021", 210e9, 235e6),
    material("actuator-abs", "ABS actuator housing, light grey, yellowed", "ABS-Antriebsgehäuse, hellgrau, vergilbt", 0.92, 0.5, 1050, 0.2, 1400, "ashrae-2021"),
    material("pvc-cable", "PVC-sheathed signal cable, cut", "PVC-Mantelleitung, gekappt", 0.93, 0.85, 1400, 0.19, 1000, "ashrae-2021"),
    material("pipe-steel", "Black steel tube, medium series, rust film on the bare ends", "Schwarzes Stahlrohr, mittlere Reihe, Flugrost an den blanken Enden", 0.8, 0.8, 7850, 50, 450, "en-10255", 210e9, 195e6),
    material("mineral-wool-shell", "Mineral-wool pipe shell with dented aluminium-foil face", "Mineralwoll-Rohrschale mit verbeulter Alukaschierung", 0.2, 0.25, 90, 0.04, 840, "en-iso-12241"),
]

REFERENCES = [
    {"id": "valve-data", "citation": "Product pages and data sheets of threaded and flanged PN 16 seat valves with electromotoric linear actuators (two- and three-port, DN 15 to DN 50). One product page of a three-way seat valve PN 16 with external thread, DN 32, was opened on 2026-12-24: stroke 15 mm, gross weight 2.14 kg. Lengths, heights, housing sizes, actuator weights, running time and power are typical of the class, not of one product (authored-estimate)."},
    {"id": "iso-228-1", "citation": "ISO 228-1:2000 Pipe threads where pressure-tight joints are not made on the threads, part 1: dimensions, tolerances and designation (major diameters G 1 1/2 47.80 mm, G 2 59.61 mm, G 2 1/4 65.71 mm, G 2 3/4 81.53 mm)."},
    {"id": "en-1092-2", "citation": "EN 1092-2:1997 Flanges and their joints, circular flanges for pipes, PN designated, cast iron flanges (DN 50 PN 16: outside diameter 165 mm, bolt circle 125 mm, four holes of 19 mm, thickness 20 mm)."},
    {"id": "en-558", "citation": "EN 558:2017 Industrial valves, face-to-face and centre-to-face dimensions of metal valves for use in flanged pipe systems (basic series 1, DN 50: 230 mm)."},
    {"id": "en-60534-1", "citation": "EN 60534-1:2005 Industrial-process control valves, part 1: control valve terminology and general considerations (ports, stroke, characteristic)."},
    {"id": "en-1982", "citation": "EN 1982:2017 Copper and copper alloys, ingots and castings (CC491K, CuSn5Zn5Pb5-C: density 8.7 kg/dm3, 0.2 % proof strength 90 MPa)."},
    {"id": "en-1561", "citation": "EN 1561:2011 Founding, grey cast irons (EN-GJL-250: tensile strength 250 MPa, density 7.2 kg/dm3)."},
    {"id": "en-10255", "citation": "EN 10255:2004+A1:2007 Non-alloy steel tubes suitable for welding and threading (DN 32 medium series: 42.4 x 3.25 mm, 3.14 kg/m)."},
    {"id": "en-iso-12241", "citation": "EN ISO 12241:2008 Thermal insulation for building equipment and industrial installations, calculation rules (pipe shells; mineral wool 0.04 W/mK at 50 degC)."},
    {"id": "en-13698-1", "citation": "EN 13698-1:2003 Pallet production specification, part 1: construction specification for 800 mm x 1200 mm flat wooden pallets (boards 22 mm, blocks 78 mm, 144 mm high, about 25 kg)."},
    {"id": "en-338", "citation": "EN 338:2016 Structural timber, strength classes (C16: bending strength 16 MPa, mean modulus 8 GPa, mean density 370 kg/m3; 450 kg/m3 taken for air-dry sawn slats)."},
    {"id": "en-iso-10456", "citation": "EN ISO 10456:2007 Building materials and products, hygrothermal properties, tabulated design values (softwood 0.13 W/mK, 1600 J/kgK; loose wood fibre 0.05 W/mK)."},
    {"id": "ashrae-2021", "citation": "ASHRAE Handbook Fundamentals (2021), chapter 4, emissivities and solar absorptances: plastics and paints 0.9, oxidised zinc coating about 0.28, oxidised bronze about 0.6, aluminium foil 0.05 bright and about 0.2 when dull and dented."},
    {"id": "din-1356-1", "citation": "DIN 1356-1:1995 Building drawings, types, contents and basic principles of presentation (scales, line groups)."},
]

DECISIONS = {
    50: {
        "silhouette": t("Side elevation from the right, 24 x 12 mm on paper: the pallet with its three blocks, the crate wall of three slats with 45 mm gaps, and above the rim the row of actuator housings with their levers, the two large ones of the flanged valves highest. Front view: the end wall with three housings behind it. Plan: the open crate with ten valves in three rows on the wood wool and the three pipe offcuts.", "Seitenansicht von rechts, 24 x 12 mm auf Papier: die Palette mit ihren drei Klötzen, die Kistenwand aus drei Latten mit 45 mm Fugen und über dem Rand die Reihe der Antriebsgehäuse mit ihren Hebeln, die zwei großen der Flanschventile am höchsten. Vorderansicht: die Stirnwand mit drei Gehäusen dahinter. Draufsicht: die offene Kiste mit zehn Ventilen in drei Reihen auf der Holzwolle und den drei Rohrstücken."),
        "retained": t("Thread ends and open bores of every run, the hemp wisps on the threads (plan), yoke posts, stem and coupling, the hand lever on every housing, the cut cable of every actuator, cover seams, indicator windows, type plates and cover screws, rust on the flange faces, nail heads and grain of the slats, a split slat end, the chalk lot number, the foil seams of the pipe shells and their bare pipe ends.", "Gewindeenden und offene Bohrungen jedes Durchgangs, die Hanffasern an den Gewinden (Draufsicht), Jochsäulen, Spindel und Kupplung, der Handhebel auf jedem Gehäuse, das gekappte Kabel jedes Antriebs, Deckelfugen, Anzeigefenster, Typenschilder und Deckelschrauben, Rost an den Flanschflächen, Nagelköpfe und Maserung der Latten, ein gespaltenes Lattenende, die Kreide-Losnummer, die Foliennähte der Rohrschalen und ihre blanken Rohrenden."),
        "merged": t("The crate floor is one board plane; the wood wool is one bed with a flat top; bonnet and port B of a valve are one turned body.", "Der Kistenboden ist eine Brettfläche; die Holzwolle ist ein Bett mit ebener Oberfläche; Oberteil und Tor B eines Ventils sind ein Drehkörper."),
        "omitted": t("Thread turns, the bolt holes of the flanges, gland nuts, the plug inside the body, nails of the pallet.", "Gewindegänge, die Schraubenlöcher der Flansche, Stopfbuchsmuttern, der Kegel im Gehäuse, Nägel der Palette."),
        "thinElements": t("None below the 7.5 mm feature: cables 8 mm, stems 10 mm, yoke posts and levers 12 mm, slats 20 mm.", "Keine unter der kleinsten Einzelheit von 7,5 mm: Kabel 8 mm, Spindeln 10 mm, Jochsäulen und Hebel 12 mm, Latten 20 mm."),
        "hatching": t("Views, no section: stipple on the wood wool and a 45 degree line hatch on the mineral-wool shells in the plan; tone separates grey timber, brown bronze, dark cast iron, light housings and black levers.", "Ansichten, kein Schnitt: Punktraster auf der Holzwolle und 45-Grad-Linienschraffur auf den Mineralwollschalen in der Draufsicht; der Ton trennt graues Holz, braunen Rotguss, dunklen Grauguss, helle Gehäuse und schwarze Hebel."),
        "styles": t("Outline 0.35 mm, seams, windows, type plates and bores 0.18 mm, grain, nails, hemp, rust and chalk 0.1 mm.", "Kontur 0,35 mm, Fugen, Fenster, Typenschilder und Bohrungen 0,18 mm, Maserung, Nägel, Hanf, Rost und Kreide 0,1 mm."),
        "overlays": t("Pallet, crate and bed are cells of their regions; bodies and actuators of the nine stored valves are two regions, body and actuator of the tenth valve two more, each pipe offcut its own.", "Palette, Kiste und Bett sind Zellen ihrer Regionen; Gehäuse und Antriebe der neun gelagerten Ventile sind zwei Regionen, Gehäuse und Antrieb des zehnten Ventils zwei weitere, jedes Rohrstück eine eigene."),
    },
    100: {
        "silhouette": t("The same crate at 12 x 6 mm: pallet with blocks under one deck slab, two slats per side, the housings above the rim.", "Dieselbe Kiste mit 12 x 6 mm: Palette mit Klötzen unter einer Deckplatte, zwei Latten je Seite, die Gehäuse über dem Rand."),
        "retained": t("The open bore of every run, the levers, the housing seam, type plates, the chalk number, the bare ends of the pipe offcuts.", "Die offene Bohrung jedes Durchgangs, die Hebel, die Gehäusefuge, Typenschilder, die Kreidenummer, die blanken Enden der Rohrstücke."),
        "merged": t("Typified: three slats of 70 mm with 45 mm gaps are two slats of 110 mm with an 80 mm gap, so that the gap prints up to 1:150. Cross boards and deck boards are one slab of 44 mm; the two yoke posts with the stem are one plate of 20 mm.", "Typisiert: drei Latten von 70 mm mit 45 mm Fugen sind zwei Latten von 110 mm mit 80 mm Fuge, damit die Fuge bis 1:150 druckbar bleibt. Querbretter und Deckbretter sind eine Platte von 44 mm; die zwei Jochsäulen mit der Spindel sind eine Platte von 20 mm."),
        "omitted": t("Thread steps, cut cables (8 mm), hemp, rust, nails and grain.", "Gewindeabsätze, gekappte Kabel (8 mm), Hanf, Rost, Nägel und Maserung."),
        "thinElements": t("None below 15 mm: levers drawn 15 mm high instead of 12 mm, slats and floor 20 mm.", "Keine unter 15 mm: Hebel mit 15 statt 12 mm Höhe gezeichnet, Latten und Boden 20 mm."),
        "hatching": t("Stipple on the wood wool and line hatch on the pipe shells in the plan.", "Punktraster auf der Holzwolle und Linienschraffur auf den Rohrschalen in der Draufsicht."),
        "styles": t("Outline 0.25 mm, seams and type plates 0.13 mm, chalk 0.1 mm.", "Kontur 0,25 mm, Fugen und Typenschilder 0,13 mm, Kreide 0,1 mm."),
        "overlays": t("As at 1:50.", "Wie 1:50."),
    },
    200: {
        "silhouette": t("6 x 3 mm: nine pallet blocks under the deck, the crate wall closed with one stroke for the slat joint, every valve as run, column and housing.", "6 x 3 mm: neun Palettenklötze unter dem Deck, die Kistenwand geschlossen mit einem Strich für die Lattenfuge, jedes Ventil als Durchgang, Säule und Gehäuse."),
        "retained": t("The ten housings above the rim and the two flange pairs, which tell the valves apart.", "Die zehn Gehäuse über dem Rand und die zwei Flanschpaare, die die Ventile unterscheiden."),
        "merged": t("The slatted wall is a closed frame 30 mm thick instead of 20 mm; floor and wood wool are one bed; bottom boards are part of the blocks; body, bonnet and yoke of a valve are one column of 60 mm (90 mm on the flanged valves); the flanges are 30 mm thick; each pipe offcut is one cylinder of 102 mm without its bare ends.", "Die Lattenwand ist ein geschlossener Rahmen von 30 statt 20 mm; Boden und Holzwolle sind ein Bett; die Bodenbretter gehören zu den Klötzen; Gehäuse, Oberteil und Joch eines Ventils sind eine Säule von 60 mm (90 mm bei den Flanschventilen); die Flansche sind 30 mm dick; jedes Rohrstück ist ein Zylinder von 102 mm ohne blanke Enden."),
        "omitted": t("Slat gaps, corner posts, levers, cables, bores and every trace of use.", "Lattenfugen, Eckpfosten, Hebel, Kabel, Bohrungen und alle Gebrauchsspuren."),
        "thinElements": t("None below 30 mm: wall 30 mm, deck 44 mm, columns 60 mm.", "Keine unter 30 mm: Wand 30 mm, Deck 44 mm, Säulen 60 mm."),
        "hatching": t("No hatch.", "Keine Schraffur."),
        "styles": t("Outline 0.18 mm, slat joint 0.1 mm.", "Kontur 0,18 mm, Lattenfuge 0,1 mm."),
        "overlays": t("As at 1:50.", "Wie 1:50."),
    },
    500: {
        "silhouette": t("2.4 x 1.2 mm: the pallet as one block, the crate as a frame, and above its rim the actuators of each row as one low bar.", "2,4 x 1,2 mm: die Palette als ein Block, die Kiste als Rahmen und über ihrem Rand die Antriebe jeder Reihe als ein niedriger Balken."),
        "retained": t("The open crate with three rows inside and the taller middle row of the flanged valves.", "Die offene Kiste mit drei Reihen darin und der höheren mittleren Reihe der Flanschventile."),
        "merged": t("The valves of a row are one mass of bodies and one mass of actuators; the tenth valve keeps its own two masses beside its row; the pallet openings are closed.", "Die Ventile einer Reihe sind eine Masse aus Gehäusen und eine Masse aus Antrieben; das zehnte Ventil behält seine zwei eigenen Massen neben seiner Reihe; die Palettenöffnungen sind geschlossen."),
        "omitted": t("Single valves, yokes, levers, cables, slats and every trace of use.", "Einzelne Ventile, Joche, Hebel, Kabel, Latten und alle Gebrauchsspuren."),
        "thinElements": t("Widened to the 75 mm feature: crate walls from 20 to 75 mm (inwards), the bed from 70 to 75 mm, the row of DN 25 and DN 32 bodies from 54 to 66 mm to 75 mm; the pipe offcuts keep their true 102 mm.", "Auf die kleinste Einzelheit von 75 mm verbreitert: Kistenwände von 20 auf 75 mm (nach innen), das Bett von 70 auf 75 mm, die Reihe der Gehäuse DN 25 und DN 32 von 54 bis 66 mm auf 75 mm; die Rohrstücke behalten ihre wahren 102 mm."),
        "hatching": t("No hatch.", "Keine Schraffur."),
        "styles": t("Outline 0.13 mm.", "Kontur 0,13 mm."),
        "overlays": t("As at 1:50; each mass is the cell of its region.", "Wie 1:50; jede Masse ist die Zelle ihrer Region."),
    },
}

VOLUME_DECISIONS = {
    50: [
        t("Body: EUR pallet of twenty boards and blocks; crate of a 20 mm floor, four posts 45 x 45 mm and twelve slats 70 x 20 mm, with a wood-wool bed of 50 mm; every threaded valve is a hollow run with 18 mm thread ends, a turned chest with the blind port B, bonnet and yoke flange, two yoke posts of 12 mm, a stem of 10 mm with its coupling, a rounded housing (100 x 95 x 80 or 124 x 120 x 100 mm), a lever 70 x 12 x 16 mm and a cable stub of 8 mm cut 95 mm from the gland; the flanged valves have flanges 165 x 20 mm and a globe chest; each pipe offcut is a tube 42.4 x 3.25 x 300 mm in a hollow shell of 102 x 240 mm.", "Körper: Europalette aus zwanzig Brettern und Klötzen; Kiste aus 20 mm Boden, vier Pfosten 45 x 45 mm und zwölf Latten 70 x 20 mm mit einem Holzwollbett von 50 mm; jedes Gewindeventil ist ein hohler Durchgang mit 18 mm Gewindeenden, ein gedrehtes Gehäuse mit dem blinden Tor B, Oberteil und Jochflansch, zwei Jochsäulen von 12 mm, eine Spindel von 10 mm mit Kupplung, ein gerundetes Gehäuse (100 x 95 x 80 oder 124 x 120 x 100 mm), ein Hebel 70 x 12 x 16 mm und ein Kabelstummel von 8 mm, 95 mm hinter der Verschraubung gekappt; die Flanschventile haben Flansche 165 x 20 mm und ein Kugelgehäuse; jedes Rohrstück ist ein Rohr 42,4 x 3,25 x 300 mm in einer hohlen Schale von 102 x 240 mm."),
        t("Thermal: every body solid is the solid of its region; tube and shell of an offcut are the two layers of its region.", "Thermisch: jeder Körper ist der Körper seiner Region; Rohr und Schale eines Rohrstücks sind die zwei Schichten seiner Region."),
        t("Structure: boards, floor, posts, slats, bed, runs, chests and tubes are members of their bones; blocks, yoke posts and housings are joints; stems, levers, cables and the wool shells carry nothing.", "Tragwerk: Bretter, Boden, Pfosten, Latten, Bett, Durchgänge, Gehäuse und Rohre sind Stäbe ihrer Knochen; Klötze, Jochsäulen und Antriebsgehäuse sind Knoten; Spindeln, Hebel, Kabel und die Wollschalen tragen nichts."),
    ],
    100: [
        t("Body: its own list for the 15 mm feature: deck and cross boards as one slab of 44 mm, two typified slats 110 x 20 mm per side, each valve as a plain hollow run, a chest without thread steps, one yoke plate 76 x 50 x 20 mm, a square housing and a lever 15 mm high; no cables.", "Körper: eigene Liste für die kleinste Einzelheit von 15 mm: Deck- und Querbretter als eine Platte von 44 mm, zwei typisierte Latten 110 x 20 mm je Seite, jedes Ventil als glatter hohler Durchgang, ein Gehäuse ohne Gewindeabsätze, eine Jochplatte 76 x 50 x 20 mm, ein kantiges Antriebsgehäuse und ein Hebel von 15 mm Höhe; keine Kabel."),
        t("Thermal: as 1:50 with the merged parts.", "Thermisch: wie 1:50 mit den zusammengefassten Teilen."),
        t("Structure: as 1:50; the yoke plate is the joint between body and housing.", "Tragwerk: wie 1:50; die Jochplatte ist der Knoten zwischen Gehäuse und Antrieb."),
    ],
    200: [
        t("Body: its own list for the 30 mm feature: nine blocks 100 mm high under a deck of 44 mm, the crate walls as one hollow frame 30 mm thick and 300 mm high, floor and wool as one bed of 70 mm, each valve as a solid run, a column of 60 mm (90 mm) from the lower end to the housing and the housing, each offcut as one cylinder 102 x 300 mm.", "Körper: eigene Liste für die kleinste Einzelheit von 30 mm: neun Klötze von 100 mm Höhe unter einem Deck von 44 mm, die Kistenwände als ein hohler Rahmen von 30 mm Dicke und 300 mm Höhe, Boden und Wolle als ein Bett von 70 mm, jedes Ventil als voller Durchgang, eine Säule von 60 mm (90 mm) vom unteren Ende bis zum Antrieb und das Antriebsgehäuse, jedes Rohrstück als ein Zylinder 102 x 300 mm."),
        t("Thermal: the layers of the pipe offcuts are merged into one solid per region.", "Thermisch: die Schichten der Rohrstücke sind zu einem Körper je Region zusammengefasst."),
        t("Structure: frame, bed, runs and columns are members, blocks and housings joints.", "Tragwerk: Rahmen, Bett, Durchgänge und Säulen sind Stäbe, Klötze und Antriebsgehäuse Knoten."),
    ],
    500: [
        t("Body: its own list for the 75 mm feature: the pallet as one block 1200 x 800 x 144 mm, the crate as a hollow frame with walls of 75 mm, the bed of 75 mm inside it, one mass of bodies and one of actuators for each of the three rows, two masses for the tenth valve and three cylinders of 102 mm for the pipe offcuts; overall size unchanged but for the 12 mm levers.", "Körper: eigene Liste für die kleinste Einzelheit von 75 mm: die Palette als ein Block 1200 x 800 x 144 mm, die Kiste als hohler Rahmen mit Wänden von 75 mm, darin das Bett von 75 mm, je eine Masse aus Gehäusen und eine aus Antrieben für jede der drei Reihen, zwei Massen für das zehnte Ventil und drei Zylinder von 102 mm für die Rohrstücke; Gesamtgröße bis auf die 12 mm der Hebel unverändert."),
        t("Thermal: every mass is the solid of its region.", "Thermisch: jede Masse ist der Körper ihrer Region."),
        t("Structure: pallet block, frame, bed and the body masses are members, the actuator masses joints.", "Tragwerk: Palettenblock, Rahmen, Bett und die Gehäusemassen sind Stäbe, die Antriebsmassen Knoten."),
    ],
}
