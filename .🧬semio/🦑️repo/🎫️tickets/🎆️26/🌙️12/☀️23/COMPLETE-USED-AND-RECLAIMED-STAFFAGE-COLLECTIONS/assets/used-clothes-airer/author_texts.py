"""📝 The bilingual texts of the staffage asset `used-clothes-airer`: summary, provenance, names of bones, anchors, poses and clips, assumptions and the design decisions of every scale.

@see ./author-used-clothes-airer.py — the authoritative script that states the numbers and writes the document
"""


def T(en, de):
    """🗣️ A bilingual text, English first."""
    return {"en": en, "de": de}


def tag(id, en, de):
    """🏷️ A tag with its handwritten title."""
    return {"id": id, "title": T(en, de)}


SUMMARY = T(
    "A used folding wing clothes airer from a flat clearance with the laundry basket of household linen it came with: a centre rack of white coated steel tube Ø20 mm, 1.04 x 0.55 m, with eleven plastic-coated rails, two ratchet wings 0.37 m long with ten rails each and two U-shaped leg frames that cross as a scissor; opened it is 1.82 m long and 0.90 m high and offers 18 m of line. Use left its marks: the outer centre rail sags 14 mm, one rail of a wing is missing, rust blooms at four rail ends, one leg is wound with cloth tape where its foot sleeve was lost, the plastic fittings have yellowed, three wooden pegs still sit on the rails and the rim of the basket is chipped. Stored it stands folded on its long edge against the basket; in use six pieces of linen hang wet over the rails and dry by evaporation.",
    "Ein gebrauchter klappbarer Flügelwäscheständer aus einer Haushaltsauflösung mit dem Wäschekorb voll Haushaltswäsche, der dazugehört: ein Mittelgestell aus weiß beschichtetem Stahlrohr Ø20 mm, 1,04 x 0,55 m, mit elf kunststoffummantelten Stäben, zwei Rastflügel von 0,37 m Länge mit je zehn Stäben und zwei U-förmige Beinrahmen, die sich als Schere kreuzen; aufgeklappt ist er 1,82 m lang und 0,90 m hoch und bietet 18 m Leine. Der Gebrauch hat Spuren hinterlassen: der äußere Mittelstab hängt 14 mm durch, an einem Flügel fehlt ein Stab, an vier Stabenden blüht Rost, ein Bein ist mit Gewebeband umwickelt, wo seine Fußhülse verloren ging, die Kunststoffteile sind vergilbt, drei Holzklammern sitzen noch auf den Stäben und der Rand des Korbs ist ausgebrochen. Gelagert steht er zusammengeklappt auf seiner Längskante am Korb; in Gebrauch hängen sechs Wäschestücke nass über den Stäben und trocknen durch Verdunstung.")

TAGS = [
    tag("used", "used", "gebraucht"), tag("household", "household", "Haushalt"), tag("second-hand", "second-hand", "Second-Hand"), tag("utility", "utility", "Hauswirtschaft"), tag("balcony", "balcony", "Balkon"),
    tag("laundry", "laundry", "Wäsche"), tag("clothes-airer", "clothes airer", "Wäscheständer"), tag("wings", "wings", "Flügel"), tag("folding", "folding", "klappbar"), tag("steel-tube", "steel tube", "Stahlrohr"),
    tag("powder-coated-steel", "powder coated steel", "pulverbeschichteter Stahl"), tag("polypropylene", "polypropylene", "Polypropylen"), tag("laundry-basket", "laundry basket", "Wäschekorb"), tag("towel", "towel", "Handtuch"),
    tag("cotton", "cotton", "Baumwolle"), tag("evaporation", "evaporation", "Verdunstung"), tag("moisture", "moisture", "Feuchte"), tag("vapour", "vapour", "Dampf"), tag("rust", "rust", "Rost"), tag("taped-repair", "taped repair", "mit Klebeband repariert"),
]

REFERENCES = [
    {"id": "iso-10456-2007", "citation": "ISO 10456:2007 Building materials and products - Hygrothermal properties - Tabulated design values and procedures for determining declared and design thermal values (steel 7800 kg/m3, 50 W/(m K), 450 J/(kg K); polypropylene 910 kg/m3, 0.22 W/(m K), 1800 J/(kg K); PVC 1390 kg/m3, 0.17 W/(m K), 900 J/(kg K); beech 0.18 W/(m K), 1600 J/(kg K))."},
    {"id": "en-10305-3", "citation": "EN 10305-3:2016 Steel tubes for precision applications - Technical delivery conditions - Part 3: Welded cold sized tubes (steel grade E235: minimum yield strength 235 MPa; outside diameters 20 and 16 mm, wall 0.7 mm authored)."},
    {"id": "incropera-2018", "citation": "Bergman, T. L., Lavine, A. S., Incropera, F. P., DeWitt, D. P. (2018). Fundamentals of Heat and Mass Transfer, 8th ed., Wiley (Table A.11 total emissivities: white paints 0.90-0.93, cloth 0.75-0.90, galvanised sheet metal 0.13-0.28, rusted steel about 0.75; Table A.3 cotton 80 kg/m3, 0.06 W/(m K), 1300 J/(kg K))."},
    {"id": "eu-2019-2014", "citation": "Commission Delegated Regulation (EU) 2019/2014 of 11 March 2019 with regard to energy labelling of household washing machines and household washer-dryers (spin-drying efficiency class B: remaining moisture content from 45 % to below 54 % of the dry mass; the hung linen carries 50 %)."},
    {"id": "din-fachbericht-4108-8", "citation": "DIN-Fachbericht 4108-8:2010-09 Wärmeschutz und Energie-Einsparung in Gebäuden - Teil 8: Vermeidung von Schimmelwachstum in Wohngebäuden (moisture release of laundry drying indoors, spun 4.5 kg load about 50 to 200 g/h; the six pieces here release about 26 g/h, authored estimate)."},
    {"id": "semio-used-household", "citation": "Semio staffage content, used and reclaimed completion 2026-12-24: dimensions, masses and loads authored from catalogue-typical steel wing clothes airers with 18 m of line (a web search summary of retailer listings on 2026-12-24 named about 1.81 x 0.55 x 0.89 m opened and 2.5 kg and more; the listings themselves were not opened), a polypropylene laundry basket of 62 x 42 x 27 cm and household linen; tagged authored-estimate, nothing is measured."},
]


