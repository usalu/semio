"""📚️ The words and the physical tables of `reclaimed-cast-iron-stove`: texts in English and German, references, materials, the thermal and the structural model. Imported by `author-reclaimed-cast-iron-stove.py`, which holds the geometry.

@see ./author-reclaimed-cast-iron-stove.py — the authoritative generator
"""


def T(en, de):
    """🗣️ A bilingual text, English first."""
    return {"en": en, "de": de}


TAGS = [
    ("component", ("component", "Bauteil")), ("reclaimed", ("reclaimed", "wiederverwendet")), ("cast-iron", ("cast iron", "Gusseisen")), ("stove", ("stove", "Ofen")),
    ("heating", ("heating", "Heizung")), ("heater", ("heater", "Heizgerät")), ("fire", ("fire", "Feuer")), ("combustion", ("combustion", "Verbrennung")), ("solid-fuel", ("solid fuel", "Festbrennstoff")),
    ("flue", ("flue", "Abgasrohr")), ("rust", ("rust", "Rost")), ("historic", ("historic", "historisch")), ("pallet", ("pallet", "Palette")), ("ratchet-strap", ("ratchet strap", "Ratschengurt")), ("strapped", ("strapped", "gurtgesichert")),
]

ASSET_TEXT = {
    "title": ("Reclaimed Cast-Iron Stove", "Gebrauchter Gusseisenofen"),
    "summary": (
        "A cylindrical cast-iron room stove of about 1930, 1.10 m high to its top plate and 0.36 m across the body: four paw feet, an ash pit with ash door and draught rosette, a fire chamber lined with fireclay behind a curved fire door, an upper body under a cornice, a top plate with a lifting lid and a 118 mm flue collar at the rear. It was taken out of a flat: a film of rust lies over the old stove black, a crust of furnace cement still rings the collar, the latch of the fire door is a later bolt. In the hall of the component exchange it stands strapped upright on a pallet on its hearth plate of sheet steel, with its loose 120 mm flue elbow in front of it ({total:.0f} kg in all, the stove {ms:.0f} kg); a forklift lifts the pallet, and the stove is reinstalled on the hearth plate, cold and firing at 6 kW.",
        "Ein zylindrischer gusseiserner Zimmerofen um 1930, 1,10 m hoch bis zur Deckplatte und 0,36 m im Durchmesser: vier Tatzenfüße, ein Aschenraum mit Aschentür und Luftrosette, ein mit Schamotte ausgekleideter Feuerraum hinter einer gewölbten Feuertür, ein Oberteil unter einem Gesims, eine Deckplatte mit abnehmbarem Deckel und hinten ein 118-mm-Rauchrohrstutzen. Er wurde aus einer Wohnung ausgebaut: ein Rostfilm liegt über der alten Ofenschwärze, eine Kruste Ofenkitt umgibt noch den Stutzen, der Riegel der Feuertür ist eine spätere Schraube. In der Halle der Bauteilbörse steht er aufrecht auf einer Palette verzurrt, auf seinem Ofenblech, sein loser 120-mm-Rauchrohrbogen davor (zusammen {total:.0f} kg, der Ofen {ms:.0f} kg); ein Stapler hebt die Palette, und der Ofen wird auf dem Ofenblech wieder aufgestellt, kalt und mit 6 kW befeuert."),
    "notes": (
        "Dimensions authored after typical cylindrical cast-iron continuous-burning stoves of German foundries of 1920 to 1940 (DIN 18890 class, 5 to 7 kW); no single object was measured and no maker is named. Stove mass {ms:.1f} kg: castings from section x 7150 kg/m3 plus 20 kg of fireclay lining, grate, baffle and ash pan inside the closed body (authored estimate); centre of mass {ys:.3f} m above the feet. Elbow {me:.2f} kg of 2 mm sheet steel; hearth plate 1.0 x 0.8 m of 2 mm sheet steel, 12.6 kg (authored estimate, sized after the 50 cm and 30 cm of the MFeuV); pallet 25 kg and two straps of 1.1 kg. Standards and literature are cited from general knowledge; the documents were not opened for this model.",
        "Maße nach typischen zylindrischen gusseisernen Dauerbrandöfen deutscher Gießereien von 1920 bis 1940 (Klasse der DIN 18890, 5 bis 7 kW); kein einzelnes Objekt wurde gemessen und kein Hersteller genannt. Ofenmasse {ms:.1f} kg: Gussteile aus Querschnitt x 7150 kg/m3 zuzüglich 20 kg Schamotteauskleidung, Rost, Umlenkplatte und Aschekasten im geschlossenen Körper (Schätzwert); Schwerpunkt {ys:.3f} m über den Füßen. Bogen {me:.2f} kg aus 2-mm-Stahlblech; Ofenblech 1,0 x 0,8 m aus 2-mm-Stahlblech, 12,6 kg (Schätzwert, bemessen nach den 50 cm und 30 cm der MFeuV); Palette 25 kg und zwei Gurte zu 1,1 kg. Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."),
}


