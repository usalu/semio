SUMMARY = T(
    "Four-way chilled-water ceiling cassette of the 840 mm class as a reuse dealer stores it: the galvanised chassis 840 x 840 x 290 mm drained and upside down on a foam sheet on a EUR pallet, the two copper coil stubs cut and crimped flat, the yellowed 950 mm grille panel laid face up on two foam strips beside it. Reinstalled it hangs on four threaded rods in a ceiling and cools with four air jets whose louvres swing.",
    "Vierseitig ausblasende Kaltwasser-Deckenkassette der 840-mm-Klasse, wie ein Bauteilhändler sie lagert: das verzinkte Gehäuse 840 x 840 x 290 mm entleert und kopfüber auf einer Schaumstoffplatte auf einer Europalette, die zwei kupfernen Registerstutzen abgetrennt und flach verpresst, die vergilbte 950-mm-Blende mit der Sichtseite nach oben auf zwei Schaumstoffstreifen daneben. Wieder eingebaut hängt sie an vier Gewindestangen in einer Decke und kühlt mit vier Luftstrahlen, deren Lamellen schwenken.",
)
TAGS = ["component", "reclaimed", "used", "hvac", "cooling", "ventilation", "fan-coil", "ceiling-cassette", "cooling-coil", "hydronic", "chilled-water", "condensate-pump", "louvre", "grille", "air-jet", "ceiling", "galvanised-steel", "copper", "abs", "foam", "pallet"]
NEW_TAGS = {
    "fan-coil": T("fan coil", "Klimakonvektor"),
    "ceiling-cassette": T("ceiling cassette", "Deckenkassette"),
    "chilled-water": T("chilled water", "Kaltwasser"),
    "condensate-pump": T("condensate pump", "Kondensatpumpe"),
}

PROVENANCE = {
    "author": "Semio staffage realistic author of row 62, used and reclaimed completion",
    "method": "handcrafted",
    "created": "2026-12-24",
    "references": [
        {"id": "cassette-class-data", "citation": "Class data of four-way chilled-water cassette fan coils of the 840 mm body with a 950 mm panel, as public catalogues of several makers list them (seen as web search result extracts on 2026-12-24, the catalogues themselves were not opened): body 840 x 840 mm and 230 to 300 mm high, panel 950 x 950 x 45 to 46 mm of about 6 kg, body 25 to 30 kg, water connections Rc 3/4, 1400 to 1900 m3/h at the top speed of the largest sizes. Cooling duty, air flow of this size, water content, fan power and every dimension of an inner part are authored estimates of this class."},
        {"id": "en-1397", "citation": "EN 1397:2021 Heat exchangers, hydronic room fan coil units, test procedures for establishing the performance (rating point cooling: water 7/12 degC, air 27 degC dry bulb and 19 degC wet bulb)."},
        {"id": "en-13698-1", "citation": "EN 13698-1:2003 Pallet production specification, Part 1: Construction specification for 800 mm x 1200 mm flat wooden pallets (1200 x 800 x 144 mm, deck boards 22 mm, blocks 78 mm, bottom boards 22 mm)."},
        {"id": "en-1057", "citation": "EN 1057:2006+A1:2010 Copper and copper alloys, seamless round copper tubes for water and gas in sanitary and heating applications (22 x 1 mm)."},
        {"id": "en-iso-10456", "citation": "EN ISO 10456:2007 Building materials and products, hygrothermal properties, tabulated design values (softwood, expanded polystyrene, polyethylene foam, steel, copper, PVC)."},
        {"id": "incropera-2011", "citation": "Incropera, F. P., DeWitt, D. P., Bergman, T. L., Lavine, A. S. (2011). Fundamentals of Heat and Mass Transfer, 7th ed., Wiley. Appendix A (thermophysical properties and emissivities of metals, galvanised sheet, polymers and paints)."},
        {"id": "recknagel-2019", "citation": "Recknagel, H., Sprenger, E., Albers, K.-J. (eds.) (2019). Taschenbuch für Heizung + Klimatechnik, 79th ed., ITM InnoTech Medien. Sections on fan coil units and ceiling cassettes: air-side heat balance, sensible share, supply temperatures, Coanda throw along the ceiling."},
    ],
    "notes": T(
        "A typical cassette of its class, not one product; nothing is measured and no document was opened beyond search result extracts. Standards and literature are cited from general knowledge; the documents were not opened for this model. Dismantled state: drained, the coil stubs cut 70 mm beside the casing and crimped flat, the drain stub open, the panel unclipped and yellowed, lime stains in the pan and a dust line under it. Air-side balance: 0.333 m3/s x 1.2 kg/m3 x 1005 J/kgK x 11.5 K = 4.6 kW sensible of 6.0 kW total at 7/12 degC; the nameplate of the asset is the 90 W of the fan motor, the coil is fed from a chiller elsewhere.",
        "Eine typische Kassette ihrer Klasse, kein einzelnes Produkt; nichts ist gemessen und außer Auszügen von Suchergebnissen wurde kein Dokument geöffnet. Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet. Ausbauzustand: entleert, die Registerstutzen 70 mm neben dem Gehäuse abgetrennt und flach verpresst, der Ablaufstutzen offen, die Blende ausgeclipst und vergilbt, Kalkspuren in der Wanne und ein Staubrand darunter. Luftseitige Bilanz: 0,333 m3/s x 1,2 kg/m3 x 1005 J/kgK x 11,5 K = 4,6 kW sensibel von 6,0 kW gesamt bei 7/12 °C; das Typenschild des Assets sind die 90 W des Ventilatormotors, das Register wird von einem Kaltwassersatz anderswo gespeist.",
    ),
}