def notes(d):
    """🗒️ The provenance notes with the measured envelope of the stored model and the statement on the cited documents."""
    w, h, t, m = d["widthM"], d["heightM"], d["depthM"], d["massKg"]
    de = lambda v, n: f"{v:.{n}f}".replace(".", ",")
    return T(
        f"Modelled to a second-hand steel wing clothes airer of the common 18 m size: centre rack 1.04 x 0.55 m of tube Ø20 x 0.7 mm with eleven rails Ø4.5 mm at 44 mm, two wings 0.37 m long of tube Ø16 x 0.7 mm with ten rails each, opened 1.82 m long, 0.57 m wide over the hinge knuckles and 0.90 m high, 18.0 m of line (17.7 m with the missing rail); leg frames 1.13 and 1.07 m long, riveted 0.56 m from the pivot, standing 0.87 m apart. Stored with basket and linen the group measures {w:.2f} x {t:.2f} x {h:.2f} m and weighs {m:.2f} kg (airer 5.13 kg, basket 1.10 kg, linen 0.41 kg). Masses from section x density: tube Ø20 0.333 kg/m, tube Ø16 0.264 kg/m, coated rail 0.067 kg/m. The airer is a heavy make of its type (authored estimate); nothing is measured. Standards and literature are cited from general knowledge; the documents were not opened for this model.",
        f"Nach einem gebrauchten Flügelwäscheständer aus Stahl der gängigen 18-m-Größe modelliert: Mittelgestell 1,04 x 0,55 m aus Rohr Ø20 x 0,7 mm mit elf Stäben Ø4,5 mm im Abstand von 44 mm, zwei Flügel von 0,37 m Länge aus Rohr Ø16 x 0,7 mm mit je zehn Stäben, aufgeklappt 1,82 m lang, 0,57 m breit über die Gelenkknäufe und 0,90 m hoch, 18,0 m Leine (17,7 m mit dem fehlenden Stab); Beinrahmen 1,13 und 1,07 m lang, 0,56 m vom Lager vernietet, Standweite 0,87 m. Gelagert mit Korb und Wäsche misst die Gruppe {de(w, 2)} x {de(t, 2)} x {de(h, 2)} m und wiegt {de(m, 2)} kg (Ständer 5,13 kg, Korb 1,10 kg, Wäsche 0,41 kg). Massen aus Querschnitt mal Dichte: Rohr Ø20 0,333 kg/m, Rohr Ø16 0,264 kg/m, ummantelter Stab 0,067 kg/m. Der Ständer ist eine schwere Ausführung seines Typs (Schätzwert); nichts ist gemessen. Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet.")


BONE = {
    "ground": T("Floor of the depot or the room", "Boden des Lagers oder des Zimmers"),
    "basket": T("Laundry basket (stays on the floor when the airer is carried)", "Wäschekorb (bleibt am Boden, wenn der Ständer getragen wird)"),
    "lift": T("Lift of the airer: up from the floor and away from the basket", "Hub des Ständers: vom Boden hoch und vom Korb weg"),
    "airer": T("Centre rack with its eleven rails (turns from standing on its long edge to level)", "Mittelgestell mit seinen elf Stäben (dreht vom Stand auf der Längskante in die Waagerechte)"),
    "wing-a": T("Rear wing on its ratchet hinges (the one with the missing rail)", "Hinterer Flügel an seinen Rastgelenken (der mit dem fehlenden Stab)"),
    "wing-b": T("Front wing on its ratchet hinges", "Vorderer Flügel an seinen Rastgelenken"),
    "leg-a": T("Outer leg frame, hinged in the two pivot saddles of the rack (taped leg)", "Äußerer Beinrahmen, in den beiden Lagersätteln des Gestells gelagert (umwickeltes Bein)"),
    "leg-b": T("Inner leg frame, riveted to the outer one, with the catches that hold the rack", "Innerer Beinrahmen, mit dem äußeren vernietet, mit den Rasten, die das Gestell halten"),
}

LAUNDRY = {
    "tea-towel-1": ("First tea towel", "Erstes Geschirrtuch"),
    "tea-towel-2": ("Second tea towel", "Zweites Geschirrtuch"),
    "tea-towel-3": ("Third tea towel", "Drittes Geschirrtuch"),
    "guest-towel-1": ("First terry guest towel", "Erstes Frottee-Gästehandtuch"),
    "guest-towel-2": ("Second terry guest towel", "Zweites Frottee-Gästehandtuch"),
    "pillowcase": ("Pillowcase", "Kopfkissenbezug"),
}

ANCHOR = {
    "edge-a": T("Hinge knuckle of the rear wing standing on the floor", "Gelenkknauf des hinteren Flügels, der auf dem Boden steht"),
    "edge-b": T("Hinge knuckle of the front wing standing on the floor", "Gelenkknauf des vorderen Flügels, der auf dem Boden steht"),
    "basket-fl": T("Basket floor, front left", "Korbboden vorn links"),
    "basket-fr": T("Basket floor, front right", "Korbboden vorn rechts"),
    "basket-rl": T("Basket floor, rear left", "Korbboden hinten links"),
    "basket-rr": T("Basket floor, rear right", "Korbboden hinten rechts"),
    "foot-a-l": T("Left foot sleeve of the outer leg frame", "Linke Fußhülse des äußeren Beinrahmens"),
    "foot-a-r": T("Right foot of the outer leg frame, wound with cloth tape", "Rechter Fuß des äußeren Beinrahmens, mit Gewebeband umwickelt"),
    "foot-b-l": T("Left foot sleeve of the inner leg frame", "Linke Fußhülse des inneren Beinrahmens"),
    "foot-b-r": T("Right foot sleeve of the inner leg frame", "Rechte Fußhülse des inneren Beinrahmens"),
    "grip-front": T("Leading hand on the upper side tube", "Vordere Hand am oberen Längsrohr"),
    "grip-rear": T("Trailing hand on the upper side tube", "Hintere Hand am oberen Längsrohr"),
    "hang-centre": T("Centre of the laundry hung on the centre rack", "Schwerpunkt der Wäsche auf dem Mittelgestell"),
    "hang-wing-a": T("Centre of the laundry hung on the rear wing", "Schwerpunkt der Wäsche auf dem hinteren Flügel"),
    "hang-wing-b": T("Centre of the laundry hung on the front wing", "Schwerpunkt der Wäsche auf dem vorderen Flügel"),
    "vapour-tea-towels": T("Vapour rising from the tea towels", "Aufsteigender Dampf der Geschirrtücher"),
    "vapour-terry-towels": T("Vapour rising from the terry towels", "Aufsteigender Dampf der Frotteetücher"),
    "vapour-pillowcase": T("Vapour rising from the pillowcase", "Aufsteigender Dampf des Kopfkissenbezugs"),
}

LOAD = {
    "water-centre": T("Water in the four pieces on the centre rack (136 g)", "Wasser in den vier Stücken auf dem Mittelgestell (136 g)"),
    "water-wing-a": T("Water in the guest towel on the rear wing (34 g)", "Wasser im Gästehandtuch auf dem hinteren Flügel (34 g)"),
    "water-wing-b": T("Water in the guest towel on the front wing (34 g)", "Wasser im Gästehandtuch auf dem vorderen Flügel (34 g)"),
    "wash-centre": T("Rest of a full wet wash on the centre rack (9 kg)", "Rest einer vollen nassen Wäsche auf dem Mittelgestell (9 kg)"),
    "wash-wing-a": T("Rest of a full wet wash on the rear wing (3 kg)", "Rest einer vollen nassen Wäsche auf dem hinteren Flügel (3 kg)"),
    "wash-wing-b": T("Rest of a full wet wash on the front wing (3 kg)", "Rest einer vollen nassen Wäsche auf dem vorderen Flügel (3 kg)"),
}