def references():
    """📖️ Standards and literature."""
    return [
        ("din-18890", "DIN 18890-1:1974 Dauerbrandöfen für feste Brennstoffe; Verfeuerung von Kohleprodukten, Anforderungen, Prüfung, Kennzeichnung (continuous-burning room stoves: nominal heat output, flue gas temperature, required draught, flue spigot diameters 110 to 150 mm)."),
        ("en-13240", "EN 13240:2001+A2:2004 Roomheaters fired by solid fuel, requirements and test methods: nominal heat output, efficiency at least 50 %, flue gas mass flow and flue gas temperature at the spigot, test draught 12 Pa, safety distances and surface temperatures."),
        ("en-1561", "EN 1561:2011 Founding, grey cast irons: EN-GJL-200, tensile strength 200 to 300 MPa, modulus of elasticity 88 to 113 GPa, density 7.15 g/cm3, thermal conductivity about 50 W/(m K) at 100 degC, specific heat about 460 J/(kg K) between 20 and 200 degC (informative annex)."),
        ("en-1856-2", "EN 1856-2:2009 Chimneys, requirements for metal chimneys, part 2: metal flue liners and connecting flue pipes (steel connecting flue pipe of 2 mm wall for solid fuel, nominal diameter 120 mm); formerly DIN 1298."),
        ("en-13698-1", "EN 13698-1:2003 Pallet production specification, part 1: construction specification for 800 mm x 1200 mm flat wooden pallets (boards 22 mm, blocks 78 mm, height 144 mm, about 25 kg)."),
        ("en-12195-2", "EN 12195-2:2000 Load restraint assemblies on road vehicles, safety, part 2: web lashing made from man-made fibres (50 mm polyester webbing with ratchet tensioner and claw hooks, lashing capacity 2500 daN)."),
        ("iso-2328", "ISO 2328:2011 Fork-lift trucks, hook-on type fork arms and fork arm carriages, mounting dimensions (fork arms 100 mm wide for trucks up to 2.5 t)."),
        ("en-iso-10456", "EN ISO 10456:2007 Building materials and products, hygrothermal properties, tabulated design values: cast iron 50 W/(m K), steel 50 W/(m K) and 450 J/(kg K), softwood 0.12 W/(m K) and 1600 J/(kg K), ceramic and fireclay about 1.0 W/(m K) and 1000 J/(kg K)."),
        ("ashrae-radiation", "ASHRAE Handbook, Fundamentals (2021), chapter on heat transfer, thermal radiation properties of surfaces: oxidised and rusted cast iron 0.6 to 0.85, stove black and lampblack 0.9 to 0.97, galvanised steel weathered 0.25 to 0.3, wood and textiles about 0.9 (rounded typical values guided by this chapter, not table look-ups)."),
        ("recknagel-2019", "Recknagel, H.; Sprenger, E.; Albers, K.-J.: Taschenbuch für Heizung und Klimatechnik, 79. Auflage, 2019: individual room heaters for solid fuel, efficiencies of older cast-iron stoves 60 to 75 %, surface temperatures of 150 to 350 degC, flue gas 250 to 350 degC, about 10 g/s of flue gas at 8 to 9 kW of fuel input."),
        ("mfeuv-2007", "Muster-Feuerungsverordnung (MFeuV), version of September 2007, section 4: floors of combustible material in front of the firing opening are protected by a non-combustible covering reaching at least 50 cm ahead and 30 cm to each side of the opening."),
        ("din-1356-1", "DIN 1356-1:1995 Building drawings, part 1: types of drawings, contents and basic principles of presentation (scales, line groups)."),
    ]


def M(id, en, de, e, a, rho, k, c, src, ref, E=None, f=None):
    """🧱️ One material."""
    m = {"id": id, "title": T(en, de), "emissivity": e, "solarAbsorptivity": a, "densityKgM3": rho, "conductivityWmK": k, "specificHeatJKgK": c}
    if E:
        m["elasticModulusPa"] = E
        m["strengthPa"] = f
    m.update(source=src, reference=ref)
    return m


def materials():
    """🎨️ The asset materials; used and weathered surfaces differ from new ones."""
    return [
        M("cast-iron-rusted", "Grey cast iron, film of rust over worn stove black", "Grauguss, Rostfilm über abgenutzter Ofenschwärze", 0.85, 0.8, 7150, 50, 460, "authored-estimate", "ashrae-radiation", 100e9, 200e6),
        M("cast-iron-blacked", "Grey cast iron of the doors and lid, stove black rubbed bright at the edges", "Grauguss der Türen und des Deckels, Ofenschwärze an den Kanten blank gerieben", 0.9, 0.9, 7150, 50, 460, "authored-estimate", "ashrae-radiation", 100e9, 200e6),
        M("cast-iron-sooted", "Grey cast iron of the flue collar, sooted inside and out", "Grauguss des Rauchrohrstutzens, innen und außen verrußt", 0.95, 0.95, 7150, 50, 460, "authored-estimate", "ashrae-radiation", 100e9, 200e6),
        M("fireclay", "Fireclay lining of the fire chamber, glazed by use", "Schamotteauskleidung des Feuerraums, vom Gebrauch verglast", 0.75, 0.7, 2000, 1.0, 1000, "literature", "en-iso-10456"),
        M("furnace-cement", "Old furnace cement at the flue joint, cracked", "Alter Ofenkitt an der Rauchrohrfuge, gerissen", 0.9, 0.6, 1900, 1.0, 900, "authored-estimate", "en-iso-10456"),
        M("sheet-steel-blued", "Sheet steel 2 mm of the flue elbow, heat-blued and rusty at the seams", "Stahlblech 2 mm des Rauchrohrbogens, angelaufen und an den Nähten rostig", 0.8, 0.85, 7850, 50, 450, "authored-estimate", "ashrae-radiation", 210e9, 235e6),
        M("sheet-steel-plate", "Sheet steel 2 mm of the hearth plate, scuffed grey and scorched ahead of the fire door", "Stahlblech 2 mm des Ofenblechs, grau verkratzt und vor der Feuertür versengt", 0.7, 0.75, 7850, 50, 450, "authored-estimate", "ashrae-radiation", 210e9, 235e6),
        M("steel-bolt", "Bright steel bolt that replaces the lost latch", "Blanke Stahlschraube anstelle des verlorenen Riegels", 0.35, 0.5, 7850, 50, 450, "authored-estimate", "ashrae-radiation", 210e9, 400e6),
        M("steel-zinc", "Zinc-plated steel of ratchets and hooks, dull", "Verzinkter Stahl der Ratschen und Haken, stumpf", 0.28, 0.6, 7850, 50, 450, "authored-estimate", "ashrae-radiation", 210e9, 235e6),
        M("spruce-weathered", "Pallet spruce, grey and scuffed", "Palettenfichte, vergraut und abgestoßen", 0.9, 0.7, 450, 0.12, 1600, "literature", "en-iso-10456", 10e9, 18e6),
        M("spruce-new", "Pallet spruce of a replaced deck board, still light", "Palettenfichte eines ersetzten Deckbretts, noch hell", 0.9, 0.45, 450, 0.12, 1600, "literature", "en-iso-10456", 10e9, 18e6),
        M("polyester-webbing", "Polyester lashing webbing 50 mm, faded orange", "Polyester-Zurrgurtband 50 mm, verblasst orange", 0.9, 0.7, 1380, 0.25, 1200, "authored-estimate", "en-12195-2"),
    ]


def Lay(id, en, de, kind, mat, t, res, hc, src="literature", ref="en-iso-10456"):
    """🧅️ One thermal layer."""
    return {"id": id, "title": T(en, de), "kind": kind, "material": mat, "thicknessM": t, "resistanceM2KW": res, "heatCapacityJM2K": hc, "source": src, "reference": ref}


def R(id, en, de, kind, model, mat, area, L, geom, layers, hc, src, ref, **k):
    """🔥️ One thermal region."""
    r = {"id": id, "title": T(en, de), "kind": kind, "model": model, "material": mat, "areaM2": area, "characteristicLengthM": L, "geometry": geom, "skyViewFactor": 0.4, "layers": layers, "heatCapacityJM2K": hc, "source": src, "reference": ref}
    r.update(k)
    return r


