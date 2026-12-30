"""📝️ Every bilingual text of the used park maintenance wheelbarrow, English first, German second.

@see ./author-used-wheelbarrow.py — the generator that places these texts
"""


def t(en, de):
    """🗣️ One text in both languages."""
    return {"en": en, "de": de}


TITLE = t("Used Park Maintenance Wheelbarrow", "Gebrauchte Schubkarre")
SUMMARY = t(
    "A used 100 l deep-tray wheelbarrow of a municipal parks depot: a 1 mm galvanised steel tray 0.94 x 0.66 m on a welded frame of 32 mm steel tube with nose bow, two tube legs and a 4.00-8 pneumatic tyre on a pressed steel rim, 21 kg empty. Years of gravel, soil and kerbs left a dent in the right tray wall, a bent front lip, a rusty rim and floor with a dried crust, a left handle bent down by 18 mm, a bowed brace rod and grips wrapped in cloth tape.",
    "Eine gebrauchte 100-l-Tiefmuldenkarre eines städtischen Grünflächenbauhofs: eine verzinkte 1-mm-Stahlblechmulde 0,94 x 0,66 m auf einem geschweißten Rahmen aus 32-mm-Stahlrohr mit Kippbügel, zwei Rohrstützen und einem Luftreifen 4.00-8 auf gepresster Stahlfelge, leer 21 kg. Jahre mit Kies, Erde und Bordsteinen haben eine Delle in der rechten Muldenwand, eine verbogene Vorderkante, einen rostigen Rand und Boden mit angetrockneter Kruste, einen um 18 mm nach unten verbogenen linken Holm, eine durchgebogene Strebe und mit Gewebeband umwickelte Griffe hinterlassen.",
)
TAGS = ["used", "park", "public-space", "maintenance", "garden", "landscaping", "wheelbarrow", "wheeled", "steel", "sheet-steel", "steel-tube", "galvanised", "tyre", "rust", "tool"]
NEW_TAGS = {"wheelbarrow": t("wheelbarrow", "Schubkarre")}
AREAS = {"tyre-rubber": 0.27, "wheel-rim": 0.135, "handle-grips": 0.045}

REFERENCES = [
    {"id": "barrow-catalogue", "citation": "Catalogue-typical German deep-tray wheelbarrow (Tiefmuldenkarre, Bauschubkarre) of 100 l: galvanised steel tray about 930 x 650 mm of 0.9 to 1.0 mm sheet with rolled rim, one-piece frame of 30 to 32 mm steel tube with nose bow, tube legs, pneumatic wheel 4.00-8 on a steel rim with 20 mm axle, overall about 1.45 x 0.65 x 0.67 m, 17 to 22 kg, rated load 200 to 250 kg; trade catalogues of German building-supply and municipal suppliers, 2000-2020 (product type, no maker)."},
    {"id": "din-en-10305-3", "citation": "DIN EN 10305-3:2016 Steel tubes for precision applications - Technical delivery conditions - Part 3: Welded cold sized tubes (32 x 2.0 mm: 1.48 kg/m; 27 x 2.0 mm: 1.23 kg/m; 25 x 2.0 mm: 1.13 kg/m)."},
    {"id": "din-en-10346", "citation": "DIN EN 10346:2015 Continuously hot-dip coated steel flat products for cold forming - Technical delivery conditions (DX51D+Z sheet, 1.0 mm, 7.85 kg/m2)."},
    {"id": "wheel-4-00-8", "citation": "ETRTO Standards Manual, industrial and implement tyres, size 4.00-8: overall diameter about 400 mm, section width about 100 mm, rim 3.00 D x 8; catalogue-typical wheelbarrow wheel with steel rim, tube and plain bearing 3.0 to 3.8 kg (authored estimate inside that range)."},
    {"id": "din-en-1991-1-1", "citation": "DIN EN 1991-1-1:2010 Eurocode 1: Actions on structures - Part 1-1: Densities, self-weight, imposed loads; Annex A (steel 77.0 to 78.5 kN/m3, sand and gravel in bulk 14 to 20 kN/m3)."},
    {"id": "din-en-1005-3", "citation": "DIN EN 1005-3:2009 Safety of machinery - Human physical performance - Part 3: Recommended force limits for machinery operation (two-handed lifting and pushing forces of the working population)."},
    {"id": "incropera-2018", "citation": "Bergman, Lavine, Incropera, DeWitt: Fundamentals of Heat and Mass Transfer, 8th ed., Wiley 2018, Table A.11 (total emissivity: galvanised sheet weathered 0.28, steel sheet with rough oxide layer 0.8)."},
    {"id": "ashrae-2017", "citation": "ASHRAE Handbook - Fundamentals 2017, chapter 4, Table 5 (emissivity and solar absorptance of paints, metals and weathered surfaces)."},
    {"id": "iso-10456-2007", "citation": "ISO 10456:2007 Building materials and products - Hygrothermal properties - Tabulated design values (steel 50 W/mK, 450 J/kgK; rubber 0.17 to 0.25 W/mK; PVC 0.17 W/mK)."},
]
NOTES = t(
    "Product type after trade catalogues (no maker, no type plate). All masses come from the modelled sections: tubes by their metre weight (EN 10305-3), the tray from the outer skin area of the 1:50 model times 1.0 mm times 7850 kg/m3 plus 0.65 kg of rim wire, the wheel as a catalogue-typical estimate. The tray holds 100 l struck level, measured on the inner skin of the 1:50 model. Traces of use modelled as geometry at 1:50: the 22 mm dent in the right wall, the front lip bent down by 14 mm, the left handle bent down by 18 mm and out by 12 mm, the brace rod bowed by 14 mm, the tape wraps on both grips; as lines below 7.5 mm: rust runs under the rim, scrapes, the dried crust on the floor, tread and paint chips. Nothing is measured. Standards and literature are cited from general knowledge; the documents were not opened for this model.",
    "Produkttyp nach Handelskatalogen (kein Hersteller, kein Typenschild). Alle Massen stammen aus den modellierten Querschnitten: Rohre nach Metergewicht (EN 10305-3), die Mulde aus der Außenhautfläche des 1:50-Modells mal 1,0 mm mal 7850 kg/m³ plus 0,65 kg Randdraht, das Rad als katalogtypische Schätzung. Die Mulde fasst gestrichen 100 l, gemessen an der Innenhaut des 1:50-Modells. Gebrauchsspuren als Geometrie bei 1:50: die 22-mm-Delle in der rechten Wand, die um 14 mm heruntergebogene Vorderkante, der um 18 mm nach unten und 12 mm nach außen verbogene linke Holm, die um 14 mm durchgebogene Strebe, die Bandwicklungen an beiden Griffen; als Linien unter 7,5 mm: Rostläufer unter dem Rand, Schrammen, die angetrocknete Kruste am Boden, Profil und Lackabplatzer. Nichts ist gemessen. Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet.",
)