def mat(mid, en, de, eps, alpha, rho, k, c, ref="incropera-2011", src="literature", **extra):
    """🧪 One material row."""
    m = {"id": mid, "title": T(en, de), "emissivity": eps, "solarAbsorptivity": alpha, "densityKgM3": rho, "conductivityWmK": k, "specificHeatJKgK": c}
    m.update(extra)
    m.update(source=src, reference=ref)
    return m


MATERIALS = [
    mat("softwood", "Grey weathered pallet softwood", "Grau verwittertes Palettenholz", 0.9, 0.65, 520, 0.13, 1600, "en-iso-10456", elasticModulusPa=10000000000, strengthPa=18000000),
    mat("pe-foam", "White polyethylene packing foam", "Weißer Polyethylen-Verpackungsschaum", 0.9, 0.3, 30, 0.04, 2300, "en-iso-10456"),
    mat("galvanised-steel", "Galvanised sheet steel 0.8 mm, zinc dulled by twenty years in a ceiling void", "Verzinktes Stahlblech 0,8 mm, Zink nach zwanzig Jahren im Deckenhohlraum matt", 0.28, 0.65, 7850, 50, 460, elasticModulusPa=210000000000, strengthPa=140000000),
    mat("eps", "Expanded polystyrene drain pan with a grey plastic skin and lime stains", "Kondensatwanne aus expandiertem Polystyrol mit grauer Kunststoffhaut und Kalkspuren", 0.9, 0.45, 30, 0.035, 1450, "en-iso-10456"),
    mat("abs-black", "Black ABS and polypropylene of fan wheel, bellmouth and pump", "Schwarzes ABS und Polypropylen von Lüfterrad, Einlaufdüse und Pumpe", 0.93, 0.92, 1050, 0.2, 1400),
    mat("elastomer-foam", "Black elastomeric foam sleeve on the coil stubs", "Schwarzer Elastomerschaum-Schlauch auf den Registerstutzen", 0.93, 0.9, 60, 0.036, 1500, "en-iso-10456"),
    mat("copper", "Copper tube 22 x 1 mm, tarnished brown, crimped flat at the cut", "Kupferrohr 22 x 1 mm, braun angelaufen, am Schnitt flach verpresst", 0.6, 0.65, 8900, 380, 385, "en-1057", elasticModulusPa=120000000000, strengthPa=220000000),
    mat("pvc", "Grey PVC drain stub", "Grauer PVC-Ablaufstutzen", 0.91, 0.6, 1390, 0.17, 900, "en-iso-10456"),
    mat("painted-steel", "Grey powder-coated sheet steel of the control box", "Grau pulverbeschichtetes Stahlblech des Schaltkastens", 0.9, 0.6, 7850, 50, 460),
    mat("abs-yellowed", "ABS of the panel, once white, yellowed by light and nicotine", "ABS der Blende, einst weiß, von Licht und Nikotin vergilbt", 0.92, 0.45, 1050, 0.2, 1400, src="authored-estimate", elasticModulusPa=2200000000, strengthPa=40000000),
    mat("aluminium-label", "Aluminium type plate, print faded", "Typenschild aus Aluminium, Aufdruck verblasst", 0.2, 0.4, 2700, 200, 900),
    mat("aluminium-fin", "Dusty aluminium fins on copper tubes", "Verstaubte Aluminiumlamellen auf Kupferrohren", 0.3, 0.5, 2700, 200, 900, src="authored-estimate"),
]

PALLET_M3 = 1.2 * 0.022 * 0.345 + 3 * 0.145 * 0.345 * 0.078 + 3 * 0.145 * 0.022 * 0.8 + 1.2 * 0.022 * 0.635
FOAM_KG = 0.88 * 0.8 * FOAM_T * 30
M = {"pallet": PALLET_M3 * 520 + FOAM_KG, "strips": 2 * STRIP_S * STRIP_S * 2 * P_HALF * 30, "unit": 24.0, "fan": 3.0, "panel": 3.9, "grille": 1.3, "louvre": 0.2, "rod": 0.2}
M_TOTAL = sum(M.values()) + 3 * M["louvre"] + 3 * M["rod"]
WATER_L = 1.8
COM = {"unit": (0.0, U_BOT + 0.135), "pallet": (0.0, 0.088), "panel": (P_CX, (P_Y0 + P_Y1) / 2)}
MASS_MATERIAL = {"unit": "galvanised-steel", "pallet": "softwood", "panel": "abs-yellowed"}


def region(rid, en, de, kind, model, material, area, geometry, cap, length, src="authored-estimate", ref="cassette-class-data", **extra):
    """🌡 One thermal region indoors (no sky)."""
    d = {"id": rid, "title": T(en, de), "kind": kind, "model": model, "material": material, "areaM2": area, "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": 0, "layers": [], "heatCapacityJM2K": cap, "source": src, "reference": ref}
    d.update(extra)
    return d


def layer(lid, en, de, kind, material, t, r, cap, ref="en-iso-10456"):
    """🥞 One layer of a layered region."""
    return {"id": lid, "title": T(en, de), "kind": kind, "material": material, "thicknessM": t, "resistanceM2KW": r, "heatCapacityJM2K": cap, "source": "literature", "reference": ref}