def thermal_model(a):
    """🌡️ Six regions of the stove driven by the fire, three passive regions, the flue gas and the plume."""
    iron8 = lambda mat: Lay("shell", "Grey cast iron 8 mm", "Grauguss 8 mm", "metal", mat, 0.008, 0.00016, 26300, ref="en-1561")
    return {
        "environment": {"airTempC": 15, "meanRadiantTempC": 15, "skyTempC": 14, "groundTempC": 14, "relativeHumidity": 0.6, "windMS": 0.2, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 0, "pressurePa": 101325},
        "passengers": [],
        "operating": [{"id": "fire", "title": T("Fire on the grate", "Feuer auf dem Rost"), "levels": [{"v": 0, "title": T("Cold", "Kalt")}, {"v": 0.35, "title": T("Ember bed, about 2 kW", "Glutbett, etwa 2 kW")}, {"v": 1, "title": T("Nominal 6 kW heat output (8.6 kW fuel)", "Nennwärmeleistung 6 kW (8,6 kW Brennstoff)")}]}],
        "regions": [
            R("fire-chamber", "Fire chamber shell, fireclay-lined", "Feuerraummantel, mit Schamotte ausgekleidet", "surface", "operating", "cast-iron-rusted", a["fire-chamber"], 0.47, "cylinder",
              [Lay("lining", "Fireclay lining 25 mm", "Schamotteauskleidung 25 mm", "masonry", "fireclay", 0.025, 0.025, 50000), iron8("cast-iron-rusted")], 76300, "authored-estimate", "recknagel-2019",
              operating={"key": "fire", "heatW": 2600}, ratedPowerW=8600, ratedPowerBasis="fuel-input"),
            R("upper-body", "Upper body, cornice, top plate and lid", "Oberteil, Gesims, Deckplatte und Deckel", "surface", "operating", "cast-iron-rusted", a["upper-body"], 0.3, "cylinder", [iron8("cast-iron-rusted")], 26300, "authored-estimate", "recknagel-2019", operating={"key": "fire", "heatW": 1900}),
            R("ash-pit", "Ash pit, base skirt and feet", "Aschenraum, Sockel und Füße", "surface", "operating", "cast-iron-rusted", a["ash-pit"], 0.33, "cylinder", [iron8("cast-iron-rusted")], 26300, "authored-estimate", "recknagel-2019", operating={"key": "fire", "heatW": 450}),
            R("doors", "Fire door and ash door with rosette, hinges and latches", "Feuertür und Aschentür mit Rosette, Bändern und Riegeln", "surface", "operating", "cast-iron-blacked", a["doors"], 0.26, "vertical-plate",
              [Lay("plate", "Grey cast iron 12 mm", "Grauguss 12 mm", "metal", "cast-iron-blacked", 0.012, 0.00024, 39500, ref="en-1561")], 39500, "authored-estimate", "recknagel-2019", operating={"key": "fire", "heatW": 600}),
            R("flue-collar", "Flue collar 118 mm with the crust of old furnace cement", "Rauchrohrstutzen 118 mm mit der Kruste alten Ofenkitts", "exhaust", "operating", "cast-iron-sooted", a["flue-collar"], 0.118, "cylinder",
              [Lay("casting", "Grey cast iron 7 mm", "Grauguss 7 mm", "metal", "cast-iron-sooted", 0.007, 0.00014, 23000, ref="en-1561")], 23000, "authored-estimate", "din-18890", operating={"key": "fire", "heatW": 100}),
            R("flue-elbow", "Flue elbow 120 mm of 2 mm sheet steel", "Rauchrohrbogen 120 mm aus 2-mm-Stahlblech", "exhaust", "operating", "sheet-steel-blued", a["flue-elbow"], 0.124, "cylinder",
              [Lay("sheet", "Sheet steel 2 mm", "Stahlblech 2 mm", "metal", "sheet-steel-blued", 0.002, 0.00004, 7100)], 7100, "authored-estimate", "en-1856-2", operating={"key": "fire", "heatW": 350}),
            R("hearth-plate", "Hearth plate of 2 mm sheet steel", "Ofenblech aus 2-mm-Stahlblech", "surface", "passive", "sheet-steel-plate", a["hearth-plate"], 0.8, "horizontal-plate-up",
              [Lay("sheet", "Sheet steel 2 mm", "Stahlblech 2 mm", "metal", "sheet-steel-plate", 0.002, 0.00004, 7100)], 7100, "authored-estimate", "mfeuv-2007"),
            R("pallet", "Weathered pallet timber", "Verwittertes Palettenholz", "surface", "passive", "spruce-weathered", a["pallet"], 0.144, "horizontal-plate-up", [], 15800, "literature", "en-iso-10456"),
            R("straps", "Lashing straps with ratchets and hooks", "Zurrgurte mit Ratschen und Haken", "surface", "passive", "polyester-webbing", a["straps"], 0.05, "vertical-plate", [], 3300, "authored-estimate", "en-12195-2"),
        ],
        "emitters": [
            {"id": "flue-gas", "kind": "flue", "title": T("Flue gas leaving the elbow into the chimney", "Abgas vom Bogen in den Schornstein"), "anchor": "flue-outlet", "directionDeg": 180, "diameterM": 0.12, "operatingKey": "fire", "volumeFlowM3S": 0.0165, "temperatureRiseK": 260, "vapourKgPerKg": 0.06, "source": "authored-estimate", "reference": "recknagel-2019"},
            {"id": "stove-plume", "kind": "plume", "title": T("Free-convection plume over the hot top plate", "Freie Konvektionsfahne über der heißen Deckplatte"), "anchor": "top-centre", "directionDeg": 90, "diameterM": 0.42, "region": "upper-body", "source": "authored-estimate", "reference": "recknagel-2019"},
        ],
        "assumptions": [
            T("Nameplate: 6 kW nominal heat output at about 70 % efficiency, the usual figure for a cast-iron continuous-burning stove of this age, is 8.6 kW of fuel input (about 2 kg of air-dry beech an hour); it is stated once on the fire chamber as fuel input.",
              "Typenschild: 6 kW Nennwärmeleistung bei etwa 70 % Wirkungsgrad, dem üblichen Wert eines gusseisernen Dauerbrandofens dieses Alters, sind 8,6 kW Brennstoffzufuhr (etwa 2 kg lufttrockene Buche je Stunde); sie steht einmal am Feuerraum als Brennstoffleistung."),
            T("A room stove gives its whole useful output to the room through its surfaces: 2600 W from the fire chamber, 1900 W from the upper body and top plate, 600 W from the doors, 450 W from the ash pit, 100 W from the collar and 350 W from the elbow, together 6000 W; the remaining 2.6 kW leave as flue gas of about 275 degC (10 g/s, 260 K above the room).",
              "Ein Zimmerofen gibt seine ganze Nutzleistung über seine Oberflächen an den Raum ab: 2600 W vom Feuerraum, 1900 W von Oberteil und Deckplatte, 600 W von den Türen, 450 W vom Aschenraum, 100 W vom Stutzen und 350 W vom Bogen, zusammen 6000 W; die übrigen 2,6 kW gehen als Abgas von etwa 275 °C (10 g/s, 260 K über Raumtemperatur) verloren."),
            T("Used surfaces differ from new ones: the rust film over worn stove black has emissivity 0.85 where fresh stove black has about 0.95; the doors kept their blacking (0.90), the collar is sooted (0.95), the elbow heat-blued (0.80), the zinc of the ratchets dulled (0.28 instead of about 0.1 when bright) and the pallet timber greyed (solar absorptance 0.7 instead of 0.45 of the replaced board). All are authored estimates after ASHRAE.",
              "Gebrauchte Oberflächen unterscheiden sich von neuen: der Rostfilm über abgenutzter Ofenschwärze hat den Emissionsgrad 0,85, frische Ofenschwärze etwa 0,95; die Türen haben ihre Schwärze behalten (0,90), der Stutzen ist verrußt (0,95), der Bogen angelaufen (0,80), das Zink der Ratschen stumpf (0,28 statt etwa 0,1 im blanken Zustand) und das Palettenholz vergraut (solare Absorption 0,7 statt 0,45 des ersetzten Bretts). Alles Schätzwerte nach ASHRAE."),
            T("The fire chamber is layered: 25 mm of fireclay (50 kJ/(m2 K)) inside the 8 mm casting (7150 kg/m3 x 460 J/(kg K) x 0.008 m = 26 kJ/(m2 K)); every other casting stores heat in its wall alone. Stored and lifted the stove is cold at the 15 degC of the unheated hall, out of the sun.",
              "Der Feuerraum ist geschichtet: 25 mm Schamotte (50 kJ/(m2 K)) im 8-mm-Guss (7150 kg/m3 x 460 J/(kg K) x 0,008 m = 26 kJ/(m2 K)); jedes andere Gussteil speichert Wärme allein in seiner Wand. Gelagert und angehoben ist der Ofen kalt bei den 15 °C der unbeheizten Halle, ohne Sonne."),
        ],
    }