MATERIALS = {
    "steel-tray-weathered": t("Galvanised steel sheet, zinc worn through, rust and cement film", "Verzinktes Stahlblech, Zink durchgescheuert, Rost und Zementschleier"),
    "steel-frame-painted": t("Steel tube with chalked green enamel, rust at welds and feet", "Stahlrohr mit ausgekreidetem grünem Lack, Rost an Schweißnähten und Füßen"),
    "tyre-rubber": t("Weathered black tyre rubber", "Verwitterter schwarzer Reifengummi"),
    "steel-rim-painted": t("Pressed steel rim, paint flaked and rusty", "Gepresste Stahlfelge, Lack abgeplatzt und rostig"),
    "grip-pvc-taped": t("PVC grip wrapped in cloth tape", "PVC-Griff mit Gewebeband umwickelt"),
}
BONES = {
    "axle": t("Wheel axle, seen end-on: the root that rolls along the ground and about which the barrow tilts", "Radachse, stirnseitig gesehen: die Wurzel, die über den Boden rollt und um die die Karre kippt"),
    "chassis": t("Tube frame with handles, legs, struts and nose bow, from the axle forward to the bow; tilts about the axle", "Rohrrahmen mit Holmen, Stützen, Streben und Kippbügel, von der Achse nach vorn bis zum Bügel; kippt um die Achse"),
    "tray": t("Tray, along its floor from the rear floor edge to the front floor edge", "Mulde, entlang ihres Bodens von der hinteren zur vorderen Bodenkante"),
    "wheel": t("Wheel on its axle, from the hub to the tread", "Rad auf seiner Achse, von der Nabe zur Lauffläche"),
}
SECTIONS = {
    "axle": t("Round bar 20 mm", "Rundstahl 20 mm"),
    "chassis": t("Two tubes 32 x 2.0 (EN 10305-3)", "Zwei Rohre 32 x 2,0 (EN 10305-3)"),
}
ANCHORS = {
    "wheel-ground": t("Tyre on the ground", "Reifen auf dem Boden"),
    "foot-left": t("Left leg foot on the ground", "Linker Stützfuß auf dem Boden"),
    "foot-right": t("Right leg foot on the ground", "Rechter Stützfuß auf dem Boden"),
    "grip-left": t("Left hand on the taped grip", "Linke Hand am umwickelten Griff"),
    "grip-right": t("Right hand on the taped grip", "Rechte Hand am umwickelten Griff"),
    "bow-ground": t("Nose bow on the ground while emptying", "Kippbügel auf dem Boden beim Auskippen"),
    "bow-ground-stored": t("Nose bow on the ground when stored upright", "Kippbügel auf dem Boden bei hochkant abgestellter Karre"),
    "lip-ground": t("Front tray lip on the ground when stored upright", "Vordere Muldenkante auf dem Boden bei hochkant abgestellter Karre"),
    "tray-load": t("Centre of the load in the tray", "Schwerpunkt der Ladung in der Mulde"),
    "lip-load": t("Rest of the load sliding over the front lip", "Rest der Ladung rutscht über die Vorderkante"),
}
REGIONS = {
    "tray-steel": t("Tray sheet, inside and outside", "Muldenblech, innen und außen"),
    "frame-paint": t("Painted tube frame, legs, struts, bow and axle", "Lackierter Rohrrahmen, Stützen, Streben, Bügel und Achse"),
    "tyre-rubber": t("Tyre tread and side walls", "Reifenlauffläche und Flanken"),
    "wheel-rim": t("Steel rim and hub", "Stahlfelge und Nabe"),
    "handle-grips": t("Taped grips", "Umwickelte Griffe"),
}
LAYERS = {
    "tray-steel": t("Galvanised steel sheet 1.0 mm, half per face", "Verzinktes Stahlblech 1,0 mm, je Seite die Hälfte"),
    "frame-paint": t("Steel tube wall 2.0 mm", "Stahlrohrwand 2,0 mm"),
    "tyre-rubber": t("Tyre carcass 8 mm over the air chamber", "Reifenkarkasse 8 mm über der Luftkammer"),
    "wheel-rim": t("Pressed steel 2.5 mm", "Pressstahl 2,5 mm"),
    "handle-grips": t("PVC grip with cloth tape 3 mm", "PVC-Griff mit Gewebeband 3 mm"),
}
LOADS = {
    "gravel": t("Path gravel in the tray (70 kg, 40 l)", "Wegekies in der Mulde (70 kg, 40 l)"),
    "gravel-rest": t("Rest of the gravel sliding over the lip (12 kg)", "Rest des Kieses rutscht über die Kante (12 kg)"),
}
POSES = {
    "in-service": (t("In service", "Im Einsatz"), t("Standing empty on its wheel and both legs beside the path on a summer afternoon, the tray open to the sun.", "Steht leer auf Rad und beiden Stützen neben dem Weg an einem Sommernachmittag, die Mulde offen in der Sonne.")),
    "maintenance": (t("Stored upright", "Hochkant abgestellt"), t("Tipped over its nose and stored upright in the depot yard: it stands on the nose bow and the front tray lip, the wheel hangs free and the handles point up to 1.5 m, so that no rain water stays in the tray.", "Über die Nase gekippt und im Bauhof hochkant abgestellt: sie steht auf Kippbügel und vorderer Muldenkante, das Rad hängt frei und die Holme ragen bis 1,5 m auf, damit kein Regenwasser in der Mulde stehen bleibt.")),
    "in-use": (t("Pushed with a load", "Beladen geschoben"), t("A gardener has lifted the handles by 0.2 m and pushes 70 kg of path gravel: the frame is tilted 10 degrees about the axle, the legs clear the ground by 9 cm, the wheel carries most of the load and each hand about 110 N.", "Ein Gärtner hat die Holme um 0,2 m angehoben und schiebt 70 kg Wegekies: der Rahmen ist um 10 Grad um die Achse gekippt, die Stützen sind 9 cm frei, das Rad trägt den Großteil der Last und jede Hand etwa 110 N.")),
    "emptying": (t("Emptied over the nose", "Über die Nase entleert"), t("Tipped forward by 55 degrees until the nose bow stands on the ground: the front wall slopes 17 degrees down, the last gravel slides over the lip and the hands hold the grips at 1.4 m.", "Um 55 Grad nach vorn gekippt, bis der Kippbügel auf dem Boden steht: die Vorderwand fällt 17 Grad ab, der letzte Kies rutscht über die Kante, die Hände halten die Griffe auf 1,4 m.")),
    "loaded": (t("Standing loaded", "Beladen abgestellt"), t("Key pose: standing on wheel and legs with 70 kg of gravel in the tray.", "Schlüsselpose: steht mit 70 kg Kies in der Mulde auf Rad und Stützen.")),
    "pushed-far": (t("Pushed three metres", "Drei Meter geschoben"), t("Key pose: pushed 3 m forward, the wheel turned 2.4 times.", "Schlüsselpose: 3 m nach vorn geschoben, das Rad 2,4-mal gedreht.")),
    "emptying-far": (t("Emptied at the heap", "Am Haufen entleert"), t("Key pose: tipped over the nose bow at the end of the run.", "Schlüsselpose: am Ende der Fahrt über den Kippbügel gekippt.")),
    "emptied-far": (t("Set down empty", "Leer abgesetzt"), t("Key pose: set down empty on wheel and legs at the end of the run.", "Schlüsselpose: am Ende der Fahrt leer auf Rad und Stützen abgesetzt.")),
    "nose-down": (t("Nose on the ground", "Nase am Boden"), t("Key pose: the empty barrow tipped until the nose bow touches the ground.", "Schlüsselpose: die leere Karre gekippt, bis der Kippbügel den Boden berührt.")),
    "nose-over-low": (t("Wheel leaving the ground", "Rad hebt ab"), t("Key pose: a quarter of the way over the nose bow, the wheel just off the ground.", "Schlüsselpose: ein Viertel des Wegs über den Kippbügel, das Rad eben vom Boden.")),
    "nose-over": (t("Rolling over the bow", "Über den Bügel gerollt"), t("Key pose: the barrow pivots on the nose bow, the wheel already off the ground.", "Schlüsselpose: die Karre dreht auf dem Kippbügel, das Rad ist schon vom Boden.")),
    "nose-over-high": (t("Nearly upright", "Fast hochkant"), t("Key pose: three quarters of the way over the nose bow, the tray lip a hand above the ground.", "Schlüsselpose: drei Viertel des Wegs über den Kippbügel, die Muldenkante eine Handbreit über dem Boden.")),
}
CLIPS = {
    "maintenance": (t("Tipping up for storage", "Hochkant abstellen"), t("The gardener grasps the handles, swings the empty barrow over its wheel until the nose bow lands, rolls it on over the bow and leaves it standing on bow and tray lip.", "Der Gärtner greift die Holme, schwenkt die leere Karre über das Rad, bis der Kippbügel aufsetzt, rollt sie über den Bügel weiter und lässt sie auf Bügel und Muldenkante stehen.")),
    "push-and-empty": (t("Pushing and emptying", "Schieben und Auskippen"), t("The loaded barrow is lifted off its legs, pushed 3 m along the path, tipped over the nose bow so that the gravel pours out, and set down empty.", "Die beladene Karre wird von den Stützen gehoben, 3 m über den Weg geschoben, über den Kippbügel gekippt, sodass der Kies herausrutscht, und leer abgesetzt.")),
}
PHASES = {
    "grasp": t("Grasping the handles", "Holme greifen"),
    "lift-over": t("Swinging over the wheel", "Über das Rad schwenken"),
    "stand-up": t("Rolling over the bow", "Über den Bügel rollen"),
    "stored": t("Standing upright", "Steht hochkant"),
    "lift": t("Lifting off the legs", "Von den Stützen heben"),
    "push": t("Pushing", "Schieben"),
    "tip": t("Tipping over the nose", "Über die Nase kippen"),
    "pour": t("Pouring out", "Auskippen"),
    "set-down": t("Setting down", "Absetzen"),
}
EVENTS = {
    "feet-leave": t("Legs leave the ground", "Stützen heben ab"),
    "bow-lands": t("Nose bow lands", "Kippbügel setzt auf"),
    "wheel-leaves": t("Wheel leaves the ground", "Rad hebt ab"),
    "lip-lands": t("Tray lip lands", "Muldenkante setzt auf"),
    "rolls-off": t("Rolls off", "Rollt los"),
    "stops": t("Stops at the heap", "Hält am Haufen"),
    "tray-empty": t("Tray empty", "Mulde leer"),
    "feet-land": t("Legs land", "Stützen setzen auf"),
}
THERMAL_ASSUMPTIONS = [
    t("Passive surfaces in the summer afternoon sun: absorbed solar radiation, long-wave exchange with sky and ground, convection and heat capacity; the barrow has no drive and draws no power (0 W, stated on the tray).", "Passive Flächen in der Sommernachmittagssonne: absorbierte Solarstrahlung, Langwellenaustausch mit Himmel und Boden, Konvektion und Wärmekapazität; die Karre hat keinen Antrieb und nimmt keine Leistung auf (0 W, an der Mulde angegeben)."),
    t("Weathered surfaces differ from new ones: the tray has lost most of its zinc to gravel and carries rust and a cement film (emissivity 0.60 and solar absorptance 0.75, between weathered galvanised sheet at 0.28 and oxidised steel at 0.8, Incropera Table A.11; new zinc 0.13 and 0.65), the green enamel of the frame is chalked (0.90 and 0.82, ASHRAE), the rim paint has flaked (0.88 and 0.70).", "Verwitterte Flächen unterscheiden sich von neuen: die Mulde hat ihr Zink weitgehend an den Kies verloren und trägt Rost und Zementschleier (Emissionsgrad 0,60 und solarer Absorptionsgrad 0,75, zwischen verwittertem Zinkblech mit 0,28 und oxidiertem Stahl mit 0,8, Incropera Tab. A.11; neues Zink 0,13 und 0,65), der grüne Rahmenlack ist ausgekreidet (0,90 und 0,82, ASHRAE), der Felgenlack ist abgeplatzt (0,88 und 0,70)."),
    t("The open tray is the thermal story: 1 mm of steel with 3.5 kJ/m2K follows the sun within minutes, and the inside faces the sky; the tray area counts both faces, so each face carries half the sheet as its layer. A load of damp gravel covers 28 % of the area and holds it near 22 degrees C; the hands cover 65 % of the grips.", "Die offene Mulde ist die thermische Geschichte: 1 mm Stahl mit 3,5 kJ/m²K folgt der Sonne binnen Minuten, und die Innenseite sieht den Himmel; die Muldenfläche zählt beide Seiten, daher trägt jede Seite das halbe Blech als Schicht. Eine Ladung feuchten Kieses bedeckt 28 % der Fläche und hält sie nahe 22 °C; die Hände bedecken 65 % der Griffe."),
]
STRUCTURE_ASSUMPTIONS = [
    t("In service the barrow is a rigid body on three unilateral ground contacts (tyre and two leg feet); pushed, it rests on the tyre and on the two hands, idealised as pinned supports at the grips; emptied, it rests on tyre and nose bow with the hands steadying it; stored, it stands on nose bow and front tray lip.", "Im Einsatz ist die Karre ein starrer Körper auf drei einseitigen Bodenkontakten (Reifen und zwei Stützfüße); geschoben ruht sie auf dem Reifen und den beiden Händen, idealisiert als gelenkige Lager an den Griffen; entleert ruht sie auf Reifen und Kippbügel, die Hände stützen; abgestellt steht sie auf Kippbügel und vorderer Muldenkante."),
    t("The two frame tubes 32 x 2.0 of S235 carry tray and load as beams between the axle and the hands; the tray is bolted to them with four bolts and props on two struts. Masses from section times length times density (steel 7850 kg/m3, DIN EN 1991-1-1); the wheel mass is a catalogue-typical estimate.", "Die beiden Rahmenrohre 32 x 2,0 aus S235 tragen Mulde und Ladung als Balken zwischen Achse und Händen; die Mulde ist mit vier Schrauben aufgeschraubt und stützt sich auf zwei Streben. Massen aus Querschnitt mal Länge mal Dichte (Stahl 7850 kg/m³, DIN EN 1991-1-1); die Radmasse ist eine katalogtypische Schätzung."),
    t("The load of 70 kg is 40 l of damp path gravel at 1750 kg/m3 (bulk 14 to 20 kN/m3, DIN EN 1991-1-1 Annex A), well below the rated 200 kg; with the handles lifted its centre lies 0.2 m behind the axle, so each hand lifts about 110 N, inside the recommended two-handed forces of DIN EN 1005-3.", "Die Ladung von 70 kg sind 40 l feuchter Wegekies mit 1750 kg/m³ (Schüttgut 14 bis 20 kN/m³, DIN EN 1991-1-1 Anhang A), weit unter den zulässigen 200 kg; bei angehobenen Holmen liegt ihr Schwerpunkt 0,2 m hinter der Achse, sodass jede Hand etwa 110 N hebt, innerhalb der empfohlenen beidhändigen Kräfte nach DIN EN 1005-3."),
]