JET_DEG = (0, 0, 0, 0)
ROWS = [{"v": 0.5, "supplyTempC": 10, "returnTempC": 14}, {"v": 1, "supplyTempC": 7, "returnTempC": 12}]
JET_M3S = 0.0833
JET_DT = -11.5
AREAS = {"pallet": 3.14, "foam": 1.9, "casing": 2.84, "drain-pan": 1.43, "coil": 9.0, "condensate-pump": 0.04, "fan": 0.7, "connections": 0.017, "panel": 2.05, "louvres": 0.28}
INSIDE = T("Inside the casing; shown as its own solid in the thermal list.", "Im Gehäuse; in der Thermikliste als eigener Körper gezeigt.")
THERMAL = {
    "environment": {"airTempC": 26, "meanRadiantTempC": 26, "skyTempC": 26, "groundTempC": 24, "relativeHumidity": 0.5, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 0.3, "pressurePa": 101325},
    "passengers": [],
    "minimumAirPassageM": SLOT_W,
    "operating": [
        {"id": "cooling", "title": T("Chilled water through the coil", "Kaltwasser durch das Register"), "levels": [{"v": 0, "title": T("Valve shut or drained", "Ventil zu oder entleert")}, {"v": 0.5, "title": T("Part load, flow 10 degC, return 14 degC (mean 12 degC)", "Teillast, Vorlauf 10 °C, Rücklauf 14 °C (Mittel 12 °C)")}, {"v": 1, "title": T("Rated, flow 7 degC, return 12 degC, 6.0 kW", "Nennlast, Vorlauf 7 °C, Rücklauf 12 °C, 6,0 kW")}]},
        {"id": "fan", "title": T("Fan speed", "Ventilatordrehzahl"), "levels": [{"v": 0, "title": T("Stopped", "Stillstand")}, {"v": 0.6, "title": T("Low step, 720 m3/h", "Kleine Stufe, 720 m3/h")}, {"v": 1, "title": T("High step, 1200 m3/h", "Große Stufe, 1200 m3/h")}]},
    ],
    "regions": [
        region("pallet", "EUR pallet", "Europalette", "surface", "passive", "softwood", AREAS["pallet"], "horizontal-plate-up", 18300, 0.8, src="literature", ref="en-iso-10456"),
        region("foam", "Foam sheet and foam strips", "Schaumstoffplatte und Schaumstoffstreifen", "surface", "passive", "pe-foam", AREAS["foam"], "horizontal-plate-up", 2070, 0.8, src="literature", ref="en-iso-10456"),
        region("casing", "Galvanised casing with lugs and control box", "Verzinktes Gehäuse mit Laschen und Schaltkasten", "surface", "passive", "galvanised-steel", AREAS["casing"], "vertical-plate", 3320, 0.29),
        region("drain-pan", "Polystyrene drain pan with bellmouth and drain stub", "Polystyrol-Kondensatwanne mit Einlaufdüse und Ablaufstutzen", "surface", "passive", "eps", AREAS["drain-pan"], "horizontal-plate-down", 2600, 0.84),
        region("coil", "Two-row copper-aluminium coil bent round the fan", "Zweireihiges Kupfer-Aluminium-Register, um den Ventilator gebogen", "heater", "hydronic", "aluminium-fin", AREAS["coil"], "vertical-plate", 700, 0.045, areaBasis="exchange",
               hydronic={"key": "cooling", "rows": ROWS, "flowPosition": 0.5, "filmM2KW": 0.02}, ratedPowerW=0, ratedPowerBasis="passive", hidden=INSIDE),
        region("condensate-pump", "Condensate pump with float switch", "Kondensatpumpe mit Schwimmerschalter", "engine", "operating", "abs-black", AREAS["condensate-pump"], "vertical-plate", 4000, 0.08, operating={"key": "cooling", "heatW": 6}, hidden=INSIDE),
        region("fan", "External-rotor motor and turbo fan wheel", "Außenläufermotor und Turbolüfterrad", "engine", "operating", "abs-black", AREAS["fan"], "cylinder", 5000, 0.42, operating={"key": "fan", "heatW": 90}, ratedPowerW=90, ratedPowerBasis="electrical-input", hidden=T("Inside the casing behind the bellmouth; seen only in plan through the open mouth of the pan.", "Im Gehäuse hinter der Einlaufdüse; nur im Grundriss durch den offenen Mund der Wanne zu sehen.")),
        region("connections", "Flow and return stubs with their foam sleeves", "Vor- und Rücklaufstutzen mit ihren Schaumschläuchen", "heater", "hydronic", "copper", AREAS["connections"], "cylinder", 3430, 0.022, src="literature", ref="en-1057",
               hydronic={"key": "cooling", "rows": ROWS, "flowPosition": 0.5, "filmM2KW": 0.002}),
        region("panel", "Yellowed grille panel with intake grille and filter", "Vergilbte Blende mit Ansauggitter und Filter", "surface", "passive", "abs-yellowed", AREAS["panel"], "horizontal-plate-down", 3700, 0.95),
        region("louvres", "Four outlet louvres in the cold jets", "Vier Ausblaslamellen in den kalten Strahlen", "surface", "passive", "abs-yellowed", AREAS["louvres"], "horizontal-plate-down", 3700, 0.06),
    ],
    "emitters": [
        {"id": f"jet-{name}", "kind": "fan", "title": T(f"Cold air jet from the {name} slot", f"Kalter Luftstrahl aus dem {de} Schlitz"), "anchor": f"jet-{name}", "directionDeg": deg, "diameterM": 0.2, "operatingKey": "fan", "volumeFlowM3S": JET_M3S, "temperatureRiseK": JET_DT,
         "source": "authored-estimate", "reference": "recknagel-2019"}
        for name, de, deg in (("front", "vorderen", JET_DEG[0]), ("left", "linken", JET_DEG[1]), ("rear", "hinteren", JET_DEG[2]), ("right", "rechten", JET_DEG[3]))
    ],
    "assumptions": [
        T("Reference case: a room in summer at 26 degC air and surfaces, 50 % relative humidity, no sun; the dealer's hall and the place of reuse are the same case.", "Referenzfall: ein Raum im Sommer mit 26 °C Luft und Oberflächen, 50 % relativer Feuchte, ohne Sonne; die Halle des Händlers und der Ort der Wiederverwendung sind derselbe Fall."),
        T("Stored and lifted the cassette is drained and cold: every surface follows the room. Reinstalled the coil is a hydronic exchange surface of about 9 m2 of fins with a flow of 7 degC and a return of 12 degC at rated duty and 10/14 degC at part load (coil and stubs stand at mid-flow, so their water is 9.5 and 12 degC); 4.6 kW sensible leave with 1200 m3/h cooled by 11.5 K in four equal jets of 0.083 m3/s, 1.4 kW are latent and leave as condensate through the pump (the emitter model has no negative vapour, so the drying of the air is stated here only).", "Gelagert und gehoben ist die Kassette entleert und kalt: jede Fläche folgt dem Raum. Wieder eingebaut ist das Register eine wasserführende Austauschfläche von etwa 9 m2 Lamellen mit 7 °C Vorlauf und 12 °C Rücklauf bei Nennlast und 10/14 °C bei Teillast (Register und Stutzen stehen auf halbem Strömungsweg, ihr Wasser hat also 9,5 und 12 °C); 4,6 kW sensibel gehen mit 1200 m3/h, um 11,5 K gekühlt, in vier gleichen Strahlen von 0,083 m3/s, 1,4 kW sind latent und gehen als Kondensat über die Pumpe ab (das Emittermodell kennt keinen negativen Dampf, die Trocknung der Luft steht daher nur hier)."),
        T("Nameplate: 90 W electrical input of the fan motor, all of it released into the air stream at motor and wheel; the condensate pump adds about 6 W while cooling; the coil is fed from a chiller elsewhere and is passive with 0 W.", "Typenschild: 90 W elektrische Aufnahme des Ventilatormotors, die ganz an Motor und Rad in den Luftstrom gehen; die Kondensatpumpe gibt im Kühlbetrieb etwa 6 W dazu; das Register wird von einem Kaltwassersatz anderswo gespeist und ist passiv mit 0 W."),
        T("Each jet leaves along the chord of its louvre, outwards from the panel: 40 degrees below the ceiling in the reinstalled pose, between 20 and 65 degrees in the swing clip; the emitter direction is 0 in the frame of the louvre bone and turns with it.", "Jeder Strahl tritt entlang der Sehne seiner Lamelle aus, von der Blende nach außen: 40 Grad unter der Decke in der Einbaupose, zwischen 20 und 65 Grad im Schwenk-Clip; die Emitterrichtung ist 0 im Bezug des Lamellenknochens und dreht mit ihm."),
        T("Used surfaces: the zinc of the casing has dulled to an emissivity of 0.28 against about 0.13 when new, the panel absorbs 0.45 of sunlight against about 0.25 as white ABS, the fins are dusty at 0.3.", "Gebrauchte Flächen: das Zink des Gehäuses ist matt mit Emissionsgrad 0,28 gegenüber etwa 0,13 im Neuzustand, die Blende absorbiert 0,45 des Sonnenlichts gegenüber etwa 0,25 als weißes ABS, die Lamellen des Registers sind verstaubt mit 0,3."),
    ],
}