POSE = {
    "stored": (T("Stored", "Gelagert"), T("Folded flat, the airer stands on the two hinge knuckles of its long edge and leans 15 degrees against the laundry basket, in which the six pieces of linen lie in a stack.", "Flach zusammengeklappt steht der Ständer auf den beiden Gelenkknäufen seiner Längskante und lehnt 15 Grad am Wäschekorb, in dem die sechs Wäschestücke gestapelt liegen.")),
    "carried": (T("Carried", "Getragen"), T("One person carries the folded airer upright by its upper side tube with both hands, 0.24 m clear of the floor; basket and linen stay behind on the floor.", "Eine Person trägt den zusammengeklappten Ständer aufrecht mit beiden Händen am oberen Längsrohr, 0,24 m über dem Boden; Korb und Wäsche bleiben am Boden zurück.")),
    "set-up": (T("Set up", "Aufgestellt"), T("The leg frames are spread and caught under the rack, which is level 0.89 m above the floor; both wings rest in their ratchets raised 30 degrees, the linen still lies in the basket beside it.", "Die Beinrahmen sind gespreizt und unter dem Gestell eingerastet, das waagerecht 0,89 m über dem Boden liegt; beide Flügel ruhen 30 Grad angehoben in ihren Rasten, die Wäsche liegt noch im Korb daneben.")),
    "in-use": (T("In use", "In Gebrauch"), T("Wings level, the six pieces of linen hang freshly spun over their rails with 204 g of water in them and dry by evaporation; the basket stands empty beside the airer.", "Flügel waagerecht, die sechs Wäschestücke hängen frisch geschleudert mit 204 g Wasser über ihren Stäben und trocknen durch Verdunstung; der Korb steht leer neben dem Ständer.")),
    "full-load": (T("Fully loaded", "Voll behängt"), T("As in use, with the rest of a full wet wash of 15 kg as loads on the centre rack and both wings: the load case of the leg frames.", "Wie in Gebrauch, mit dem Rest einer vollen nassen Wäsche von 15 kg als Lasten auf Mittelgestell und beiden Flügeln: der Lastfall der Beinrahmen.")),
    "lifting-key": (T("Lifting off", "Abheben"), T("The hands have taken the upper tube and lift the airer off the floor and away from the basket.", "Die Hände haben das obere Rohr gefasst und heben den Ständer vom Boden und vom Korb weg.")),
    "level-key": (T("Turning level", "In die Waagerechte"), T("The folded airer is turned halfway from standing on its edge to level, held clear of the basket.", "Der zusammengeklappte Ständer ist halb von der Kante in die Waagerechte gedreht, frei vom Korb gehalten.")),
    "unfolding-key": (T("Legs unfolding", "Beine klappen aus"), T("The rack is level in the hands, the leg frames have dropped half open.", "Das Gestell liegt waagerecht in den Händen, die Beinrahmen sind halb aufgefallen.")),
    "legs-open-key": (T("Legs caught", "Beine eingerastet"), T("The leg frames are fully spread, the catches sit under the side tubes and the four feet stand; the wings still lie folded on the rack.", "Die Beinrahmen sind ganz gespreizt, die Rasten sitzen unter den Längsrohren und die vier Füße stehen; die Flügel liegen noch eingeklappt auf dem Gestell.")),
}

CLIP = {
    "carry": (T("Carry away", "Wegtragen"), T("Both hands take the upper side tube, the airer lifts off the floor and the basket and is held upright to be carried.", "Beide Hände fassen das obere Längsrohr, der Ständer hebt vom Boden und vom Korb ab und wird aufrecht zum Tragen gehalten.")),
    "set-up": (T("Set up", "Aufstellen"), T("The folded airer is lifted from the basket, turned level, its leg frames drop open and catch, it is set on its four feet and the wings are raised into their ratchets.", "Der zusammengeklappte Ständer wird vom Korb gehoben, in die Waagerechte gedreht, seine Beinrahmen fallen auf und rasten ein, er wird auf seine vier Füße gestellt und die Flügel werden in ihre Rasten gehoben.")),
    "drying": (T("Drying", "Trocknen"), T("Time-lapse of about eight hours in thirty seconds: the hung linen dries at a constant rate while its surface is wet, then ever slower; vapour, wetness and the weight of the water fall together.", "Zeitraffer von etwa acht Stunden in dreißig Sekunden: die aufgehängte Wäsche trocknet mit gleichbleibender Rate, solange ihre Oberfläche nass ist, dann immer langsamer; Dampf, Benetzung und das Gewicht des Wassers fallen gemeinsam.")),
}

PHASE = {
    "grip": T("Taking hold", "Zugreifen"),
    "lift": T("Lifting", "Anheben"),
    "hold": T("Holding to carry", "Halten zum Tragen"),
    "unfold": T("Turning level and unfolding the legs", "Waagerecht drehen und Beine ausklappen"),
    "wings": T("Raising the wings", "Flügel anheben"),
    "ready": T("Ready for the wash", "Bereit für die Wäsche"),
    "constant-rate": T("Constant drying rate", "Gleichbleibende Trocknungsrate"),
    "falling-rate": T("Falling drying rate", "Fallende Trocknungsrate"),
}

EVENT = {
    "hands-on": T("Both hands on the upper tube", "Beide Hände am oberen Rohr"),
    "edge-off": T("The hinge knuckles leave the floor", "Die Gelenkknäufe verlassen den Boden"),
    "feet-down": T("The four feet touch the floor", "Die vier Füße setzen auf"),
    "catch": T("The catches snap under the side tubes", "Die Rasten schnappen unter die Längsrohre"),
    "ratchet": T("The wings click into their ratchets", "Die Flügel rasten ein"),
    "wet": T("Freshly spun: 50 % residual moisture", "Frisch geschleudert: 50 % Restfeuchte"),
    "falling": T("The surfaces are dry, the drying rate falls", "Die Oberflächen sind trocken, die Trocknungsrate fällt"),
    "dry": T("Dry enough to take down", "Trocken genug zum Abnehmen"),
}