def structure_model(ms, me, total):
    """🏗️ Quasi-static rigid-body statics on the pallet runners, the fork arms or the stove feet."""
    return {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": [],
            "assumptions": [
                T(f"Each pose names its own supports. Stored: the {total:.0f} kg (stove {ms:.0f} kg, elbow {me:.1f} kg, hearth plate 12.6 kg, pallet 25 kg, straps 2.2 kg) stand on the three bottom boards of the pallet as unilateral contacts with friction 0.5; the stove stands with its four cast feet on the hearth plate, which lies on the deck boards, and these carry it through the stringer boards and the nine blocks into the bottom boards.",
                  f"Jede Pose nennt ihre eigenen Auflager. Gelagert: die {total:.0f} kg (Ofen {ms:.0f} kg, Bogen {me:.1f} kg, Ofenblech 12,6 kg, Palette 25 kg, Gurte 2,2 kg) stehen auf den drei Bodenbrettern der Palette als einseitige Kontakte mit Reibung 0,5; der Ofen steht mit seinen vier Gussfüßen auf dem Ofenblech, das auf den Deckbrettern liegt, und diese tragen ihn über die Querbretter und die neun Klötze in die Bodenbretter abtragen."),
                T(f"Lifted: a forklift has entered the short side and carries the pallet with everything on it on two fork arms 100 mm wide under the three stringer boards, 0.25 m above the floor; each arm takes about {total * 9.81 / 2000:.2f} kN. The two straps, pre-tensioned by their ratchets, hold the top-heavy stove against tipping during travel; their tension is an internal force and no load of the statics.",
                  f"Angehoben: ein Stapler ist von der Schmalseite eingefahren und trägt die Palette mit allem darauf auf zwei 100 mm breiten Gabelzinken unter den drei Querbrettern, 0,25 m über dem Boden; jeder Zinken nimmt etwa {total * 9.81 / 2000:.2f} kN auf. Die zwei Gurte, von ihren Ratschen vorgespannt, halten den kopflastigen Ofen beim Fahren gegen Kippen; ihre Spannung ist eine innere Kraft und keine Last der Statik."),
                T(f"Reinstalled: the stove stands on its four feet (contacts, friction 0.4) on its hearth plate of 2 mm sheet steel, which came with it on the pallet and now lies on the floor of the room (contact, friction 0.4) reaching 0.5 m ahead of the fire door, and carries a 3 kg fuel charge and, when firing, a kettle of 3 l; with its own {ms * 9.81 / 1000:.2f} kN each foot takes about {(ms * 9.81 + 68.6) / 4000:.2f} kN. The elbow rests on the collar; the pallet stays on its bottom boards, the opened straps hang from their hooks down its ends and lie on the floor.",
                  f"Wieder aufgestellt: der Ofen steht auf seinen vier Füßen (Kontakte, Reibung 0,4) auf seinem Ofenblech aus 2-mm-Stahlblech, das mit ihm auf der Palette kam und nun auf dem Boden des Raums liegt (Kontakt, Reibung 0,4) und 0,5 m vor die Feuertür reicht, und trägt eine Brennstoffauflage von 3 kg und im Betrieb einen Kessel mit 3 l; mit seinen eigenen {ms * 9.81 / 1000:.2f} kN nimmt jeder Fuß etwa {(ms * 9.81 + 68.6) / 4000:.2f} kN auf. Der Bogen sitzt auf dem Stutzen; die Palette bleibt auf ihren Bodenbrettern, die geöffneten Gurte hängen von ihren Haken an den Enden herab und liegen am Boden."),
                T("The stove is one rigid casting with a point mass at its centre of mass, taken from the 1:50 parts (section x 7150 kg/m3) and the fittings inside; grey cast iron EN-GJL-200 carries its own weight at stresses far below its strength, so no member check governs.",
                  "Der Ofen ist ein starres Gussstück mit einer Punktmasse in seinem Schwerpunkt, ermittelt aus den 1:50-Teilen (Querschnitt x 7150 kg/m3) und den Einbauten; Grauguss EN-GJL-200 trägt sein Eigengewicht bei Spannungen weit unter seiner Festigkeit, kein Stabnachweis wird maßgebend."),
            ], "clinical": False}