def binding(regions, state):
    """🧷 The region bindings of a pose: indoors without sun; stored the pallet and strips stand on the floor and the casing lies on its foam, hung the casing sits in the ceiling void and coil, pump and fan are inside."""
    out = {r: {"exposedFraction": 1, "sunlitFraction": 0} for r in regions}
    for r in ("coil", "condensate-pump"):
        out[r]["exposedFraction"] = 0.2
    if state == "hung":
        out["casing"]["exposedFraction"] = 0.9
        out["drain-pan"]["exposedFraction"] = 0.3
        out["fan"]["exposedFraction"] = 0.5
    else:
        out["pallet"]["contact"] = {"fraction": 0.09, "tempC": 24}
        out["foam"]["contact"] = {"fraction": 0.5, "tempC": 25}
        if state == "stored":
            out["casing"]["contact"] = {"fraction": 0.3, "tempC": 26}
    return out


STRUCTURE = {
    "gravityMS2": 9.81,
    "dynamics": "quasi-static",
    "supports": [],
    "assumptions": [
        T("Each pose names its supports: stored, the three skids of the pallet and the two foam strips as floor contacts; lifted, the four hanging lugs as pins (sling shackles); reinstalled, the upper ends of the four M10 threaded rods as pins, which carry the lugs on their nuts. The solver treats the asset as one rigid body, so the pallet left on the floor is carried arithmetically by the lugs of the lifted cassette.", "Jede Pose nennt ihre Auflager: gelagert die drei Kufen der Palette und die zwei Schaumstoffstreifen als Bodenkontakte; gehoben die vier Aufhängelaschen als Gelenke (Schäkel des Gehänges); eingebaut die oberen Enden der vier Gewindestangen M10 als Gelenke, auf deren Muttern die Laschen sitzen. Der Löser behandelt das Asset als einen starren Körper, die am Boden gebliebene Palette wird daher rechnerisch von den Laschen der gehobenen Kassette getragen."),
        T(f"Masses: EUR pallet {PALLET_M3 * 520:.1f} kg ({PALLET_M3:.4f} m3 of softwood at 520 kg/m3) with foam sheet {FOAM_KG:.2f} kg; foam strips {M['strips']:.2f} kg; cassette drained 27.0 kg of which motor and fan wheel 3.0 kg (class data 25 to 30 kg); panel 6.0 kg of which frame 3.9 kg, grille with filter 1.3 kg and four louvres 0.2 kg each (class data about 6 kg). Total {M_TOTAL:.1f} kg.", f"Massen: Europalette {PALLET_M3 * 520:.1f} kg ({PALLET_M3:.4f} m3 Nadelholz zu 520 kg/m3) mit Schaumstoffplatte {FOAM_KG:.2f} kg; Schaumstoffstreifen {M['strips']:.2f} kg; Kassette entleert 27,0 kg, davon Motor und Lüfterrad 3,0 kg (Klassendaten 25 bis 30 kg); Blende 6,0 kg, davon Rahmen 3,9 kg, Gitter mit Filter 1,3 kg und vier Lamellen je 0,2 kg (Klassendaten etwa 6 kg). Summe {M_TOTAL:.1f} kg."),
        T("Reinstalled the casing is a stiff sheet box on four lugs 660 x 890 mm apart, each carrying about a quarter of 0.35 kN; service loads are the 1.8 l of water in the coil, 40 N of hoses with valves at the stubs and 10 N of condensate hose at the drain stub. The panel hangs on the casing by four screws and is carried through it.", "Eingebaut ist das Gehäuse ein steifer Blechkasten an vier Laschen im Abstand 660 x 890 mm, die je etwa ein Viertel von 0,35 kN tragen; Betriebslasten sind die 1,8 l Wasser im Register, 40 N Schläuche mit Ventilen an den Stutzen und 10 N Kondensatschlauch am Ablaufstutzen. Die Blende hängt mit vier Schrauben am Gehäuse und wird über dieses abgetragen."),
    ],
    "clinical": False,
}