MATERIAL = {
    "steel-coated": T("Steel tube, white plastic coating, dulled", "Stahlrohr, weiß kunststoffbeschichtet, stumpf geworden"),
    "wire-pvc": T("Steel wire in a PVC jacket, greyed", "Stahldraht mit PVC-Mantel, vergraut"),
    "pp-yellowed": T("Polypropylene fittings, yellowed", "Polypropylen-Beschläge, vergilbt"),
    "pp-basket": T("Polypropylene of the laundry basket, scuffed", "Polypropylen des Wäschekorbs, verschrammt"),
    "cloth-tape": T("Grey cloth tape", "Graues Gewebeband"),
    "zinc-steel": T("Zinc-plated steel rivet", "Verzinkter Stahlniet"),
    "beech-peg": T("Beech of the clothes pegs, weathered", "Buche der Wäscheklammern, verwittert"),
    "rust": T("Rust at the rail ends", "Rost an den Stabenden"),
    "cotton-woven": T("Woven cotton of the tea towels", "Baumwollgewebe der Geschirrtücher"),
    "cotton-terry": T("Cotton terry of the guest towels", "Baumwollfrottee der Gästehandtücher"),
    "cotton-percale": T("Cotton percale of the pillowcase", "Baumwollperkal des Kopfkissenbezugs"),
}

REGION = {
    "frame": T("Coated steel tubes of rack, wings and legs", "Beschichtete Stahlrohre von Gestell, Flügeln und Beinen"),
    "wires": T("Plastic-coated rails", "Kunststoffummantelte Stäbe"),
    "fittings": T("Hinges, saddles, foot sleeves, tape and pegs", "Gelenke, Sättel, Fußhülsen, Band und Klammern"),
    "basket": T("Laundry basket", "Wäschekorb"),
    "tea-towels": T("Three tea towels", "Drei Geschirrtücher"),
    "terry-towels": T("Two terry guest towels", "Zwei Frottee-Gästehandtücher"),
    "pillowcase": T("Pillowcase", "Kopfkissenbezug"),
}

LAYER = {
    "frame-wall": T("Tube wall 0.7 mm", "Rohrwand 0,7 mm"),
    "wire-core": T("PVC jacket 0.75 mm on the wire", "PVC-Mantel 0,75 mm auf dem Draht"),
    "fitting-pp": T("Polypropylene wall 3 mm", "Polypropylenwand 3 mm"),
    "basket-pp": T("Basket wall 2.5 mm", "Korbwand 2,5 mm"),
    "tea-towel-cotton": T("Doubled tea towel 3 mm", "Doppelt liegendes Geschirrtuch 3 mm"),
    "terry-cotton": T("Doubled terry 6 mm", "Doppelt liegendes Frottee 6 mm"),
    "percale-cotton": T("Doubled pillowcase 4 mm", "Doppelt liegender Kissenbezug 4 mm"),
}

EMITTER = {
    "vapour-tea-towels": T("Moist air rising from the tea towels", "Feuchte Luft über den Geschirrtüchern"),
    "vapour-terry-towels": T("Moist air rising from the terry towels", "Feuchte Luft über den Frotteetüchern"),
    "vapour-pillowcase": T("Moist air rising from the pillowcase", "Feuchte Luft über dem Kopfkissenbezug"),
}

SYMBOL = {
    "title": T("Folded clothes airer at its basket", "Zusammengeklappter Wäscheständer am Korb"),
    "description": T("Pictogram of the stored group in three views: the folded airer as a leaning slab with the leg frames standing out at one end, the basket as a tapered tub beside it.", "Piktogramm der gelagerten Gruppe in drei Ansichten: der zusammengeklappte Ständer als lehnende Platte mit den an einem Ende vorstehenden Beinrahmen, der Korb als verjüngte Wanne daneben."),
    "note": T("True extent of the stored group: 1.32 m long, 0.57 m deep, 0.56 m high.", "Wahre Ausdehnung der gelagerten Gruppe: 1,32 m lang, 0,57 m tief, 0,56 m hoch."),
}

THERMAL_ASSUMPTIONS = [
    T("All parts are passive: radiation, convection and contact conduction with heat capacity, no internal heat and no electrical part (0 W, stated on the frame region). The only source is the evaporation of the water in the hung linen.",
      "Alle Teile sind passiv: Strahlung, Konvektion und Kontaktleitung mit Wärmekapazität, keine innere Wärme und kein elektrisches Teil (0 W, an der Region des Rahmens angegeben). Die einzige Quelle ist die Verdunstung des Wassers in der aufgehängten Wäsche."),
    T("Drying: the linen (408 g dry) is hung with 50 % residual moisture, 204 g of water (spin-drying class B of Regulation (EU) 2019/2014). Each of the three linen regions has one outlet of moist air: 1 l/s, 2 K cooler than the room by evaporative cooling, 2 g/kg wetter, together about 26 g/h, so the linen is dry after about eight hours in still room air of 20 degC and 50 % (authored estimate within the range of DIN-Fachbericht 4108-8). The operating key `moisture` scales outlets, wettedness and the water loads together.",
      "Trocknen: die Wäsche (408 g trocken) wird mit 50 % Restfeuchte aufgehängt, 204 g Wasser (Schleuderwirkungsklasse B der Verordnung (EU) 2019/2014). Jede der drei Wäscheregionen hat einen Auslass feuchter Luft: 1 l/s, durch Verdunstungskühlung 2 K kälter als der Raum, 2 g/kg feuchter, zusammen etwa 26 g/h, die Wäsche ist so nach etwa acht Stunden in ruhender Raumluft von 20 °C und 50 % trocken (Schätzwert im Bereich des DIN-Fachberichts 4108-8). Der Betriebsschlüssel `moisture` skaliert Auslässe, Benetzung und Wasserlasten gemeinsam."),
    T("Aged surfaces: the dulled white coating of the tubes reads emissivity 0.90 and solar absorptance 0.35 (new about 0.25), the greyed PVC jacket 0.92 and 0.40, the yellowed polypropylene 0.92 and 0.50 (new white about 0.30), rust 0.75 and 0.80, the bare zinc rivets 0.25 (authored estimates after Incropera Table A.11).",
      "Gealterte Oberflächen: die stumpf gewordene weiße Beschichtung der Rohre hat Emissionsgrad 0,90 und solare Absorption 0,35 (neu etwa 0,25), der vergraute PVC-Mantel 0,92 und 0,40, das vergilbte Polypropylen 0,92 und 0,50 (neu weiß etwa 0,30), Rost 0,75 und 0,80, die blanken Zinkniete 0,25 (Schätzwerte nach Incropera Tabelle A.11)."),
    T("Each region has one layer; areas are the outer surfaces of the 1:50 model. Stored and set up, the linen lies stacked in the basket and touches itself over 70 to 90 % of its surface at 20 degC; the basket floor (14 %) stands on the floor at 19 degC; carried, the hands warm 3 % of the frame to 32 degC.",
      "Jede Region hat eine Schicht; die Flächen sind die Außenflächen des 1:50-Modells. Gelagert und aufgestellt liegt die Wäsche gestapelt im Korb und berührt sich auf 70 bis 90 % ihrer Fläche bei 20 °C; der Korbboden (14 %) steht auf dem 19 °C warmen Boden; getragen erwärmen die Hände 3 % des Rahmens auf 32 °C."),
]