POSE_TEXT = {
    "stored": (("Strapped on the pallet", "Auf der Palette verzurrt"),
               ("As the component exchange keeps it: the stove upright on its hearth plate in the middle of an EPAL pallet, two ratchet straps from the deck ends over its top plate, the loose flue elbow standing on its socket in front of the ash door; cold, doors latched.",
                "Wie die Bauteilbörse ihn lagert: der Ofen aufrecht auf seinem Ofenblech in der Mitte einer EPAL-Palette, zwei Ratschengurte von den Deckenden über seine Deckplatte, der lose Rauchrohrbogen auf seiner Muffe vor der Aschentür stehend; kalt, Türen verriegelt.")),
    "lifted": (("Lifted on the fork", "Auf der Gabel angehoben"),
               ("A forklift has run its two fork arms from the short side under the stringer boards and lifts the pallet with the strapped stove and the elbow 0.25 m off the floor.",
                "Ein Stapler ist mit seinen zwei Gabelzinken von der Schmalseite unter die Querbretter gefahren und hebt die Palette mit dem verzurrten Ofen und dem Bogen 0,25 m vom Boden.")),
    "reinstalled": (("Reinstalled, firing at 6 kW", "Wieder aufgestellt, mit 6 kW befeuert"),
                    ("Back in a room on its hearth plate, which reaches 0.5 m ahead of the fire door, 2.6 m behind the pallet: the elbow sits on the collar and leads into the chimney 1.33 m above the floor, beech logs burn at the nominal 6 kW, the shell of the fire chamber is near 300 degC and a kettle stands on the lid. The opened straps hang from their hooks down both ends of the empty pallet and lie on the floor, ratchets up.",
                     "Wieder in einem Raum auf seinem Ofenblech, das 0,5 m vor die Feuertür reicht, 2,6 m hinter der Palette: der Bogen sitzt auf dem Stutzen und führt 1,33 m über dem Boden in den Schornstein, Buchenscheite brennen mit der Nennleistung von 6 kW, der Mantel des Feuerraums hat nahe 300 °C und ein Kessel steht auf dem Deckel. Die geöffneten Gurte hängen von ihren Haken an beiden Enden der leeren Palette herab und liegen am Boden, die Ratschen oben.")),
    "reinstalled-cold": (("Reinstalled, cold", "Wieder aufgestellt, kalt"),
                         ("The same place before the first fire: the elbow fitted, a charge of logs laid on the grate, everything at room temperature.",
                          "Derselbe Ort vor dem ersten Feuer: der Bogen aufgesteckt, eine Auflage Scheite auf dem Rost, alles auf Raumtemperatur.")),
}

CLIP_TEXT = {
    "lift": (("Lift on the fork", "Auf der Gabel anheben"),
             ("The fork arms enter under the stringer boards, take the pallet and raise it with the strapped stove 0.25 m in four seconds.",
              "Die Gabelzinken fahren unter die Querbretter, nehmen die Palette auf und heben sie mit dem verzurrten Ofen in vier Sekunden um 0,25 m.")),
    "heat-up": (("Lighting and heat-up", "Anfeuern und Aufheizen"),
                ("The reinstalled stove is lit: kindling burns for two minutes, the logs catch and the fire rises to the nominal 6 kW within a quarter of an hour; the flue gas grows with the fire and the plume over the top plate follows as the castings warm through.",
                 "Der wieder aufgestellte Ofen wird angefeuert: Anzündholz brennt zwei Minuten, die Scheite fangen Feuer und das Feuer steigt in einer Viertelstunde auf die Nennleistung von 6 kW; das Abgas wächst mit dem Feuer, und die Konvektionsfahne über der Deckplatte folgt, während die Gussteile durchwärmen.")),
}