POSE_TEXT = {
    "stored": T("The chassis lies upside down on the foam sheet on the pallet, the open drain pan and fan mouth upwards; the panel lies face up on two foam strips beside it, the four hanger rods lie on the upturned pan. Drained and cold.", "Das Gehäuse liegt kopfüber auf der Schaumstoffplatte auf der Palette, die offene Kondensatwanne und der Ventilatormund nach oben; die Blende liegt mit der Sichtseite nach oben auf zwei Schaumstoffstreifen daneben, die vier Gewindestangen liegen auf der umgedrehten Wanne. Entleert und kalt."),
    "lifted": T("A four-leg sling on the hanging lugs has raised the chassis 0.4 m off the foam; pallet, foam and panel stay on the floor.", "Ein vierstrangiges Gehänge an den Aufhängelaschen hat das Gehäuse 0,4 m vom Schaumstoff abgehoben; Palette, Schaumstoff und Blende bleiben am Boden."),
    "reinstalled": T("Turned over and hung on four threaded rods with the panel flush under a ceiling at 2.70 m: chilled water 7/12 degC, fan on the high step, the four louvres open 40 degrees, four cold jets.", "Gewendet und an vier Gewindestangen aufgehängt, die Blende bündig unter einer Decke auf 2,70 m: Kaltwasser 7/12 °C, Ventilator auf großer Stufe, die vier Lamellen 40 Grad offen, vier kalte Strahlen."),
    "reinstalled-off": T("Hung in the ceiling and switched off: the louvres closed flat in their slots, no flow, every surface at room temperature.", "In der Decke hängend und ausgeschaltet: die Lamellen flach in ihren Schlitzen geschlossen, kein Durchfluss, alle Flächen auf Raumtemperatur."),
    "filter-service": T("Switched off, the intake grille unlatched and swung down 80 degrees on its hinge to take out the filter.", "Ausgeschaltet, das Ansauggitter entriegelt und an seinem Scharnier 80 Grad abgeklappt, um den Filter herauszunehmen."),
    "swing-flat": T("Cooling, the louvres at the flat end of their swing, 20 degrees: the jets cling to the ceiling.", "Kühlend, die Lamellen am flachen Ende ihres Schwenks, 20 Grad: die Strahlen legen sich an die Decke."),
    "swing-steep": T("Cooling, the louvres at the steep end of their swing, 65 degrees: the jets fall into the room.", "Kühlend, die Lamellen am steilen Ende ihres Schwenks, 65 Grad: die Strahlen fallen in den Raum."),
}
CLIP_TEXT = {
    "lift": T("The sling is hooked into the four lugs, then the chassis rises 0.4 m off its foam and is held.", "Das Gehänge wird in die vier Laschen eingehängt, dann hebt sich das Gehäuse 0,4 m von seinem Schaumstoff und wird gehalten."),
    "louvre-swing": T("While cooling the four louvres sweep together from 20 to 65 degrees and back in twelve seconds; the fan wheel turns.", "Im Kühlbetrieb schwenken die vier Lamellen gemeinsam in zwölf Sekunden von 20 auf 65 Grad und zurück; das Lüfterrad dreht."),
    "start-cooling": T("Switched on: the louvres open and the fan runs up within ten seconds, then the valve opens and the coil and the jets cool down over two minutes.", "Eingeschaltet: die Lamellen öffnen und der Ventilator läuft in zehn Sekunden hoch, dann öffnet das Ventil und Register und Strahlen kühlen über zwei Minuten ab."),
}