STRUCTURE_ASSUMPTIONS = [
    T("Stored: the folded airer (5.13 kg) stands on the two hinge knuckles of its lower edge with friction 0.5 and leans 15 degrees against the basket, whose rim takes the small horizontal thrust; the basket (1.10 kg with 0.41 kg of linen) stands on its floor.",
      "Gelagert: der zusammengeklappte Ständer (5,13 kg) steht mit Reibung 0,5 auf den beiden Gelenkknäufen seiner unteren Kante und lehnt 15 Grad am Korb, dessen Rand den kleinen Horizontalschub aufnimmt; der Korb (1,10 kg mit 0,41 kg Wäsche) steht auf seinem Boden."),
    T("Carried: two hands are pins on the upper side tube 0.55 m apart with the centre of mass between them; the basket stays on the floor.",
      "Getragen: zwei Hände sind Gelenklager am oberen Längsrohr im Abstand von 0,55 m, der Schwerpunkt liegt dazwischen; der Korb bleibt am Boden."),
    T("Set up and in use: the two leg frames are a scissor riveted at mid length; the outer frame hinges in the pivot saddles of the rack, the catches of the inner frame sit under the side tubes, so the rack rests on four points and the airer on four feet 0.87 m apart with friction 0.5. The wings hang in their ratchet hinges as cantilevers of 0.37 m.",
      "Aufgestellt und in Gebrauch: die beiden Beinrahmen sind eine in der Mitte vernietete Schere; der äußere Rahmen lagert in den Lagersätteln des Gestells, die Rasten des inneren sitzen unter den Längsrohren, das Gestell ruht so auf vier Punkten und der Ständer auf vier Füßen im Abstand von 0,87 m mit Reibung 0,5. Die Flügel hängen in ihren Rastgelenken als Kragarme von 0,37 m."),
    T("Loads: in use only the water of the six pieces (204 g) acts at the hanging points besides the masses of the linen; the pose `full-load` adds the rest of a full wet wash of 15 kg (9 kg on the rack, 3 kg on each wing), the load such airers are sold for (authored estimate).",
      "Lasten: in Gebrauch wirkt an den Hängepunkten neben den Massen der Wäsche nur das Wasser der sechs Stücke (204 g); die Pose `full-load` fügt den Rest einer vollen nassen Wäsche von 15 kg hinzu (9 kg auf dem Gestell, je 3 kg auf den Flügeln), die Last, für die solche Ständer verkauft werden (Schätzwert)."),
    T("Members: each frame two welded precision tubes of E235 (EN 10305-3), rack and legs Ø20 x 0.7 mm (A 8.49e-5 m2, I 3.96e-9 m4 for the pair), wings Ø16 x 0.7 mm. Masses are section x density (steel 7850 kg/m3): rack 1.83 kg, wings 0.69 and 0.72 kg, leg frames 0.96 and 0.92 kg.",
      "Stäbe: jeder Rahmen zwei geschweißte Präzisionsrohre aus E235 (EN 10305-3), Gestell und Beine Ø20 x 0,7 mm (A 8,49e-5 m2, I 3,96e-9 m4 für das Paar), Flügel Ø16 x 0,7 mm. Massen aus Querschnitt mal Dichte (Stahl 7850 kg/m3): Gestell 1,83 kg, Flügel 0,69 und 0,72 kg, Beinrahmen 0,96 und 0,92 kg."),
]


def decisions(silhouette, retained, merged, omitted, thin, hatching, styles, overlays):
    """🗒️ The eight decision texts of one representation."""
    return {"silhouette": T(*silhouette), "retained": T(*retained), "merged": T(*merged), "omitted": T(*omitted), "thinElements": T(*thin), "hatching": T(*hatching), "styles": T(*styles), "overlays": T(*overlays)}


NO_HATCH = ("None: no part is cut.", "Keine: kein Teil ist geschnitten.")
TONES = ("Monochrome: wings 0.94, rack 0.90, leg frames 0.86 and 0.80, rails 0.80, fittings 0.72, tape 0.45, rivets 0.40, rust 0.30, basket 0.55, tea towels 0.92, pillowcase 0.82, terry 0.70.", "Einfarbig: Flügel 0,94, Gestell 0,90, Beinrahmen 0,86 und 0,80, Stäbe 0,80, Beschläge 0,72, Band 0,45, Niete 0,40, Rost 0,30, Korb 0,55, Geschirrtücher 0,92, Kissenbezug 0,82, Frottee 0,70.")
TONES_200 = ("Monochrome. Without outlines at this scale the tone is the line: rack 0.08, legs 0.12 and 0.22, wings 0.16, rails and hinge rods 0.22, blocks 0.05, so the airer stands dark on light paper and still above the ground of the dark theme; basket 0.55, tea towels 0.92, pillowcase 0.82, terry 0.70. The solids keep the light tones of the coated tube.", "Einfarbig. Ohne Umrisse in diesem Maßstab ist der Ton die Linie: Gestell 0,08, Beine 0,12 und 0,22, Flügel 0,16, Stäbe und Gelenkstäbe 0,22, Blöcke 0,05, so steht der Ständer dunkel auf hellem Papier und noch über dem Grund des dunklen Themas; Korb 0,55, Geschirrtücher 0,92, Kissenbezug 0,82, Frottee 0,70. Die Körper behalten die hellen Töne des beschichteten Rohrs.")
TONES_500 = ("Monochrome. Without outlines at this scale the tone carries the form: legs 0.12 and 0.22 as dark lines, the rack plate 0.50 and the wing plates 0.62 as the mean grey of a grid; basket 0.55, tea towels 0.92, pillowcase 0.82, terry 0.70. The solids keep the light tones of the coated tube.", "Einfarbig. Ohne Umrisse in diesem Maßstab trägt der Ton die Form: Beine 0,12 und 0,22 als dunkle Linien, die Gestellplatte 0,50 und die Flügelplatten 0,62 als mittleres Grau eines Gitters; Korb 0,55, Geschirrtücher 0,92, Kissenbezug 0,82, Frottee 0,70. Die Körper behalten die hellen Töne des beschichteten Rohrs.")
OVERLAYS = ("One shape per part and region: tubes, rails, fittings, basket and each kind of linen carry their own thermal region.", "Eine Form je Teil und Region: Rohre, Stäbe, Beschläge, Korb und jede Wäscheart tragen je ihre eigene thermische Region.")