DECISIONS = {
    50: {
        "silhouette": ("The stove as a turned casting on four paw feet: base skirt, ash pit with its belt ring, fire chamber, upper body with belt ring and flaring cornice, top plate with lid and knob, flue collar at the rear; on the front the two curved doors with hinges and latches. It stands on its hearth plate on an EPAL pallet under two straps that run as steep triangles from the deck ends over the top plate; the mitred elbow stands on the deck in front of it.",
                       "Der Ofen als gedrehtes Gussstück auf vier Tatzenfüßen: Sockel, Aschenraum mit Gurtring, Feuerraum, Oberteil mit Gurtring und ausladendem Gesims, Deckplatte mit Deckel und Knauf, Rauchrohrstutzen hinten; vorn die zwei gewölbten Türen mit Bändern und Riegeln. Er steht auf seinem Ofenblech auf einer EPAL-Palette unter zwei Gurten, die als steile Dreiecke von den Deckenden über die Deckplatte laufen; der Segmentbogen steht davor auf dem Deck."),
        "retained": ("Body 360 mm, ash pit 380 mm, belt rings 10 to 12 mm proud, top plate 420 x 12 mm, lid 160 mm, collar 118 mm, fire door 196 x 260 mm and ash door 172 x 130 mm standing 12 mm proud, the 72 mm draught rosette, the crust of furnace cement round the collar, the four-piece elbow of 124 mm, the hearth plate 1000 x 800 x 2 mm with its bead and scorch, every board and block of the pallet, the 2 mm webbing, ratchets and claw hooks.",
                     "Körper 360 mm, Aschenraum 380 mm, Gurtringe 10 bis 12 mm vorstehend, Deckplatte 420 x 12 mm, Deckel 160 mm, Stutzen 118 mm, Feuertür 196 x 260 mm und Aschentür 172 x 130 mm mit 12 mm Vorsprung, die 72-mm-Luftrosette, die Ofenkittkruste um den Stutzen, der vierteilige Bogen mit 124 mm, das Ofenblech 1000 x 800 x 2 mm mit Sicke und Brandfleck, jedes Brett und jeder Klotz der Palette, das 2-mm-Gurtband, Ratschen und Krallenhaken."),
        "merged": ("Feet, floor, skirt and ash shell share the region ash pit; upper shell, top plate, lid and knob the region upper body; both doors with their fittings the region doors.",
                   "Füße, Boden, Sockel und Aschenraummantel teilen sich die Region Aschenraum; Oberteil, Deckplatte, Deckel und Knauf die Region Oberteil; beide Türen mit ihren Beschlägen die Region Türen."),
        "omitted": ("Grate, lining, baffle and ash pan lie inside the closed body and are not drawn; hinge pins under 15 mm, the screws of the cornice and the stitching of the webbing.",
                    "Rost, Auskleidung, Umlenkplatte und Aschekasten liegen im geschlossenen Körper und werden nicht gezeichnet; Bandstifte unter 15 mm, die Schrauben des Gesimses und die Nähte des Gurtbands."),
        "thinElements": ("The 2 mm webbing and the 2 mm hearth plate are filled bands at their true thickness; ring edges, door panels, rosette ports, lid ring and elbow seams are 0.18 mm detail lines; rust blooms and runs, the bright rubbed edges of fire door, ash door and lid (light filled patches), the scorch on the plate, board checks and nail rows 0.1 mm texture.",
                         "Das 2-mm-Gurtband und das 2-mm-Ofenblech sind gefüllte Bänder in wahrer Dicke; Ringkanten, Türfelder, Rosettenschlitze, Deckelring und Bogennähte sind 0,18-mm-Detaillinien; Rostblüten und -läufer, die blank geriebenen Kanten von Feuertür, Aschentür und Deckel (helle gefüllte Flecken), der Brandfleck auf dem Blech, Brettrisse und Nagelreihen 0,1-mm-Textur."),
        "hatching": ("No hatch: no view is a section.", "Keine Schraffur: keine Ansicht ist ein Schnitt."),
        "styles": ("Outline 0.35 mm, details 0.18 mm, texture 0.1 mm; the rusted body dark grey with the fire chamber a shade lighter where the heat bleached it, doors and collar near black with bright rubbed edges, the hearth plate mid grey, timber light, the replaced deck board lighter still, webbing mid grey.",
                   "Kontur 0,35 mm, Details 0,18 mm, Textur 0,1 mm; der rostige Körper dunkelgrau, der Feuerraum dort eine Spur heller, wo die Hitze ihn ausgebleicht hat, Türen und Stutzen fast schwarz mit blank geriebenen Kanten, das Ofenblech mittelgrau, Holz hell, das ersetzte Deckbrett noch heller, Gurtband mittelgrau."),
        "overlays": ("Fire chamber, upper body, ash pit, doors, collar and elbow are separate regions, so the hot belly, the cooler base and the flue read apart in the thermal view; hearth plate, pallet and straps stay passive.",
                     "Feuerraum, Oberteil, Aschenraum, Türen, Stutzen und Bogen sind getrennte Regionen, so lesen sich der heiße Bauch, der kühlere Sockel und das Rauchrohr in der thermischen Ansicht getrennt; Ofenblech, Palette und Gurte bleiben passiv."),
    },
    100: {
        "silhouette": ("The same stove with a plainer profile: tapered feet, the ash pit as one plinth with its belt, fire chamber, upper body with a square belt and a straight cornice, top plate, knob and collar; doors and latches; the pallet as three comb runners under stringers and deck boards; straps and a three-piece elbow.",
                       "Derselbe Ofen mit schlichterem Profil: konische Füße, der Aschenraum als ein Sockel mit Gurt, Feuerraum, Oberteil mit kantigem Gurt und geradem Gesims, Deckplatte, Knauf und Stutzen; Türen und Riegel; die Palette als drei Kammkufen unter Quer- und Deckbrettern; Gurte und ein dreiteiliger Bogen."),
        "retained": ("All diameters and heights, doors 16 mm proud, the 15 mm top plate, the 2 mm hearth plate, the fork openings of the pallet, the strap triangles and their ratchets.",
                     "Alle Durchmesser und Höhen, Türen mit 16 mm Vorsprung, die 15-mm-Deckplatte, das 2-mm-Ofenblech, die Gabelöffnungen der Palette, die Gurtdreiecke und ihre Ratschen."),
        "merged": ("Floor, skirt and ash shell are one plinth; each bottom board and its three blocks one runner; the lid lies in the top plate and is a circle in the plan.",
                   "Boden, Sockel und Aschenraummantel sind ein Sockel; jedes Bodenbrett und seine drei Klötze eine Kufe; der Deckel liegt in der Deckplatte und ist im Grundriss ein Kreis."),
        "omitted": ("Hinges, rosette boss, cement crust, claw hooks and all texture are below the 15 mm feature.", "Bänder, Rosettennabe, Kittkruste, Krallenhaken und jede Textur liegen unter dem 15-mm-Merkmal."),
        "thinElements": ("Webbing at its true 2 mm as a filled band; ring edges, the fire door panel, the rosette and the elbow seams as 0.13 mm lines.", "Gurtband in wahren 2 mm als gefülltes Band; Ringkanten, das Feuertürfeld, die Rosette und die Bogennähte als 0,13-mm-Linien."),
        "hatching": ("No hatch.", "Keine Schraffur."),
        "styles": ("Outline 0.25 mm, detail 0.13 mm; tones as at 1:50.", "Kontur 0,25 mm, Detail 0,13 mm; Tonwerte wie bei 1:50."),
        "overlays": ("Regions as at 1:50.", "Regionen wie bei 1:50."),
    },
    200: {
        "silhouette": ("A column stove on a pallet: four round feet, plinth, fire chamber, upper body whose cornice and top plate are one flare, the collar as a stub, the doors as two dark blocks on the front; the pallet a deck on nine feet, the straps as two steep triangles, the elbow an L with a single mitre.",
                       "Ein Säulenofen auf einer Palette: vier runde Füße, Sockel, Feuerraum, Oberteil, dessen Gesims und Deckplatte eine Ausladung sind, der Stutzen als Stumpf, die Türen als zwei dunkle Blöcke an der Front; die Palette ein Deck auf neun Füßen, die Gurte als zwei steile Dreiecke, der Bogen ein L mit einer Gehrung."),
        "retained": ("Height 1.10 m, body 360 mm, plinth 380 to 430 mm, top 420 mm, door sizes, pallet 1200 x 800 x 144 mm with its openings.", "Höhe 1,10 m, Körper 360 mm, Sockel 380 bis 430 mm, Deckplatte 420 mm, Türgrößen, Palette 1200 x 800 x 144 mm mit ihren Öffnungen."),
        "merged": ("Cornice and top plate; the strap halves over the top plate, a 2 mm film that cannot print, are left to the plate; deck boards and stringers into a 44 mm deck; bottom boards into the feet; the stove is modelled solid.", "Gesims und Deckplatte; die Gurthälften über der Deckplatte, ein 2-mm-Film, der nicht druckt, gehen in der Platte auf; Deck- und Querbretter zu einem 44-mm-Deck; Bodenbretter in die Füße; der Ofen ist voll modelliert."),
        "omitted": ("Lid knob, latches, ratchets and every detail below 30 mm; the lid is a circle in the plan.", "Deckelknauf, Riegel, Ratschen und jedes Detail unter 30 mm; der Deckel ist im Grundriss ein Kreis."),
        "thinElements": ("Widened for print: the hearth plate is 8 mm thick instead of 2 mm and the feet start on it; the four strap runs are 8 mm thick instead of 2 mm and their ends at the deck are 30 mm blocks that take the claw hooks in, so that band and 0.18 mm outline together stay above 0.2 mm on paper down to 1:350. The doors are 30 mm blocks standing their true 12 mm proud; the ash door is drawn 120 mm high so that no sliver of it shows over the elbow in the front view.", "Für den Druck verbreitert: das Ofenblech ist 8 mm statt 2 mm dick, und die Füße beginnen auf ihm; die vier Gurttrume sind 8 mm statt 2 mm dick und ihre Enden am Deck 30-mm-Blöcke, die die Krallenhaken aufnehmen, damit Band und 0,18-mm-Kontur zusammen bis 1:350 über 0,2 mm auf dem Papier bleiben. Die Türen sind 30-mm-Blöcke mit ihrem wahren Vorsprung von 12 mm; die Aschentür ist 120 mm hoch gezeichnet, damit in der Vorderansicht kein Splitter von ihr über dem Bogen stehen bleibt."),
        "hatching": ("No hatch.", "Keine Schraffur."),
        "styles": ("Outline 0.18 mm, one 0.1 mm line for the upper belt.", "Kontur 0,18 mm, eine 0,1-mm-Linie für den oberen Gurt."),
        "overlays": ("Regions as at 1:50.", "Regionen wie bei 1:50."),
    },
    500: {
        "silhouette": ("A dark upright cylinder with a wider foot and a wider cap on a flat block under the tent of its two straps: stove strapped on pallet, with the collar as a short stub, the two doors as blocks on the front and the elbow as a small L before it.",
                       "Ein dunkler stehender Zylinder mit breiterem Fuß und breiterer Kappe auf einem flachen Block unter dem Zelt seiner zwei Gurte: Ofen auf Palette verzurrt, mit dem Stutzen als kurzem Stumpf, den zwei Türen als Blöcken an der Front und dem Bogen als kleinem L davor."),
        "retained": ("Height 1.10 m on the 144 mm pallet, body 360 mm, foot drum 430 mm, cap 420 mm, the pallet rectangle 1200 x 800 mm.", "Höhe 1,10 m auf der 144-mm-Palette, Körper 360 mm, Fußtrommel 430 mm, Kappe 420 mm, das Palettenrechteck 1200 x 800 mm."),
        "merged": ("Feet, skirt and ash pit are one drum; cornice and top plate one 80 mm block; the pallet one block.", "Füße, Sockel und Aschenraum sind eine Trommel; Gesims und Deckplatte ein 80-mm-Block; die Palette ein Block."),
        "omitted": ("The strap halves over the top plate, ratchets and hooks; belts, lid, latches and all lines.", "Die Gurthälften über der Deckplatte, Ratschen und Haken; Gurtringe, Deckel, Riegel und alle Linien."),
        "thinElements": ("Widened for print: the hearth plate is a 75 mm slab instead of a 2 mm sheet and takes the foot zone in, so foot drum and elbow begin on it, and foot drum and fire chamber are drawn as one stepped shape, because the 257 mm of the drum over the slab are no feature of their own at 1:1000; the four strap legs are bars 75 mm wide and about 80 mm thick instead of 50 x 2 mm, set 25 mm outwards so that 210 mm of the front stay open between them, and keep the strap triangles of the stored silhouette; the collar from 60 to 75 mm height, the foot drum fills the gaps between the feet, the doors are 75 mm blocks standing 15 mm proud, the elbow is two crossing 124 mm tubes (0.25 mm on paper).",
                         "Für den Druck verbreitert: das Ofenblech ist eine 75-mm-Platte statt eines 2-mm-Blechs und nimmt die Fußzone auf, Fußtrommel und Bogen beginnen also auf ihr, und Fußtrommel und Feuerraum sind als eine gestufte Form gezeichnet, weil die 257 mm der Trommel über der Platte bei 1:1000 kein eigenes Merkmal sind; die vier Gurttrume sind Stäbe von 75 mm Breite und etwa 80 mm Dicke statt 50 x 2 mm, um 25 mm nach außen gesetzt, damit 210 mm der Front zwischen ihnen frei bleiben, und erhalten die Gurtdreiecke der Lagersilhouette; der Stutzen von 60 auf 75 mm Höhe, die Fußtrommel füllt die Lücken zwischen den Füßen, die Türen sind 75-mm-Blöcke mit 15 mm Vorsprung, der Bogen sind zwei sich kreuzende 124-mm-Rohre (0,25 mm auf dem Papier)."),
        "hatching": ("No hatch.", "Keine Schraffur."),
        "styles": ("Outline 0.13 mm; stove dark, pallet light.", "Kontur 0,13 mm; Ofen dunkel, Palette hell."),
        "overlays": ("Regions as at 1:50; the one stepped shape of foot drum and fire chamber carries the regions ash pit and fire chamber.", "Regionen wie bei 1:50; die eine gestufte Form aus Fußtrommel und Feuerraum trägt die Regionen Aschenraum und Feuerraum."),
    },
}