def D(silhouette, retained, merged, omitted, thin, hatching, styles, overlays):
    """📝 The eight decisions of one drawn scale, each an (en, de) pair."""
    return {"silhouette": T(*silhouette), "retained": T(*retained), "merged": T(*merged), "omitted": T(*omitted), "thinElements": T(*thin), "hatching": T(*hatching), "styles": T(*styles), "overlays": T(*overlays)}


STYLES_NOTE = ("Realistic only, monochrome; the five styles are drawn afterwards on this rig.", "Nur realistisch, einfarbig; die fünf Stile werden danach auf diesem Rig gezeichnet.")
OVERLAY_NOTE = ("The four cold jets leave at the louvre anchors; forces act at the skids and strips when stored and at the four lugs when lifted and at the upper ends of the four hanger rods when hung.", "Die vier kalten Strahlen treten an den Lamellenankern aus; Kräfte greifen gelagert an Kufen und Streifen an, gehoben an den vier Laschen, hängend an den oberen Enden der vier Gewindestangen.")
DECISIONS_2D = {
    50: D(("41 x 9 mm in elevation: the pallet board by board, the octagonal chassis upside down with its open pan, the panel on its strips.", "41 x 9 mm in der Ansicht: die Palette Brett für Brett, das achteckige Gehäuse kopfüber mit offener Wanne, die Blende auf ihren Streifen."),
          ("Every part down to 7.5 mm: lugs as angles, sleeves and crimped stubs, drain stub, control box with type plate, pan with four slots and bellmouth, seven fan blades in plan, fourteen grille slats, four louvres, four M10 hanger rods with their nuts.", "Jedes Teil bis 7,5 mm: Laschen als Winkel, Schaumschläuche und verpresste Stutzen, Ablaufstutzen, Schaltkasten mit Typenschild, Wanne mit vier Schlitzen und Einlaufdüse, sieben Lüfterschaufeln im Grundriss, vierzehn Gitterstäbe, vier Lamellen, vier Gewindestangen M10 mit ihren Muttern."),
          ("The coil, the pump and the lining are inside and not drawn; the filter is one with the grille plate.", "Register, Pumpe und Auskleidung liegen innen und sind nicht gezeichnet; der Filter ist eins mit der Gitterplatte."),
          ("Screws, cable, the honeycomb of the grille between its slats, the stepper motors of the louvres.", "Schrauben, Kabel, die Waben des Gitters zwischen seinen Stäben, die Schrittmotoren der Lamellen."),
          ("The fan blades are 8 mm thick instead of 3 mm so that they stay above the smallest feature; the 5 mm lug sheet and the 5 mm crimped stub ends are true, as are the 10 mm hanger rods. The pallet, the rods and the foam sleeves are drawn with the 0.13 mm pen so that the 22 mm boards stay apart down to 1:75.", "Die Lüfterschaufeln sind 8 mm statt 3 mm dick, damit sie über der kleinsten Einzelheit bleiben; das 5 mm Laschenblech und die 5 mm flach verpressten Stutzenenden sind maßgetreu, ebenso die 10 mm Gewindestangen. Palette, Gewindestangen und Schaumschläuche sind mit dem 0,13-mm-Stift gezeichnet, damit die 22-mm-Bretter bis 1:75 getrennt bleiben."),
          ("End grain of the pallet boards and blocks at 45 degrees, 0.5 mm apart.", "Hirnholz der Palettenbretter und -klötze unter 45 Grad im Abstand 0,5 mm."),
          STYLES_NOTE, OVERLAY_NOTE),
    100: D(("20 x 4.6 mm: pallet with skids, blocks and one deck, chassis, panel.", "20 x 4,6 mm: Palette mit Kufen, Klötzen und einem Deck, Gehäuse, Blende."),
           ("Octagonal chassis with pan slots, the dark fan wheel in the mouth, lugs, two stubs, control box with type plate, panel with its four slots and louvres, seven grille bars, four hanger rods.", "Achteckiges Gehäuse mit Wannenschlitzen, das dunkle Lüfterrad im Mund, Laschen, zwei Stutzen, Schaltkasten mit Typenschild, Blende mit vier Schlitzen und Lamellen, sieben Gitterstäbe, vier Gewindestangen."),
           ("Deck boards and stringers are one deck of 44 mm; fan motor, wheel and shroud are one turned body; fourteen slats are seven bars of 20 mm; sleeve and stub are one tube.", "Deckbretter und Querbretter sind ein Deck von 44 mm; Motor, Rad und Deckscheibe des Ventilators sind ein Drehkörper; vierzehn Stäbe sind sieben Stäbe von 20 mm; Schaumschlauch und Stutzen sind ein Rohr."),
           ("Blades, bellmouth lip, crimp, nails, stains, latch and receiver window.", "Schaufeln, Düsenlippe, Verpressung, Nägel, Flecken, Riegel und Empfängerfenster."),
           ("Lugs 15 mm thick instead of 5 mm, louvres 15 mm instead of 8 mm, stubs 26 mm round instead of 22 mm crimped, hanger rods 15 mm round instead of 10 mm and without nuts; the pallet, the rods and the stubs are drawn with the 0.13 mm pen.", "Laschen 15 mm dick statt 5 mm, Lamellen 15 mm statt 8 mm, Stutzen 26 mm rund statt 22 mm verpresst, Gewindestangen 15 mm rund statt 10 mm und ohne Muttern; Palette, Gewindestangen und Stutzen sind mit dem 0,13-mm-Stift gezeichnet."),
           ("No hatch.", "Keine Schraffur."), STYLES_NOTE, OVERLAY_NOTE),
    200: D(("10 x 2.3 mm: pallet, chassis and panel as three clean masses with the mouth of the fan.", "10 x 2,3 mm: Palette, Gehäuse und Blende als drei klare Massen mit dem Ventilatormund."),
           ("Octagonal outline, the open pan with the dark wheel, the two stubs, the control box, lugs, hanger rods, panel frame with its grille field.", "Achteckiger Umriss, die offene Wanne mit dem dunklen Rad, die zwei Stutzen, der Schaltkasten, Laschen, Gewindestangen, Blendenrahmen mit Gitterfeld."),
           ("The pallet is a deck on nine feet, the bottom boards are left out because their gap closes at 1:350; the two stubs are one block 70 x 100 x 30 mm; the louvres and slots are part of the panel frame; the grille is one plate.", "Die Palette ist ein Deck auf neun Füßen, die Bodenbretter entfallen, weil ihr Spalt bei 1:350 zuläuft; die zwei Stutzen sind ein Block 70 x 100 x 30 mm; Lamellen und Schlitze gehören zum Blendenrahmen; das Gitter ist eine Platte."),
           ("Pan slots, grille bars, louvres, type plate and all traces of use.", "Wannenschlitze, Gitterstäbe, Lamellen, Typenschild und alle Gebrauchsspuren."),
           ("Casing wall and top plate 30 mm instead of 20 mm, lugs 30 mm thick, grille plate 30 mm, hanger rods 28 mm round instead of 10 mm and set 21 mm outwards or inwards so that front and rear rods stay apart in the front view.", "Gehäusewand und Deckblech 30 mm statt 20 mm, Laschen 30 mm dick, Gitterplatte 30 mm, Gewindestangen 28 mm rund statt 10 mm und um 21 mm nach außen oder innen gesetzt, damit vordere und hintere in der Vorderansicht getrennt bleiben."),
           ("No hatch.", "Keine Schraffur."), STYLES_NOTE, OVERLAY_NOTE),
    500: D(("4.6 x 0.9 mm: a pallet block, the square chassis with its round mouth, the panel slab beside it.", "4,6 x 0,9 mm: ein Palettenblock, das quadratische Gehäuse mit rundem Mund, die Blendenscheibe daneben."),
           ("The characteristic outline: low wide pallet, the box on it with the dark round opening in plan, the stub block on its side, the larger thin square beside it.", "Der kennzeichnende Umriss: niedrige breite Palette, darauf der Kasten mit der dunklen runden Öffnung im Grundriss, der Stutzenblock an seiner Seite, daneben das größere dünne Quadrat."),
           ("Pallet and foam sheet are one block of 174 mm; the casing is one closed box in elevation and front and a ring with the dark mouth in plan; the two stubs are one block; panel, grille, louvres and foam strips are one slab from the floor.", "Palette und Schaumstoffplatte sind ein Block von 174 mm; das Gehäuse ist in Ansicht und Vorderansicht ein geschlossener Kasten und im Grundriss ein Ring mit dem dunklen Mund; die zwei Stutzen sind ein Block; Blende, Gitter, Lamellen und Schaumstoffstreifen sind eine Scheibe ab Boden."),
           ("Corner chamfers, lugs, the 10 mm hanger rods (they would have to be 75 mm thick), control box, drain stub, fan wheel, slots and all traces of use.", "Eckfasen, Laschen, die 10 mm Gewindestangen (sie müssten 75 mm dick sein), Schaltkasten, Ablaufstutzen, Lüfterrad, Schlitze und alle Gebrauchsspuren."),
           ("Widened to the 75 mm feature: top plate from 20 mm, stub block from 22 mm tubes to 75 x 110 x 75 mm, the panel slab from 45 mm to 100 mm by filling the gap of its strips, the pallet block from 800 mm to the 840 mm of the casing so that no 20 mm ledge is left.", "Auf die kleinste Einzelheit von 75 mm verbreitert: Deckblech von 20 mm, Stutzenblock von 22-mm-Rohren auf 75 x 110 x 75 mm, die Blendenscheibe von 45 mm auf 100 mm, indem der Spalt ihrer Streifen gefüllt ist, der Palettenblock von 800 mm auf die 840 mm des Gehäuses, damit kein 20-mm-Absatz bleibt."),
           ("No hatch.", "Keine Schraffur."), STYLES_NOTE, OVERLAY_NOTE),
}
DECISIONS_3D = {
    50: [T("Body: its own list for the 7.5 mm feature: pallet of 20 boards and blocks, foam, octagonal top plate and hollow wall, pan with mouth and four slots, turned bellmouth, motor, backplate, seven blades of 8 mm by repeat and shroud, four angle lugs, sleeves and lofted crimped stubs, drain stub, control box, panel frame with openings, grille plate with fourteen slats, four aerofoil louvres, two strips, four hanger rods with nuts on bones of their own.", "Körper: eigene Liste für die kleinste Einzelheit von 7,5 mm: Palette aus 20 Brettern und Klötzen, Schaumstoff, achteckiges Deckblech und hohle Wand, Wanne mit Mund und vier Schlitzen, gedrehte Einlaufdüse, Motor, Tragscheibe, sieben Schaufeln von 8 mm per Wiederholung und Deckscheibe, vier Winkellaschen, Schaumschläuche und geloftete verpresste Stutzen, Ablaufstutzen, Schaltkasten, Blendenrahmen mit Öffnungen, Gitterplatte mit vierzehn Stäben, vier Profillamellen, zwei Streifen, vier Gewindestangen mit Muttern auf eigenen Knochen."),
         T("Thermal: every body solid by reference with its region, the fan parts as own copies because the fan is hidden; the coil as four fin blocks and the condensate pump as own solids inside the casing; four outlet patches behind the louvres carry the jet tags.", "Thermisch: jeder Körper per Verweis mit seiner Region, die Ventilatorteile als eigene Kopien, weil der Ventilator verdeckt ist; das Register als vier Lamellenblöcke und die Kondensatpumpe als eigene Körper im Gehäuse; vier Auslassflächen hinter den Lamellen tragen die Strahl-Tags."),
         T("Structure: pallet timbers and strips as members, the foam sheet as the seat joint, top plate and wall as the casing member with the four lugs as joints, the fan shaft, panel frame, grille and louvres as members, three mass centres.", "Tragwerk: Palettenhölzer und Streifen als Stäbe, die Schaumstoffplatte als Auflagerknoten, Deckblech und Wand als Gehäusestab mit den vier Laschen als Knoten, die Ventilatorwelle, Blendenrahmen, Gitter und Lamellen als Stäbe, drei Massenschwerpunkte.")],
    100: [T("Body: its own list for the 15 mm feature: skids, blocks and one deck, the hollow octagonal casing, the pan with throat and slots, one turned fan body, lugs as 15 mm plates, round stubs of 26 mm, panel with slots, seven typified grille bars (envelope), louvres as 15 mm slats, hanger rods of 15 mm.", "Körper: eigene Liste für die kleinste Einzelheit von 15 mm: Kufen, Klötze und ein Deck, das hohle achteckige Gehäuse, die Wanne mit Düsenhals und Schlitzen, ein gedrehter Ventilatorkörper, Laschen als 15-mm-Platten, runde Stutzen von 26 mm, Blende mit Schlitzen, sieben typisierte Gitterstäbe (Hüllkörper), Lamellen als 15-mm-Leisten, Gewindestangen von 15 mm."),
          T("Thermal: as at 1:50 with the coil in four blocks and the pump of 70 mm.", "Thermisch: wie 1:50 mit dem Register in vier Blöcken und der Pumpe von 70 mm."),
          T("Structure: as at 1:50.", "Tragwerk: wie 1:50.")],
    200: [T("Body: its own list for the 30 mm feature: a deck on nine feet, casing with 30 mm wall and plate, pan with one round mouth, the fan as one cylinder, lugs of 30 mm, the stubs as one block, panel frame with grille plate, hanger rods of 28 mm.", "Körper: eigene Liste für die kleinste Einzelheit von 30 mm: ein Deck auf neun Füßen, Gehäuse mit 30 mm Wand und Blech, Wanne mit einem runden Mund, der Ventilator als ein Zylinder, Laschen von 30 mm, die Stutzen als ein Block, Blendenrahmen mit Gitterplatte, Gewindestangen von 28 mm."),
          T("Thermal: the coil is one square ring, the louvres one patch on the panel, the pump one block.", "Thermisch: das Register ist ein quadratischer Ring, die Lamellen eine Fläche auf der Blende, die Pumpe ein Block."),
          T("Structure: the louvres ride on the panel frame member; otherwise as at 1:50.", "Tragwerk: die Lamellen sitzen auf dem Stab des Blendenrahmens; sonst wie 1:50.")],
    500: [T("Body: its own list for the 75 mm feature: pallet block with foam, square top plate of 75 mm, square ring with the round mouth, stub block, panel slab from the floor. The widenings are stated in the 2D decisions.", "Körper: eigene Liste für die kleinste Einzelheit von 75 mm: Palettenblock mit Schaumstoff, quadratisches Deckblech von 75 mm, quadratischer Ring mit dem runden Mund, Stutzenblock, Blendenscheibe ab Boden. Die Verbreiterungen stehen in den 2D-Entscheidungen."),
          T("Thermal: merged solids carry their first region; foam, pan, louvres and pallet deck are thin own patches, coil ring, pump and fan own solids inside.", "Thermisch: zusammengefasste Körper tragen ihre erste Region; Schaumstoff, Wanne, Lamellen und Palettendeck sind dünne eigene Flächen, Registerring, Pumpe und Ventilator eigene Körper im Innern."),
          T("Structure: pallet block, casing plate and ring, the fan shaft, the panel slab carrying grille and louvres, and a thin sheet for the strips; three mass centres.", "Tragwerk: Palettenblock, Deckblech und Ring des Gehäuses, die Ventilatorwelle, die Blendenscheibe, die Gitter und Lamellen trägt, und eine dünne Fläche für die Streifen; drei Massenschwerpunkte.")],
}