DRAWING = {
    50: decisions(
        ("Stored group 26.4 x 11.1 mm in the side view and 11.4 mm deep: every part is drawn as the solid it is and placed by its bone, so the three views agree in every pose. Side: the folded rack standing on its edge with all its rails, wings and leg frames lying in it, the legs standing out 0.24 m at the front end, the basket half hidden behind. Front: the pack leaning 15 degrees on the rim of the tapered basket. Plan: the pack as a narrow band beside the open basket with the stack of linen.",
         "Gelagerte Gruppe 26,4 x 11,1 mm in der Seitenansicht und 11,4 mm tief: jedes Teil ist als der Körper gezeichnet, der es ist, und von seinem Knochen platziert, die drei Ansichten stimmen so in jeder Pose überein. Seite: das zusammengeklappte Gestell auf seiner Kante mit allen Stäben, Flügel und Beinrahmen darin liegend, die Beine am vorderen Ende 0,24 m vorstehend, der Korb halb verdeckt dahinter. Vorn: das Paket 15 Grad an den Rand des verjüngten Korbs gelehnt. Grundriss: das Paket als schmales Band neben dem offenen Korb mit dem Wäschestapel."),
        ("Tubes Ø20 and Ø16 with their bends in two chords, 30 rails Ø4.5 (one missing, one sagging 14 mm), hinge rods Ø6, four ratchet hinges Ø40, two pivot saddles, two catches, two rivets Ø14, three foot sleeves Ø26 and the taped foot, the tape winding on the leg, three pegs, the basket with rolled rim, chipped corner, ventilation slots, grip hole and cable tie, six pieces of linen.",
         "Rohre Ø20 und Ø16 mit ihren Bögen in zwei Sehnen, 30 Stäbe Ø4,5 (einer fehlt, einer hängt 14 mm durch), Gelenkstäbe Ø6, vier Rastgelenke Ø40, zwei Lagersättel, zwei Rasten, zwei Niete Ø14, drei Fußhülsen Ø26 und der umwickelte Fuß, die Bandwicklung am Bein, drei Klammern, der Korb mit Rollrand, ausgebrochener Ecke, Lüftungsschlitzen, Griffloch und Kabelbinder, sechs Wäschestücke."),
        ("Each piece of linen is one folded slab; the jacket and the wire of a rail are one bar. The side view draws the rails of the folded wings in the gaps between the eleven rails of the rack, as plan and front do, so the same bars stand in all three views when a pose turns the pack towards the viewer.", "Jedes Wäschestück ist eine gefaltete Platte; Mantel und Draht eines Stabs sind ein Stab. Die Seitenansicht zeichnet die Stäbe der eingeklappten Flügel in den Lücken zwischen den elf Stäben des Gestells, wie Grundriss und Vorderansicht, so stehen dieselben Stäbe in allen drei Ansichten, wenn eine Pose das Paket dem Betrachter zudreht."),
        ("The weave and hems of the linen, the teeth of the ratchets, the spring of the pegs, the welds of the rails.", "Gewebe und Säume der Wäsche, die Zähne der Rasten, die Feder der Klammern, die Schweißpunkte der Stäbe."),
        ("Tubes at their true Ø20 and Ø16 with a 0.18 mm pen (0.58 and 0.50 mm wide), rails and hinge rods at their true section with a 0.142 mm pen in side and front view (0.23 mm wide, 0.20 mm at 1:75); in plan they are widened to 7.5 mm with a 0.102 mm pen (0.25 mm wide), so that the rails stacked in the folded pack keep a pale core; the two outer rails of the rack, half covered by its tubes, keep a 0.18 mm pen in every view, rust as a 0.13 mm texture outline over the rail ends. Every rail and hinge rod is drawn from tip to tip of its round ends, inside the tube it is welded to.", "Rohre in wahren Ø20 und Ø16 mit 0,18-mm-Stift (0,58 und 0,50 mm breit), Stäbe und Gelenkstäbe im wahren Querschnitt mit 0,142-mm-Stift in Seiten- und Vorderansicht (0,23 mm breit, 0,20 mm bei 1:75); im Grundriss sind sie auf 7,5 mm verbreitert mit 0,102-mm-Stift (0,25 mm breit), damit die im Paket gestapelten Stäbe einen hellen Kern behalten; die beiden äußeren Stäbe des Gestells, halb von seinen Rohren verdeckt, behalten in jeder Ansicht einen 0,18-mm-Stift, Rost als 0,13-mm-Texturumriss über den Stabenden. Jeder Stab und Gelenkstab ist von Spitze zu Spitze seiner runden Enden gezeichnet, im Rohr, an das er geschweißt ist."),
        ("Dots at 0.6 mm for the terry loops of the two guest towels; no part is cut.", "Punkte im Abstand von 0,6 mm für die Frotteeschlingen der beiden Gästehandtücher; kein Teil ist geschnitten."),
        TONES, OVERLAYS),
    100: decisions(
        ("Stored group 13.2 x 5.6 mm and 5.7 mm deep: tubes with single-chord bends, all centre rails, ten rails per wing (nine on the wing with the gap), hinges, pivot saddles, catches and foot sleeves; the basket with rim line and five slots.",
         "Gelagerte Gruppe 13,2 x 5,6 mm und 5,7 mm tief: Rohre mit Bögen aus einer Sehne, alle Mittelstäbe, zehn Stäbe je Flügel (neun am Flügel mit der Lücke), Gelenke, Lagersättel, Rasten und Fußhülsen; der Korb mit Randlinie und fünf Schlitzen."),
        ("Tubes Ø20 and Ø16, eleven centre rails, the wing rails, hinge rods, four hinges Ø40, two pivot saddles, two catches, four foot sleeves Ø26, basket wall, floor and rim, six pieces of linen.", "Rohre Ø20 und Ø16, elf Mittelstäbe, die Flügelstäbe, Gelenkstäbe, vier Gelenke Ø40, zwei Lagersättel, zwei Rasten, vier Fußhülsen Ø26, Korbwand, -boden und -rand, sechs Wäschestücke."),
        ("The taped foot into a plain sleeve, the chipped corner into the rim; the rails of the folded wings are drawn in all three views.", "Der umwickelte Fuß zu einer glatten Hülse, die ausgebrochene Ecke in den Rand; die Stäbe der eingeklappten Flügel sind in allen drei Ansichten gezeichnet."),
        ("Pegs, rivets, tape winding, rust and the sag of the rail (all under 15 mm).", "Klammern, Niete, Bandwicklung, Rost und der Durchhang des Stabs (alle unter 15 mm)."),
        ("Tubes at their true section: the rack frame with the 0.25 mm body pen (0.45 mm wide), wings and legs with a 0.18 mm pen (0.34 and 0.38 mm), rails and hinge rods with a 0.18 mm pen (0.23 mm wide, 0.21 mm at 1:150).", "Rohre im wahren Querschnitt: der Gestellrahmen mit dem 0,25-mm-Körperstift (0,45 mm breit), Flügel und Beine mit 0,18-mm-Stift (0,34 und 0,38 mm), Stäbe und Gelenkstäbe mit 0,18-mm-Stift (0,23 mm breit, 0,21 mm bei 1:150)."),
        NO_HATCH, TONES, OVERLAYS),
    200: decisions(
        ("Stored group 6.6 x 2.8 mm and 2.9 mm deep: every frame as straight tubes with square corners, the rails typified to six on the rack and five on each wing, hinge, pivot and catch blocks, the basket as a tapered open tub.",
         "Gelagerte Gruppe 6,6 x 2,8 mm und 2,9 mm tief: jeder Rahmen als gerade Rohre mit rechtwinkligen Ecken, die Stäbe typisiert zu sechs am Gestell und fünf je Flügel, Gelenk-, Lager- und Rastblöcke, der Korb als verjüngte offene Wanne."),
        ("Fourteen tubes, sixteen rails, the two hinge rods that carry the wing rails, four hinge blocks 40 mm, two pivot blocks 40 x 50 mm (each drawn over the tube it clasps), two catch blocks 30 x 30 x 65 mm, basket wall and floor, six pieces of linen.", "Vierzehn Rohre, sechzehn Stäbe, die zwei Gelenkstäbe, die die Flügelstäbe tragen, vier Gelenkblöcke 40 mm, zwei Lagerblöcke 40 x 50 mm (jeder über dem Rohr gezeichnet, das er umgreift), zwei Rastblöcke 30 x 30 x 65 mm, Korbwand und -boden, sechs Wäschestücke."),
        ("Eleven centre rails into six and ten wing rails into five, chosen so that every piece of linen hangs on a drawn rail (66 to 88 mm apart), the tube bends into square corners, the basket rim into the wall.", "Elf Mittelstäbe zu sechs und zehn Flügelstäbe zu fünf, so gewählt, dass jedes Wäschestück an einem gezeichneten Stab hängt (Abstand 66 bis 88 mm), die Rohrbögen zu rechtwinkligen Ecken, der Korbrand in die Wand."),
        ("Foot sleeves, pegs, rivets and every trace of use.", "Fußhülsen, Klammern, Niete und jede Gebrauchsspur."),
        ("Tubes and rails as declared slender bars: the rack frame with a 0.25 mm pen (0.35 mm wide), wings and legs with a 0.18 mm pen (0.26 and 0.28 mm), rails and hinge rods widened from 4.5 and 6 mm to 10 mm with a 0.18 mm pen (0.23 mm wide, 0.21 mm at 1:350), so a bar keeps a width that is compared with its solid when a pose lays the rack flat; every bar is drawn from tip to tip of its round ends, so the tubes close their square corners; the linen is outlined with a 0.2 mm pen.", "Rohre und Stäbe als erklärte schlanke Stäbe: der Gestellrahmen mit 0,25-mm-Stift (0,35 mm breit), Flügel und Beine mit 0,18-mm-Stift (0,26 und 0,28 mm), Stäbe und Gelenkstäbe von 4,5 und 6 mm auf 10 mm verbreitert mit 0,18-mm-Stift (0,23 mm breit, 0,21 mm bei 1:350), so behält ein Stab eine Breite, die mit seinem Körper verglichen wird, wenn eine Pose das Gestell flach legt; jeder Stab ist von Spitze zu Spitze seiner runden Enden gezeichnet, so schließen die Rohre ihre rechtwinkligen Ecken; die Wäsche ist mit 0,2-mm-Stift umrandet."),
        NO_HATCH, TONES_200, OVERLAYS),
    500: decisions(
        ("Sign of the stored group 2.6 x 1.1 mm and 1.1 mm deep, widened for print: the rack and the two wings as three filled plates 20 and 16 mm thick lying on each other, the leg frames as six tubes whose feet stand out at the front end, the basket as an eight-cornered tub with the linen in it. It keeps the characteristic outline: the long thin pack leaning on the squat basket, and opened the level plate with two wing plates on four spread legs.",
         "Zeichen der gelagerten Gruppe 2,6 x 1,1 mm und 1,1 mm tief, für den Druck verbreitert: das Gestell und die beiden Flügel als drei gefüllte, 20 und 16 mm dicke Platten aufeinander, die Beinrahmen als sechs Rohre, deren Füße am vorderen Ende vorstehen, der Korb als achteckige Wanne mit der Wäsche darin. Es behält den kennzeichnenden Umriss: das lange dünne Paket am gedrungenen Korb lehnend, und aufgeklappt die waagerechte Platte mit zwei Flügelplatten auf vier gespreizten Beinen."),
        ("Three plates, six leg tubes Ø20, basket tub and floor, six pieces of linen.", "Drei Platten, sechs Beinrohre Ø20, Korbwanne und -boden, sechs Wäschestücke."),
        ("All rails and the four tubes of each frame into one filled plate per frame (a grid of rails 44 mm apart reads as a surface at 0.09 mm spacing on paper).", "Alle Stäbe und die vier Rohre jedes Rahmens zu einer gefüllten Platte je Rahmen (ein Gitter aus Stäben im Abstand von 44 mm liest sich bei 0,09 mm Abstand auf dem Papier als Fläche)."),
        ("Hinges, saddles, sleeves, rim, slots and every trace of use.", "Gelenke, Sättel, Hülsen, Rand, Schlitze und jede Gebrauchsspur."),
        ("The leg tubes as declared slender bars with the 0.25 mm body pen (0.29 mm wide, 0.27 mm at 1:1000); plates and linen are filled and outlined with the same pen.", "Die Beinrohre als erklärte schlanke Stäbe mit dem 0,25-mm-Körperstift (0,29 mm breit, 0,27 mm bei 1:1000); Platten und Wäsche sind gefüllt und mit demselben Stift umrandet."),
        NO_HATCH, TONES_500, OVERLAYS),
}