VOLUME_DECISIONS = {
    50: [t(
        "Body 1:50 for 7.5 mm: the tray as one closed 1.2 mm shell with rounded floor edge, corner radii of 60 to 90 mm, the rolled rim bead of 14 mm, the 22 mm dent in the right wall and the front lip bent down by 14 mm; the frame as bent 32 mm tubes (handles with their bend, the left one bent down, the mitred nose bow), the 27 mm leg bows, the 25 mm struts, the 10 mm brace rod bowed by 14 mm (declared slender), the axle brackets drawn 8 mm thick, the 20 mm axle with nuts, eight bolt heads, the grips of 38 mm with two tape wraps each; the wheel as tyre with rounded shoulders, pressed rim with flanges and dished disc, hub and valve. Tubes are solid bars: only their outer surface is meant.",
        "Körper 1:50 für 7,5 mm: die Mulde als eine geschlossene 1,2-mm-Schale mit gerundeter Bodenkante, Eckradien von 60 bis 90 mm, dem gerollten Randwulst von 14 mm, der 22-mm-Delle in der rechten Wand und der um 14 mm heruntergebogenen Vorderkante; der Rahmen als gebogene 32-mm-Rohre (Holme mit ihrem Knick, der linke verbogen, der auf Gehrung gesetzte Kippbügel), die 27-mm-Stützbügel, die 25-mm-Streben, die um 14 mm durchgebogene 10-mm-Strebe (als schlank deklariert), die Achshalter 8 mm dick gezeichnet, die 20-mm-Achse mit Muttern, acht Schraubenköpfe, die 38-mm-Griffe mit je zwei Bandwicklungen; das Rad als Reifen mit gerundeten Schultern, Pressfelge mit Hörnern und gekröpfter Scheibe, Nabe und Ventil. Rohre sind Vollstäbe: gemeint ist nur ihre Außenfläche.",
    ), t(
        "Thermal 1:50: every body solid is the surface of its region. Structure 1:50: the tubes, the tray, the rim, the tyre and the axle are the members, brackets, bolts and hub the joints, one mass marker per bone; no support is permanent, every pose names its own contacts.",
        "Thermik 1:50: jeder Körper ist die Fläche seiner Region. Tragwerk 1:50: Rohre, Mulde, Felge, Reifen und Achse sind die Stäbe, Achshalter, Schrauben und Nabe die Knoten, je Knochen ein Massenmarker; kein Auflager ist dauerhaft, jede Pose nennt ihre eigenen Kontakte.",
    )],
    100: [t(
        "Body 1:100 for 15 mm, drawn anew: the tray as a shell of four rings with a plain 16 mm rim roll (dent and bent lip are below 15 mm), the tubes at their true 32, 27 and 25 mm with the handle bend, the bent left handle and a mitred nose, the brackets thickened to 15 mm, the axle, the grips over the last 0.12 m; tyre with one shoulder facet, rim and hub turned as one centre. Brace rod, nuts, bolts, tape and valve are left out.",
        "Körper 1:100 für 15 mm, neu gezeichnet: die Mulde als Schale aus vier Ringen mit schlichtem 16-mm-Randwulst (Delle und verbogene Kante liegen unter 15 mm), die Rohre in wahren 32, 27 und 25 mm mit Holmknick, verbogenem linkem Holm und Gehrungsnase, die Achshalter auf 15 mm verstärkt, die Achse, die Griffe auf den letzten 0,12 m; Reifen mit einer Schulterfase, Felge und Nabe als ein gedrehtes Mittelstück. Strebe, Muttern, Schrauben, Band und Ventil entfallen.",
    ), t(
        "Thermal and structure 1:100 use the body solids of this scale; the mass markers are ellipsoids of 50 x 70 x 50 mm.",
        "Thermik und Tragwerk 1:100 nutzen die Körper dieses Maßstabs; die Massenmarker sind Ellipsoide von 50 x 70 x 50 mm.",
    )],
    200: [t(
        "Body 1:200 for 30 mm, drawn anew: the tray as floor and rim outline joined by plane walls, still hollow so that the plan shows the trough; the 32 mm tubes at their true section with the handle bend, the legs as V of 30 mm bars (27 mm widened by 3 mm), the struts at 30 mm (25 mm widened by 5 mm), a 30 mm axle in brackets drawn 30 mm thick, the grips of 38 mm; the wheel as a tyre ring with chamfered tread around a flat centre disc.",
        "Körper 1:200 für 30 mm, neu gezeichnet: die Mulde als Boden- und Randumriss mit ebenen Wänden, weiterhin hohl, damit der Grundriss den Trog zeigt; die 32-mm-Rohre im wahren Querschnitt mit Holmknick, die Stützen als V aus 30-mm-Stäben (27 mm um 3 mm verbreitert), die Streben mit 30 mm (25 mm um 5 mm verbreitert), eine 30-mm-Achse in 30 mm dick gezeichneten Achshaltern, die 38-mm-Griffe; das Rad als Reifenring mit gefaster Lauffläche um eine flache Mittelscheibe.",
    ), t(
        "Thermal and structure 1:200 use the body solids of this scale; the mass markers are blocks of 50 x 50 x 60 mm.",
        "Thermik und Tragwerk 1:200 nutzen die Körper dieses Maßstabs; die Massenmarker sind Blöcke von 50 x 50 x 60 mm.",
    )],
    500: [t(
        "Minimal: body 1:500 for 75 mm, a few masses that keep the outline of a wheelbarrow at 2.9 mm of paper: the tray as one closed eight-sided wedge from floor to rim, the wheel as a 0.10 m tyre ring around a 0.08 m centre disc, one bar per side from the grip to the axle widened from 32 to 75 mm (its rear 0.16 m is the grip) and one vertical leg per side widened from 27 to 75 mm. A 75 mm axle bar joins wheel and handles. Nose bow, struts and brackets lie inside these masses or below 75 mm and are left out.",
        "Minimal: Körper 1:500 für 75 mm, wenige Massen, die bei 2,9 mm Papier den Umriss einer Schubkarre halten: die Mulde als ein geschlossener achtseitiger Keil vom Boden bis zum Rand, das Rad als 0,10 m breiter Reifenring um eine 0,08 m breite Mittelscheibe, je Seite ein Stab vom Griff zur Achse, von 32 auf 75 mm verbreitert (seine hinteren 0,16 m sind der Griff), und je Seite eine senkrechte Stütze, von 27 auf 75 mm verbreitert. Ein 75-mm-Achsstab verbindet Rad und Holme. Kippbügel, Streben und Achshalter liegen in diesen Massen oder unter 75 mm und entfallen.",
    ), t(
        "Thermal 1:500 uses these masses; the closed tray counts its lid instead of its inside. Structure 1:500: handles, legs, tray and wheel as members, the axle bar and 75 mm mass markers.",
        "Thermik 1:500 nutzt diese Massen; die geschlossene Mulde zählt ihren Deckel statt ihrer Innenseite. Tragwerk 1:500: Holme, Stützen, Mulde und Rad als Stäbe, der Achsstab und 75-mm-Massenmarker.",
    )],
}