VOLUME_DECISIONS = {
    50: [("The 1:50 body is the stove as cast and found: four turned paw feet, a 12 mm ash-pit floor inside the base skirt, three shells of 8 mm wall (ash pit with its belt ring, fire chamber, upper body with belt ring and cornice) closed by the 12 mm top plate, so the inside is a sealed cavity; the lid with its knob, the collar as a 7 mm tube with the crust of old furnace cement at its foot, the fire door and the ash door as curved plates 12 mm proud with two hinges, one hinge, a bright replacement bolt as latch, the cast latch of the ash door and the draught rosette with its boss. The elbow is a four-piece mitred tube of 124 mm modelled closed (in service its bore carries flue gas, not room air). The pallet has its 3 bottom boards, 9 blocks, 3 stringers and 5 deck boards; each strap is two 2 mm legs, each a short end at the claw hook and a long run (declared slender), and two halves over the top (declared sheets) with a ratchet on the front leg and a claw hook at each end. The hearth plate is a 2 mm sheet of 1.0 x 0.8 m (declared sheet) between deck and feet.",
          "Der 1:50-Körper ist der Ofen wie gegossen und vorgefunden: vier gedrehte Tatzenfüße, ein 12-mm-Aschenraumboden im Sockel, drei Mäntel mit 8 mm Wand (Aschenraum mit Gurtring, Feuerraum, Oberteil mit Gurtring und Gesims), von der 12-mm-Deckplatte verschlossen, das Innere ist also ein dichter Hohlraum; der Deckel mit Knauf, der Stutzen als 7-mm-Rohr mit der Kruste alten Ofenkitts an seinem Fuß, Feuertür und Aschentür als gewölbte Platten mit 12 mm Vorsprung, mit zwei Bändern, einem Band, einer blanken Ersatzschraube als Riegel, dem gegossenen Riegel der Aschentür und der Luftrosette mit Nabe. Der Bogen ist ein vierteiliges Segmentrohr mit 124 mm, geschlossen modelliert (im Betrieb führt seine Bohrung Abgas, keine Raumluft). Die Palette hat ihre 3 Bodenbretter, 9 Klötze, 3 Querbretter und 5 Deckbretter; jeder Gurt besteht aus zwei 2-mm-Trumen, jedes ein kurzes Ende am Krallenhaken und ein langes Trum (als schlank deklariert), und zwei Hälften über der Deckplatte (als Blech deklariert) mit einer Ratsche am vorderen Trum und einem Krallenhaken an jedem Ende. Das Ofenblech ist ein 2-mm-Blech von 1,0 x 0,8 m (als Blech deklariert) zwischen Deck und Füßen."),
         ("Thermal: every body solid is the surface of its region; the fire chamber is two nested shells, the 25 mm fireclay lining inside the 8 mm casting; a disc inside the end of the elbow marks the flue gas and a disc in the top plate the plume. Structure: the poses name the supports (runner, fork and foot anchors), so no solid is a support; blocks, feet, ratchets and hooks are joints, all boards, castings, elbow and webbing are members of their bones, and a marker sits at each centre of mass.",
          "Thermik: jeder Körper ist die Oberfläche seiner Region; der Feuerraum besteht aus zwei geschachtelten Schalen, der 25-mm-Schamotteauskleidung im 8-mm-Guss; eine Scheibe im Ende des Bogens markiert das Abgas und eine Scheibe in der Deckplatte die Konvektionsfahne. Tragwerk: die Posen nennen die Auflager (Kufen-, Gabel- und Fußanker), kein Körper ist also ein Auflager; Klötze, Füße, Ratschen und Haken sind Knoten, alle Bretter, Gussteile, Bogen und Gurtband sind Stabglieder ihrer Knochen, und in jedem Schwerpunkt sitzt eine Marke.")],
    100: [("At 1:100 (15 mm feature) the stove is drawn anew: feet with one taper, the ash pit as one solid plinth with a square belt, fire chamber and upper body as shells of 16 mm wall under a 15 mm top plate, a 32 mm knob for the lid, the collar, doors 20 mm thick standing 16 mm proud and two latches; the elbow has three pieces; each bottom board with its blocks is one comb runner; the straps keep their 2 mm and a 36 mm ratchet, the hearth plate its 2 mm.",
           "Bei 1:100 (15-mm-Merkmal) ist der Ofen neu gezeichnet: Füße mit einer Verjüngung, der Aschenraum als ein voller Sockel mit kantigem Gurt, Feuerraum und Oberteil als Mäntel mit 16 mm Wand unter einer 15-mm-Deckplatte, ein 32-mm-Knauf für den Deckel, der Stutzen, 20 mm dicke Türen mit 16 mm Vorsprung und zwei Riegel; der Bogen hat drei Teile; jedes Bodenbrett mit seinen Klötzen ist eine Kammkufe; die Gurte behalten ihre 2 mm und eine 36-mm-Ratsche, das Ofenblech seine 2 mm."),
          ("Thermal and structure lists reference these solids; the lining is not modelled apart at this scale.", "Thermik- und Tragwerksliste verweisen auf diese Körper; die Auskleidung wird bei diesem Maßstab nicht gesondert modelliert.")],
    200: [("At 1:200 (30 mm feature) the stove is three solid turned masses on four 60 mm feet, with the cornice and top plate as one flare, the collar a solid stub and the doors 30 mm blocks standing 12 mm proud; the elbow is two tubes meeting in one mitre; the pallet is a 44 mm deck on nine 100 mm feet; each strap is its two legs, a 30 mm end block at the deck and a run of 50 x 8 mm declared slender, without the halves over the top plate; the hearth plate is 8 mm thick as a declared sheet, feet and elbow begin on it.",
           "Bei 1:200 (30-mm-Merkmal) besteht der Ofen aus drei vollen gedrehten Massen auf vier 60-mm-Füßen, Gesims und Deckplatte als eine Ausladung, der Stutzen ein voller Stumpf und die Türen 30-mm-Blöcke mit 12 mm Vorsprung; der Bogen sind zwei Rohre mit einer Gehrung; die Palette ist ein 44-mm-Deck auf neun 100-mm-Füßen; jeder Gurt besteht aus seinen zwei Trumen, einem 30-mm-Endblock am Deck und einem Trum 50 x 8 mm, als schlank deklariert, ohne die Hälften über der Deckplatte; das Ofenblech ist 8 mm dick als deklariertes Blech, Füße und Bogen beginnen auf ihm."),
          ("Thermal and structure lists reference these solids.", "Thermik- und Tragwerksliste verweisen auf diese Körper.")],
    500: [("At 1:500 (75 mm feature) the stove is a 430 mm foot drum on the plate slab, the fire chamber, an upper body with an 80 mm cap block, a collar stub widened to 75 mm and two door blocks 75 mm thick; the elbow is an upright and a lying 124 mm tube that cross; the pallet is one block, the hearth plate a 75 mm slab on it that takes the foot zone in, and the four strap legs are bars of 75 x 80 mm, each an end at the deck and a run to the cap.",
           "Bei 1:500 (75-mm-Merkmal) ist der Ofen eine 430-mm-Fußtrommel auf der Blechplatte, der Feuerraum, ein Oberteil mit 80-mm-Kappenblock, ein auf 75 mm verbreiterter Stutzenstumpf und zwei 75 mm dicke Türblöcke; der Bogen sind ein stehendes und ein liegendes 124-mm-Rohr, die sich kreuzen; die Palette ist ein Block, das Ofenblech eine 75-mm-Platte darauf, die die Fußzone aufnimmt, und die vier Gurttrume sind Stäbe von 75 x 80 mm, jedes ein Ende am Deck und ein Trum bis zur Kappe."),
          ("Thermal and structure lists reference these solids.", "Thermik- und Tragwerksliste verweisen auf diese Körper.")],
}