VOLUME = {
    50: [
        T("1:50 is the whole airer at its 7.5 mm feature: rack, wings and leg frames as capsule tubes at their true Ø20 and Ø16 with every bend in two chords, each rail a slender bar Ø4.5, hinge rods Ø6, ratchet hinge knuckles Ø40 x 36 mm on which the folded pack stands, pivot saddles, catch arms and saddles, rivets Ø14 and foot sleeves Ø26. The basket is hollow: a tapered wall 2.5 mm thick (declared thin by its hole), a floor sheet and the rolled rim; the six pieces of linen are declared sheets 6 to 12 mm thick, each on its own bone.",
          "1:50 ist der ganze Ständer bei seinem 7,5-mm-Merkmal: Gestell, Flügel und Beinrahmen als Kapselrohre in wahren Ø20 und Ø16 mit jedem Bogen in zwei Sehnen, jeder Stab ein schlanker Stab Ø4,5, Gelenkstäbe Ø6, Rastgelenkknäufe Ø40 x 36 mm, auf denen das zusammengeklappte Paket steht, Lagersättel, Rastarme und -sättel, Niete Ø14 und Fußhülsen Ø26. Der Korb ist hohl: eine verjüngte, 2,5 mm dicke Wand, ein Bodenblatt und der Rollrand; die sechs Wäschestücke sind als Blätter erklärt, 6 bis 12 mm dick, jedes an seinem eigenen Knochen."),
        T("Traces of use as geometry: the outer centre rail is two bars meeting 14 mm low, the eighth rail of the rear wing is absent, the right foot sleeve of the outer leg frame is a winding of cloth tape and a second winding sits on that leg, three beech pegs hang on the rails, the rim of the basket has a notch 50 mm long and 5.5 mm deep, rust sits as texture collars on four rail ends. Thermal: every body solid is the surface of its region, three pads mark the vapour outlets. Structure: the tubes as the members they are, joints at saddles, hinges and rivets, mass markers at the twelve centres of mass.",
          "Gebrauchsspuren als Geometrie: der äußere Mittelstab besteht aus zwei Stäben, die sich 14 mm tiefer treffen, der achte Stab des hinteren Flügels fehlt, die rechte Fußhülse des äußeren Beinrahmens ist eine Wicklung aus Gewebeband und eine zweite Wicklung sitzt an diesem Bein, drei Buchenklammern hängen an den Stäben, der Korbrand hat eine 50 mm lange und 5,5 mm tiefe Kerbe, Rost sitzt als Texturmanschette an vier Stabenden. Thermisch: jeder Körper ist die Oberfläche seiner Region, drei Flecken markieren die Dampfauslässe. Tragwerk: die Rohre als die Stäbe, die sie sind, Gelenke an Sätteln, Gelenken und Nieten, Massenmarken an den zwölf Schwerpunkten."),
    ],
    100: [
        T("1:100 at its 15 mm feature: the tubes keep their true section with single-chord bends, all eleven centre rails stay, each wing has its ten rails at 44 mm (nine on the rear wing, so the gap still reads and the guest towels hang on a rail), hinges Ø40, pivot saddles 36 x 48 mm, the catches that carry the rack on the inner legs with saddles thickened to 15 mm and four plain foot sleeves Ø26 x 90 mm; pegs, rivets, tape, rust and the sag are left out. The basket is a tapered wall with a floor sheet and a plain rim 16 mm high. Structure: members, joints at saddles and hinges, mass markers.",
          "1:100 bei seinem 15-mm-Merkmal: die Rohre behalten ihren wahren Querschnitt mit Bögen aus einer Sehne, alle elf Mittelstäbe bleiben, jeder Flügel hat seine zehn Stäbe im Abstand von 44 mm (neun am hinteren Flügel, die Lücke bleibt lesbar und die Gästehandtücher hängen an einem Stab), Gelenke Ø40, Lagersättel 36 x 48 mm, die Rasten, die das Gestell auf den inneren Beinen tragen, mit auf 15 mm verdickten Sätteln und vier glatte Fußhülsen Ø26 x 90 mm; Klammern, Niete, Band, Rost und der Durchhang entfallen. Der Korb ist eine verjüngte Wand mit Bodenblatt und glattem, 16 mm hohem Rand. Tragwerk: Stäbe, Gelenke an Sätteln und Gelenken, Massenmarken."),
    ],
    200: [
        T("1:200 at its 30 mm feature: every frame is four straight slender tubes at their true section meeting at square corners, the rails are typified to six on the rack and five on each wing at true places of the 1:50 grid where the linen hangs (one centre rail stands midway between two), a hinge rod carries the inner ends of the wing rails, hinges are blocks of 40 mm, the pivots blocks 40 x 50 x 50 mm and the catches blocks 30 x 30 x 65 mm that bridge from the inner legs to the frame tubes; sleeves and every trace of use are left out. The basket is one tapered hollow wall that takes its rim in, with its floor sheet. Structure: members, joints at the blocks, mass markers.",
          "1:200 bei seinem 30-mm-Merkmal: jeder Rahmen besteht aus vier geraden schlanken Rohren im wahren Querschnitt mit rechtwinkligen Ecken, die Stäbe sind typisiert zu sechs am Gestell und fünf je Flügel an wahren Plätzen des Rasters von 1:50, wo die Wäsche hängt (ein Mittelstab steht mittig zwischen zweien), ein Gelenkstab trägt die inneren Enden der Flügelstäbe, die Gelenke sind Blöcke von 40 mm, die Lager Blöcke 40 x 50 x 50 mm und die Rasten Blöcke 30 x 30 x 65 mm, die von den inneren Beinen zu den Rahmenrohren reichen; Hülsen und jede Gebrauchsspur entfallen. Der Korb ist eine verjüngte hohle Wand, die ihren Rand aufnimmt, mit ihrem Bodenblatt. Tragwerk: Stäbe, Gelenke an den Blöcken, Massenmarken."),
    ],
    500: [
        T("Minimal: 1:500 at its 75 mm feature, widened for print: the rack is one envelope plate 1.04 x 0.57 m and 20 mm thick that takes the hinge knuckles in, each wing one envelope plate 0.39 x 0.53 m and 16 mm thick (a grid of rails 44 mm apart is a surface at this scale), the leg frames six slender tubes Ø20, the side tubes of the inner frame run 29 mm further to end under the rack plate where the catches hold it, the basket an eight-cornered hollow tub with a wall widened from 2.5 to about 3.5 mm and its floor sheet, the linen six sheets. The plates are envelopes and no surfaces: the thermal list keeps the tubes of rack and wings, six rails of the rack and five of each wing at their true section and hinge and pivot blocks of 75 mm as the surfaces of their regions (a plate would overstate the surface of the rails sevenfold); the structure list keeps the side tubes and wing arms as members. The model is already minimal: one solid per frame, tube and piece.",
          "Minimal: 1:500 bei seinem 75-mm-Merkmal, für den Druck verbreitert: das Gestell ist eine Hüllplatte 1,04 x 0,57 m und 20 mm dick, die die Gelenkknäufe aufnimmt, jeder Flügel eine Hüllplatte 0,39 x 0,53 m und 16 mm dick (ein Gitter aus Stäben im Abstand von 44 mm ist in diesem Maßstab eine Fläche), die Beinrahmen sechs schlanke Rohre Ø20, die Seitenrohre des inneren Rahmens laufen 29 mm weiter und enden unter der Gestellplatte, wo die Rasten sie halten, der Korb eine achteckige hohle Wanne mit von 2,5 auf etwa 3,5 mm verbreiterter Wand und ihrem Bodenblatt, die Wäsche sechs Blätter. Die Platten sind Hüllen und keine Oberflächen: die thermische Liste behält die Rohre von Gestell und Flügeln, sechs Stäbe des Gestells und fünf je Flügel im wahren Querschnitt sowie Gelenk- und Lagerblöcke von 75 mm als Flächen ihrer Regionen (eine Platte würde die Oberfläche der Stäbe siebenfach überschätzen); die Tragwerksliste behält die Längsrohre und Flügelarme als Stäbe. Das Modell ist bereits minimal: ein Körper je Rahmen, Rohr und Stück."),
    ],
}