DECISIONS = {
    50: {
        "silhouette": t("Side elevation 29 x 13.6 mm: the wedge of the tray with rim bead, dent and bent lip over the sloping handle tube with its bend, the leg bow with its worn foot, the strut, the axle bracket and the wheel with tyre shoulders, rim flange, dished disc and hub. Front: the front wall of the tray with floor edge, corner creases and bent lip over the nose bow and the tyre seen edge-on between the struts, the legs behind. Plan: the rounded tray outline with inner rim, floor edge, corner creases and crust, the handles splaying out to the taped grips, the bow under the lip.", "Seitenansicht 29 x 13,6 mm: der Keil der Mulde mit Randwulst, Delle und verbogener Kante über dem geneigten Holmrohr mit seinem Knick, der Stützbügel mit abgeschliffenem Fuß, die Strebe, der Achshalter und das Rad mit Reifenschultern, Felgenhorn, gekröpfter Scheibe und Nabe. Vorderansicht: die Vorderwand der Mulde mit Bodenkante, Eckkanten und verbogener Kante über Kippbügel und stirnseitig gesehenem Reifen zwischen den Streben, dahinter die Stützen. Draufsicht: der gerundete Muldenumriss mit Innenrand, Bodenkante, Eckkanten und Kruste, die zu den umwickelten Griffen auseinanderlaufenden Holme, der Bügel unter der Kante."),
        "retained": t("Tray, both handles, nose bow, both leg bows, brace rod, struts, brackets, axle with nuts, bolts, grips with tape, tyre, rim, hub and valve.", "Mulde, beide Holme, Kippbügel, beide Stützbügel, Strebe, Vorderstreben, Achshalter, Achse mit Muttern, Schrauben, Griffe mit Band, Reifen, Felge, Nabe und Ventil."),
        "merged": t("Nothing is merged: every part is drawn as the outline of its own solids.", "Nichts ist zusammengefasst: jedes Teil ist als Umriss seiner eigenen Körper gezeichnet."),
        "omitted": t("Weld seams, the bearing, the rim wire inside the bead and the split pins of the axle are below 7.5 mm.", "Schweißnähte, das Lager, der Randdraht im Wulst und die Splinte der Achse liegen unter 7,5 mm."),
        "thinElements": t("The 10 mm brace rod is drawn at its true width; the 1.2 mm tray sheet appears only as the outline of the shell.", "Die 10-mm-Strebe ist in wahrer Breite gezeichnet; das 1,2-mm-Muldenblech erscheint nur als Umriss der Schale."),
        "hatching": t("A rust stipple on the tray floor in plan and on the front wall in the front view; rust runs, scrapes, crust, tread and tape turns are single texture lines of 0.13 mm.", "Eine Rostpunktierung auf dem Muldenboden im Grundriss und auf der Vorderwand in der Vorderansicht; Rostläufer, Schrammen, Kruste, Profil und Bandwindungen sind einzelne Texturlinien von 0,13 mm."),
        "styles": t("Tones: galvanised tray light grey, green frame dark, tyre near black, rim light, grips dark; texture lines carry the traces of use.", "Töne: verzinkte Mulde hellgrau, grüner Rahmen dunkel, Reifen fast schwarz, Felge hell, Griffe dunkel; Texturlinien tragen die Gebrauchsspuren."),
        "overlays": t("Thermal regions: tray, frame, tyre, rim and grips; forces at the tyre, the feet, the grips and the load centre.", "Thermische Regionen: Mulde, Rahmen, Reifen, Felge und Griffe; Kräfte an Reifen, Füßen, Griffen und Lastschwerpunkt."),
    },
    100: {
        "silhouette": t("Side elevation 14.5 x 6.8 mm: tray wedge with rim roll, handle tube with its bend, leg bow, strut, bracket and wheel with rim circle and hub. Front: tray front wall with floor edge over bow, tyre and struts. Plan: tray outline with inner rim and floor edge, splayed handles with grips.", "Seitenansicht 14,5 x 6,8 mm: Muldenkeil mit Randwulst, Holmrohr mit Knick, Stützbügel, Strebe, Achshalter und Rad mit Felgenkreis und Nabe. Vorderansicht: Muldenvorderwand mit Bodenkante über Bügel, Reifen und Streben. Draufsicht: Muldenumriss mit Innenrand und Bodenkante, gespreizte Holme mit Griffen."),
        "retained": t("Tray, handles, nose bow, leg bows, struts, brackets, axle, grips, tyre and rim with hub; the dent as one line.", "Mulde, Holme, Kippbügel, Stützbügel, Streben, Achshalter, Achse, Griffe, Reifen und Felge mit Nabe; die Delle als eine Linie."),
        "merged": t("Rim and hub are one turned centre; the mitre of the nose bow replaces its bends.", "Felge und Nabe sind ein gedrehtes Mittelstück; die Gehrung des Kippbügels ersetzt seine Bögen."),
        "omitted": t("Brace rod, nuts, bolts, tape wraps, valve, bent lip, rust and crust are below 15 mm.", "Strebe, Muttern, Schrauben, Bandwicklungen, Ventil, verbogene Kante, Rost und Kruste liegen unter 15 mm."),
        "thinElements": t("The tray sheet appears as the outline of the shell; the brackets are thickened to 15 mm.", "Das Muldenblech erscheint als Umriss der Schale; die Achshalter sind auf 15 mm verstärkt."),
        "hatching": t("The rust stipple on the tray floor in plan and on the front wall in the front view.", "Die Rostpunktierung auf dem Muldenboden im Grundriss und auf der Vorderwand in der Vorderansicht."),
        "styles": t("Tones as at 1:50; detail lines only for rim, hub, floor edge and inner rim.", "Töne wie bei 1:50; Detaillinien nur für Felge, Nabe, Bodenkante und Innenrand."),
        "overlays": t("The five thermal regions and the forces as at 1:50.", "Die fünf thermischen Regionen und die Kräfte wie bei 1:50."),
    },
    200: {
        "silhouette": t("Side elevation 7.3 x 3.4 mm: tray wedge, handle with bend, V leg, strut and wheel. Front: tray front wall over wheel and struts. Plan: tray outline with inner rim, splayed handles.", "Seitenansicht 7,3 x 3,4 mm: Muldenkeil, Holm mit Knick, V-Stütze, Strebe und Rad. Vorderansicht: Muldenvorderwand über Rad und Streben. Draufsicht: Muldenumriss mit Innenrand, gespreizte Holme."),
        "retained": t("Tray, handles, nose bow, legs, struts, axle, grips, tyre and centre disc.", "Mulde, Holme, Kippbügel, Stützen, Streben, Achse, Griffe, Reifen und Mittelscheibe."),
        "merged": t("Each leg bow is a V; rim and hub are one disc.", "Jeder Stützbügel ist ein V; Felge und Nabe sind eine Scheibe."),
        "omitted": t("Rim roll, dent, floor edge and everything below 30 mm.", "Randwulst, Delle, Bodenkante und alles unter 30 mm."),
        "thinElements": t("Legs and struts are widened to 30 mm (0.15 mm of paper); the 32 mm tubes are true.", "Stützen und Streben sind auf 30 mm verbreitert (0,15 mm Papier); die 32-mm-Rohre sind wahr."),
        "hatching": t("No hatch.", "Keine Schraffur."),
        "styles": t("Tones only; one detail line for the inner rim in plan.", "Nur Töne; eine Detaillinie für den Innenrand im Grundriss."),
        "overlays": t("Regions as merged tones; forces as at 1:50.", "Regionen als Töne; Kräfte wie bei 1:50."),
    },
    500: {
        "silhouette": t("Side elevation 2.9 x 1.4 mm: the tray wedge, the wheel disc under its nose, one handle bar running back to the grip and one leg. Front and plan the same six masses.", "Seitenansicht 2,9 x 1,4 mm: der Muldenkeil, die Radscheibe unter seiner Nase, ein Holmstab nach hinten zum Griff und eine Stütze. Vorderansicht und Draufsicht dieselben sechs Massen."),
        "retained": t("Tray, wheel, two handles with grips and two legs.", "Mulde, Rad, zwei Holme mit Griffen und zwei Stützen."),
        "merged": t("Handle tube, nose and grip are one bar per side; the leg bow is one post; tyre and rim one wheel.", "Holmrohr, Nase und Griff sind ein Stab je Seite; der Stützbügel ist ein Pfosten; Reifen und Felge ein Rad."),
        "omitted": t("Nose bow, struts, axle, brackets, the hollow of the tray and every trace of use.", "Kippbügel, Streben, Achse, Achshalter, die Höhlung der Mulde und jede Gebrauchsspur."),
        "thinElements": t("Handles are widened from 32 to 75 mm and legs from 27 to 75 mm (0.15 mm of paper) so that they print; this is stated in the volume decisions.", "Holme sind von 32 auf 75 mm und Stützen von 27 auf 75 mm verbreitert (0,15 mm Papier), damit sie drucken; das steht in den Volumenentscheidungen."),
        "hatching": t("No hatch.", "Keine Schraffur."),
        "styles": t("Tones only.", "Nur Töne."),
        "overlays": t("Regions as tones of the six masses.", "Regionen als Töne der sechs Massen."),
    },
}

HATCH = t("Rust stipple", "Rostpunktierung")
