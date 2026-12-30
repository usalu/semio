"""📚 The words and physics of the used active chilled beams: decisions, materials, provenance, thermal and structural model, rig, poses and clips; executed inside the generator next to it."""


def D(silhouette, retained, merged, omitted, thin, hatching, styles, overlays):
    """📝 The eight decisions of one representation, each a pair of English and German sentences."""
    keys = ["silhouette", "retained", "merged", "omitted", "thinElements", "hatching", "styles", "overlays"]
    return {k: T(*v) for k, v in zip(keys, [silhouette, retained, merged, omitted, thin, hatching, styles, overlays])}


STYLES_2D = ("Realistic, monochrome: white coated sheet light, galvanised parts mid grey, copper and plastic caps dark; difference reads through tone and hatch only.",
             "Realistisch, einfarbig: weiß beschichtetes Blech hell, verzinkte Teile mittelgrau, Kupfer und Kunststoffkappen dunkel; Unterschiede lesen sich nur über Ton und Schraffur.")
OVERLAYS_2D = ("Thermal view: the coil packs take the chilled-water temperature, the plena the primary air, casing and plates stay near room air; four slot jets leave the faces when reinstalled. Forces: bearer contacts when stored, bracket pins when lifted and hung.",
               "Thermische Ansicht: die Registerpakete nehmen die Kaltwassertemperatur an, die Luftkästen die Primärluft, Gehäuse und Platten bleiben nahe der Raumluft; eingebaut verlassen vier Schlitzstrahlen die Sichtflächen. Kräfte: Kantholzkontakte bei Lagerung, Gelenke an den Haltern beim Heben und Hängen.")

DECISIONS_2D = {
    50: D(
        ("Side elevation, 14 x 22 mm on paper, looking at the connection ends: two casing sections of 600 x 210 mm lying face up, the lower on two bearers, 80 mm foam blocks between them, each end with its DN 125 spigot and two capped copper stubs, the cut rods standing down from the side brackets; the front plate of the upper beam leans open at 100 degrees on its hinge. Front, 61 x 22 mm: the long sides of both beams with the open plate as a perforated field of 3.0 x 0.53 m above them. Plan, 14 x 61 mm: the open face of the upper beam with coil, guide plates and flanges, the leaning plate as a strip along the hinge side.",
         "Seitenansicht, auf Papier 14 x 22 mm, auf die Anschlussenden gesehen: zwei Gehäusequerschnitte 600 x 210 mm mit der Sichtseite nach oben, der untere auf zwei Kanthölzern, dazwischen 80 mm Schaumstoffklötze, jedes Ende mit Stutzen DN 125 und zwei verschlossenen Kupferstutzen, die abgeschnittenen Gewindestangen stehen von den seitlichen Haltern nach unten; die Frontplatte des oberen Balkens lehnt 100 Grad geöffnet an ihrem Scharnier. Vorderansicht, 61 x 22 mm: die Längsseiten beider Balken, darüber die offene Platte als Lochfeld 3,0 x 0,53 m. Grundriss, 14 x 61 mm: die offene Sichtseite des oberen Balkens mit Register, Leitblechen und Flanschen, die lehnende Platte als Streifen an der Scharnierseite."),
        ("Every part at its true size: folded casing of 0.8 mm sheet with 30 mm face flanges, end caps, plenum 220 x 130 mm, guide plates, fin pack 280 x 45 x 2720 mm with ten 12 mm tubes, headers, five return bends, two 15 mm stubs with caps, spigot with lip seal, four brackets with nuts and cut M8 rods per beam, three hinge barrels, plate tray with 18 mm folds and six discharge slots of 18 x 920 mm.",
         "Jedes Teil in wahrer Größe: gekantetes Gehäuse aus 0,8 mm Blech mit 30 mm Sichtflanschen, Stirnbleche, Luftkasten 220 x 130 mm, Leitbleche, Lamellenpaket 280 x 45 x 2720 mm mit zehn Rohren 12 mm, Sammler, fünf Umlenkbögen, zwei Stutzen 15 mm mit Kappen, Stutzen mit Lippendichtung, je Balken vier Halter mit Muttern und abgeschnittenen Gewindestangen M8, drei Scharnierhülsen, Plattenwanne mit 18 mm Kantungen und sechs Ausblasschlitzen 18 x 920 mm."),
        ("Nothing is merged; the 907 fins of a coil are one pack with a line hatch at the fin direction.",
         "Nichts ist zusammengefasst; die 907 Lamellen eines Registers sind ein Paket mit Linienschraffur in Lamellenrichtung."),
        ("The 4 mm perforation is a dot hatch, not holes; the two rows of 59 induction nozzles sit inside on the plenum and are modelled in 3D only; quarter-turn latches and rivets of the caps are strokes.",
         "Die 4 mm Lochung ist eine Punktschraffur, keine Löcher; die zwei Reihen von 59 Induktionsdüsen sitzen innen am Luftkasten und sind nur in 3D modelliert; Vierteldrehverschlüsse und Niete der Stirnbleche sind Striche."),
        ("Sheets of 0.8 mm are drawn at their true section and read through their outline pen; the leaning plate shows its 18 mm fold in the side elevation.",
         "Bleche von 0,8 mm sind im wahren Querschnitt gezeichnet und lesen sich über ihren Umrissstift; die lehnende Platte zeigt in der Seitenansicht ihre 18 mm Kantung."),
        ("Dots for the perforated plate, lines across the beam for the fins, crossed lines for the patch of bent fins, 45 degree lines for the end grain of the bearers, stipple for the foam; the dust is no hatch but runs of drawn strokes, square to the slots and down the casing sides.",
         "Punkte für die Lochplatte, Linien quer zum Balken für die Lamellen, Kreuzlinien für die Stelle mit verbogenen Lamellen, 45-Grad-Linien für das Hirnholz der Kanthölzer, Punktierung für den Schaumstoff; der Schmutz ist keine Schraffur, sondern gezeichnete Strichfolgen quer zu den Schlitzen und an den Gehäuseseiten abwärts."),
        STYLES_2D, OVERLAYS_2D),
    100: D(
        ("The same three views at half size (7 x 11, 31 x 11, 7 x 31 mm): two sections on bearers and foam, spigots and stubs at the connection ends, the plate leaning open; the open face shows the coil between the guide plates.",
         "Dieselben drei Ansichten in halber Größe (7 x 11, 31 x 11, 7 x 31 mm): zwei Querschnitte auf Kanthölzern und Schaumstoff, Stutzen an den Anschlussenden, die Platte lehnt offen; die offene Sichtseite zeigt das Register zwischen den Leitblechen."),
        ("Casing, caps, plenum, guide plates, coil pack, spigot, pipe stubs, brackets and rods, both plates.",
         "Gehäuse, Stirnbleche, Luftkasten, Leitbleche, Registerpaket, Stutzen, Rohrstutzen, Halter und Stangen, beide Platten."),
        ("Fins, tubes, headers and bends are one coil block of 290 x 45 x 2780 mm; each pipe stub with its cap is one 20 mm cylinder; each plate with its folds is one 18 mm tray; rod, nut and bracket are a 15 mm block with a 15 mm stub.",
         "Lamellen, Rohre, Sammler und Bögen sind ein Registerblock 290 x 45 x 2780 mm; jeder Rohrstutzen mit Kappe ist ein Zylinder von 20 mm; jede Platte mit ihren Kantungen ist eine Wanne von 18 mm; Stange, Mutter und Halter sind ein Block von 15 mm mit einem Stummel von 15 mm."),
        ("Nozzles, lip seal, hinge barrels, tube sheets, type plate and the bent fins are below 15 mm and left out; the six slots per plate are two long slots.",
         "Düsen, Lippendichtung, Scharnierhülsen, Rohrböden, Typenschild und die verbogenen Lamellen liegen unter 15 mm und entfallen; die sechs Schlitze je Platte sind zwei lange Schlitze."),
        ("Sheets keep their 0.8 mm; the plate is drawn as its 18 mm tray, which prints up to 1:120, beyond that as a line of the body pen.",
         "Bleche behalten ihre 0,8 mm; die Platte ist als ihre 18 mm Wanne gezeichnet, die bis 1:120 druckt, darüber als Linie des Körperstifts."),
        ("No hatches at this scale; tones alone separate plate, coil and galvanised parts.",
         "Keine Schraffuren in diesem Maßstab; allein die Töne trennen Platte, Register und verzinkte Teile."),
        STYLES_2D, OVERLAYS_2D),
    200: D(
        ("Three views of 3.6 x 5.6, 15 x 5.6 and 3.6 x 15 mm: two open shells stacked with foam between, the leaning plate, the spigots as short tubes at one end.",
         "Drei Ansichten von 3,6 x 5,6, 15 x 5,6 und 3,6 x 15 mm: zwei offene Schalen mit Schaumstoff dazwischen gestapelt, die lehnende Platte, die Stutzen als kurze Rohre an einem Ende."),
        ("Shell with 30 mm flanges, end caps, coil pack, plate, spigot and four bracket blocks per beam; bearers and foam blocks.",
         "Schale mit 30 mm Flanschen, Stirnbleche, Registerpaket, Platte, Stutzen und vier Halterblöcke je Balken; Kanthölzer und Schaumstoffklötze."),
        ("Coil pack 300 x 30 mm and plate 30 mm thick, so both still print; bracket, nut and cut rod are one block of 30 x 60 x 60 mm.",
         "Registerpaket 300 x 30 mm und Platte 30 mm dick, damit beide noch drucken; Halter, Mutter und abgeschnittene Stange sind ein Block von 30 x 60 x 60 mm."),
        ("Plenum, guide plates and pipe stubs are hidden or below 30 mm and left out.",
         "Luftkasten, Leitbleche und Rohrstutzen sind verdeckt oder unter 30 mm und entfallen."),
        ("The plate is widened to 30 mm, the shell keeps its true sheet.",
         "Die Platte ist auf 30 mm verbreitert, die Schale behält ihr wahres Blech."),
        ("No hatches.", "Keine Schraffuren."),
        STYLES_2D, OVERLAYS_2D),
    500: D(
        ("Three views of 1.4 x 2.2, 6.2 x 2.2 and 1.4 x 6.2 mm: two filled blocks of 600 x 210 mm with a gap of 80 mm, the open plate as a slab leaning from the upper edge, on two bearers.",
         "Drei Ansichten von 1,4 x 2,2, 6,2 x 2,2 und 1,4 x 6,2 mm: zwei gefüllte Blöcke 600 x 210 mm mit 80 mm Abstand, die offene Platte als Scheibe, die von der Oberkante weg lehnt, auf zwei Kanthölzern."),
        ("Two beam blocks, the leaning plate, two spigot stubs, two bearers, two foam blocks.",
         "Zwei Balkenblöcke, die lehnende Platte, zwei Stutzenstummel, zwei Kanthölzer, zwei Schaumstoffklötze."),
        ("Casing, plenum, coil and the closed lower plate are one block per beam; the open face of the upper beam is closed.",
         "Gehäuse, Luftkasten, Register und die geschlossene untere Platte sind ein Block je Balken; die offene Sichtseite des oberen Balkens ist geschlossen."),
        ("Brackets, rods, pipe stubs and flanges are below 75 mm and left out.",
         "Halter, Stangen, Rohrstutzen und Flansche liegen unter 75 mm und entfallen."),
        ("Widened to print (body pen 0.18 mm): the plate from 18 to 75 mm, the spigot from 125 x 60 to 140 x 75 mm, bearers and foam blocks from 80 and 100 to 150 mm along the beam.",
         "Zum Drucken verbreitert (Körperstift 0,18 mm): die Platte von 18 auf 75 mm, der Stutzen von 125 x 60 auf 140 x 75 mm, Kanthölzer und Schaumstoffklötze von 80 und 100 auf 150 mm in Balkenrichtung."),
        ("No hatches.", "Keine Schraffuren."),
        STYLES_2D, OVERLAYS_2D),
}

DECISIONS_3D = {
    50: [
        T("Body: each casing one folded 0.8 mm sheet (back, two sides, two 30 mm face flanges) with two end caps, the connection cap pierced for spigot and pipes; inside the hollow plenum 220 x 130 mm with 59 nozzles of 12 mm on each side, two inclined guide plates, the fin pack with ten copper tubes, two headers, five return bends and two tube sheets; outside the hollow DN 125 spigot with its lip seal, two capped 15 mm stubs, four brackets with nuts and cut M8 rods, three hinge barrels and a blank type plate.",
          "Körper: jedes Gehäuse ein gekantetes 0,8 mm Blech (Rücken, zwei Seiten, zwei 30 mm Sichtflansche) mit zwei Stirnblechen, das Anschlussblech für Stutzen und Rohre gelocht; innen der hohle Luftkasten 220 x 130 mm mit je 59 Düsen von 12 mm pro Seite, zwei schräge Leitbleche, das Lamellenpaket mit zehn Kupferrohren, zwei Sammlern, fünf Umlenkbögen und zwei Rohrböden; außen der hohle Stutzen DN 125 mit Lippendichtung, zwei verschlossene Stutzen 15 mm, vier Halter mit Muttern und abgeschnittenen Stangen M8, drei Scharnierhülsen und ein leeres Typenschild."),
        T("Plates: a sheet with six real discharge slots and four 18 mm folds; the lower one lies in its face, the upper one turns on its own bone and rests open at 100 degrees against the hinge stop. The perforation is a material, not holes. The bent fins of the upper coil are two texture sheets on the pack, the dust streaks tapered texture sheets beside the slots, on the room face of both plates and on the coil face of the open one.",
          "Platten: ein Blech mit sechs echten Ausblasschlitzen und vier 18 mm Kantungen; die untere liegt in ihrer Sichtfläche, die obere dreht an ihrem eigenen Knochen und ruht 100 Grad geöffnet am Scharnieranschlag. Die Lochung ist ein Material, keine Löcher. Die verbogenen Lamellen des oberen Registers sind zwei Texturflächen auf dem Paket, die Schmutzfahnen spitz auslaufende Texturflächen neben den Schlitzen, auf der Raumseite beider Platten und auf der Registerseite der offenen."),
        T("Thermal: the casing of each beam is its closed envelope, the plate a sheet on it (the upper one on its hinge bone), coil pack and plenum lie inside; four patches mark the slot jets. Structure: the casing sheets and the plate as members, bearing pads on bearers and foam, the hinge, centres of mass.",
          "Thermisch: das Gehäuse jedes Balkens ist seine geschlossene Hülle, die Platte ein Blech darauf (die obere an ihrem Scharnierknochen), Registerpaket und Luftkasten liegen innen; vier Flächen markieren die Schlitzstrahlen. Tragwerk: die Gehäusebleche und die Platte als Stäbe, Auflagerflächen auf Kanthölzern und Schaumstoff, das Scharnier, Massenschwerpunkte."),
    ],
    100: [
        T("Body for 15 mm: casing sheet, caps (the spigot hole kept), hollow plenum and guide plates stay at their true gauge as declared sheets; the coil is one block of 290 x 45 x 2780 mm, each pipe stub one 20 mm cylinder, each plate an 18 mm tray with one long slot of 18 x 2880 mm on each side in place of three, each bracket a 15 mm block with a 15 mm rod stub. Nozzles, seal, hinges, tube sheets and type plate are left out.",
          "Körper für 15 mm: Gehäuseblech, Stirnbleche (das Stutzenloch bleibt), hohler Luftkasten und Leitbleche behalten als erklärte Bleche ihre wahre Dicke; das Register ist ein Block 290 x 45 x 2780 mm, jeder Rohrstutzen ein Zylinder von 20 mm, jede Platte eine 18 mm Wanne mit je einem langen Schlitz 18 x 2880 mm pro Seite statt dreien, jeder Halter ein 15 mm Block mit 15 mm Stangenstummel. Düsen, Dichtung, Scharniere, Rohrböden und Typenschild entfallen."),
        T("Minimal: the thermal and structural lists are already the fewest solids that keep every region, member, bearing and centre of mass (two envelopes, two plates, two coils, two plena, four jet patches; seven members); pads and patches are 15 mm.", "Minimal: die thermische und die Tragwerksliste sind bereits die wenigsten Körper, die jede Region, jeden Stab, jedes Auflager und jeden Schwerpunkt behalten (zwei Hüllen, zwei Platten, zwei Register, zwei Luftkästen, vier Strahlflächen; sieben Stäbe); Auflager und Strahlflächen haben 15 mm."),
    ],
    200: [
        T("Body for 30 mm: the open casing sheet with its 30 mm flanges and two caps, a coil pack of 300 x 30 mm, the plate 30 mm thick with one long slot on each side, the hollow spigot, four bracket blocks of 30 x 60 x 60 mm that take in nut and rod. Plenum, guide plates and pipe stubs are left out.",
          "Körper für 30 mm: das offene Gehäuseblech mit seinen 30 mm Flanschen und zwei Stirnblechen, ein Registerpaket 300 x 30 mm, die Platte 30 mm dick mit je einem langen Schlitz pro Seite, der hohle Stutzen, vier Halterblöcke 30 x 60 x 60 mm, die Mutter und Stange aufnehmen. Luftkasten, Leitbleche und Rohrstutzen entfallen."),
        T("Minimal: the thermal and structural lists keep the envelopes, packs, plena, members and bearings of the finer scales, the fewest that hold every region and bone; pads and patches are 30 mm.", "Minimal: die thermische und die Tragwerksliste behalten Hüllen, Pakete, Luftkästen, Stäbe und Auflager der feineren Maßstäbe, die wenigsten, die jede Region und jeden Knochen halten; Auflager und Strahlflächen haben 30 mm."),
    ],
    500: [
        T("Body for 75 mm: one block of 600 x 210 x 3000 mm per beam, the open plate a slab of 75 mm on its hinge bone, each spigot a stub of 140 x 75 mm, bearers and foam blocks widened to 150 mm along the beam. The model is minimal: nine solids.",
          "Körper für 75 mm: ein Block 600 x 210 x 3000 mm je Balken, die offene Platte eine Scheibe von 75 mm an ihrem Scharnierknochen, jeder Stutzen ein Stummel 140 x 75 mm, Kanthölzer und Schaumstoffklötze in Balkenrichtung auf 150 mm verbreitert. Das Modell ist minimal: neun Körper."),
        T("Minimal: thermal and structure keep envelope, plate, coil (75 mm thick) and plenum per beam, with the members and bearings of the rig.", "Minimal: Thermik und Tragwerk behalten Hülle, Platte, Register (75 mm dick) und Luftkasten je Balken, mit den Stäben und Auflagern des Rigs."),
    ],
}

PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5},
        100: {"body": 0.25, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.35},
        200: {"body": 0.18, "detail": 0.13, "texture": None, "glazing": None, "ground": 0.25},
        500: {"body": 0.18, "detail": None, "texture": None, "glazing": None, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
HATCHES_50 = [
    {"id": "end-grain", "title": T("Sawn end grain of the softwood bearers", "Gesägtes Hirnholz der Nadelholz-Kanthölzer"), "pattern": "lines", "angleDeg": 45, "spacingMm": 0.5, "penMm": 0.1},
    {"id": "foam-cells", "title": T("Closed-cell polyethylene foam", "Geschlossenzelliger Polyethylenschaum"), "pattern": "stipple", "angleDeg": 0, "spacingMm": 0.5, "penMm": 0.1},
    {"id": "perforation", "title": T("Perforated sheet, 4 mm holes at 8 mm pitch", "Lochblech, Löcher 4 mm in 8 mm Teilung"), "pattern": "dots", "angleDeg": 60, "spacingMm": 0.5, "penMm": 0.1},
    {"id": "fins", "title": T("Aluminium fins across the beam, 3 mm pitch", "Aluminiumlamellen quer zum Balken, 3 mm Teilung"), "pattern": "lines", "angleDeg": 0, "spacingMm": 0.4, "penMm": 0.1},
    {"id": "bent-fins", "title": T("Fins pressed flat by a careless hand", "Von unachtsamer Hand flachgedrückte Lamellen"), "pattern": "cross", "angleDeg": 30, "spacingMm": 0.4, "penMm": 0.1},
]


def representation(scale, geometry):
    """🖨 The authored representation of one scale."""
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": RANGES[scale][0], "maxDenominator": RANGES[scale][1]}, "pens": PENS[scale],
            "hatches": HATCHES_50 if scale == 50 else [], "geometry": geometry, "decisions": DECISIONS_2D[scale]}


SUMMARY = T(
    f"Two dismantled active chilled beams of an office ceiling as a component exchange offers them: each a white coated sheet-steel casing of 3.0 x 0.6 x 0.21 m with a primary-air plenum and two rows of induction nozzles, a horizontal cooling coil of copper tubes in aluminium fins, a DN 125 primary-air spigot and two capped 15 mm chilled-water stubs at one end, and a perforated front plate with six discharge slots. They lie face up, stacked on two softwood bearers with foam blocks between them; the front plate of the upper beam is hinged open to its stop at 100 degrees and shows the coil with a hand-sized patch of flattened fins. The M8 suspension rods are cut off 50 mm above the four side brackets of each beam, dust streaks follow the discharge slots, a remnant of aluminium tape sticks to each spigot and the type plates are blank. Drained, {M_BEAM:.0f} kg each, {M_TOTAL:.0f} kg with bearers and foam. Poses: stored with the plate open or closed, the upper beam lifted by its brackets, both reinstalled below a slab with the faces at 2.7 m, inducing room air and blowing {MIX_C:.1f} degC mixed air along the ceiling, switched off, and opened for cleaning.",
    f"Zwei ausgebaute aktive Kühlbalken einer Bürodecke, wie eine Bauteilbörse sie anbietet: jeder ein weiß beschichtetes Stahlblechgehäuse 3,0 x 0,6 x 0,21 m mit Primärluftkasten und zwei Reihen Induktionsdüsen, einem liegenden Kühlregister aus Kupferrohren in Aluminiumlamellen, einem Primärluftstutzen DN 125 und zwei verschlossenen Kaltwasserstutzen 15 mm an einem Ende und einer gelochten Frontplatte mit sechs Ausblasschlitzen. Sie liegen mit der Sichtseite nach oben auf zwei Nadelholz-Kanthölzern gestapelt, dazwischen Schaumstoffklötze; die Frontplatte des oberen Balkens ist bis zum Anschlag bei 100 Grad aufgeklappt und zeigt das Register mit einer handgroßen Stelle flachgedrückter Lamellen. Die Gewindestangen M8 sind 50 mm über den vier seitlichen Haltern jedes Balkens abgeschnitten, Schmutzfahnen folgen den Ausblasschlitzen, an jedem Stutzen klebt ein Rest Aluminiumband, die Typenschilder sind leer. Entleert, je {M_BEAM:.0f} kg, mit Kanthölzern und Schaumstoff {M_TOTAL:.0f} kg. Posen: gelagert mit offener oder geschlossener Platte, der obere Balken an seinen Haltern gehoben, beide unter einer Decke wieder eingebaut mit den Sichtflächen auf 2,7 m, Raumluft induzierend und {MIX_C:.1f} °C warme Mischluft an der Decke entlang ausblasend, abgeschaltet und zur Reinigung geöffnet.")

PROVENANCE = {
    "author": "Semio staffage component authors (used and reclaimed completion, row 63)", "method": "handcrafted", "created": "2026-12-24",
    "references": [
        {"id": "en-15116", "citation": "EN 15116:2008 Ventilation in buildings, chilled beams, testing and rating of active chilled beams (primary air flow, induction, water-side cooling capacity at a temperature difference between room and mean water)."},
        {"id": "rehva-5", "citation": "Virta (ed.): Chilled Beam Application Guidebook, REHVA Guidebook No. 5, 2004 (construction of active beams: plenum, nozzles, coil, discharge slots; primary air of 1.5 to 3 l/s per m2, chilled water flow 14 to 18 degC, capacities of 250 to 450 W/m)."},
        {"id": "chilled-beam-catalogues", "citation": "Catalogue data of active chilled beams of European manufacturers of the 1990s to 2010s for exposed and grid-ceiling mounting: casings 593 to 600 mm wide, 190 to 230 mm high, 1.2 to 3.6 m long, of 0.7 to 1.0 mm coated sheet steel, hinged or removable perforated front plate, coil of 12 mm copper tubes with aluminium fins at 3 mm, spigot DN 100 to 160, 15 mm water connections, 14 to 20 kg/m dry; the beams of this asset are typical members of the family, not one model (authored-estimate)."},
        {"id": "en-1506", "citation": "EN 1506:2007 Ventilation for buildings, sheet metal air ducts and duct fittings with circular cross-section, dimensions (nominal size 125)."},
        {"id": "en-1057", "citation": "EN 1057:2006+A1:2010 Copper and copper alloys, seamless round copper tubes for water and gas (12 x 0.35 mm coil tube about 0.114 kg/m, 15 x 1 mm)."},
        {"id": "en-10346", "citation": "EN 10346:2015 Continuously hot-dip coated steel flat products for cold forming (DX51D+Z275, density 7850 kg/m3)."},
        {"id": "en-12236", "citation": "EN 12236:2002 Ventilation for buildings, ductwork hangers and supports, requirements for strength (threaded rods M8)."},
        {"id": "en-338", "citation": "EN 338:2016 Structural timber, strength classes: C24 softwood, mean density 420 kg/m3 (450 kg/m3 used for the air-dry bearers), E0,mean 11 GPa, fm,k 24 MPa."},
        {"id": "en-iso-10456", "citation": "EN ISO 10456:2007 Building materials and products, hygrothermal properties (steel 50 W/mK, aluminium 160 W/mK, copper 380 W/mK, softwood 0.13 W/mK, polyethylene foam 0.05 W/mK)."},
        {"id": "incropera-2018", "citation": "Bergman, Lavine, Incropera, DeWitt: Fundamentals of Heat and Mass Transfer, 8th ed., Wiley 2018 (emissivities: white paint 0.9, weathered galvanised steel 0.25 to 0.3, oxidised copper 0.6, aluminium foil 0.1, wood 0.9; finned-tube heat exchangers)."},
        {"id": "recknagel-2019", "citation": "Recknagel, Sprenger, Albers: Taschenbuch für Heizung und Klimatechnik, 79th ed., ITM 2019 (induction units and chilled beams, primary air temperatures, dew-point limit of the chilled-water flow temperature)."},
        {"id": "din-iso-128-50", "citation": "DIN ISO 128-50:2002 Technical drawings, basic conventions for representing areas on cuts and sections (hatching)."},
        {"id": "din-1356-1", "citation": "DIN 1356-1:1995 Building drawings, types of drawings and basic principles of presentation."},
    ],
    "notes": T(
        "Overall size 3.0 x 0.6 x 0.21 m and the DN 125 spigot are given by the assignment; sheet gauges, the inner arrangement (plenum, nozzles, guide plates, coil), air and water flows, capacities and masses are typical values of the product family (authored estimates after the cited catalogue data, EN 15116 and the REHVA guidebook; nothing is measured). No make is meant and the type plates carry no text. The slab, the new suspension rods, ducts and pipes of the reinstalled poses are not part of the asset: they are represented by the eight pinned brackets and by loads at the spigots. Standards and literature are cited from general knowledge; the documents were not opened for this model.",
        "Die Außenmaße 3,0 x 0,6 x 0,21 m und der Stutzen DN 125 stammen aus dem Auftrag; Blechdicken, der innere Aufbau (Luftkasten, Düsen, Leitbleche, Register), Luft- und Wasserströme, Leistungen und Massen sind typische Werte der Produktfamilie (Schätzwerte nach den zitierten Katalogdaten, EN 15116 und dem REHVA-Leitfaden; nichts ist gemessen). Kein Fabrikat ist gemeint, die Typenschilder tragen keinen Text. Die Decke, die neuen Gewindestangen, Kanäle und Rohre der Einbauposen gehören nicht zum Asset: sie sind durch die acht gelenkig gehaltenen Halter und durch Lasten an den Stutzen dargestellt. Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."),
}

MATERIALS = [
    {"id": "painted-steel", "title": T("Galvanised sheet steel 0.8 mm, white polyester powder coat, slightly yellowed and dusty", "Verzinktes Stahlblech 0,8 mm, weiß polyester-pulverbeschichtet, leicht vergilbt und staubig"), "emissivity": 0.9, "solarAbsorptivity": 0.3, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 460, "elasticModulusPa": 210000000000, "strengthPa": 140000000, "source": "literature", "reference": "incropera-2018"},
    {"id": "perforated-steel", "title": T("White coated perforated sheet 0.8 mm, 4 mm holes, 23 percent open, grey dust streaks along the slots", "Weiß beschichtetes Lochblech 0,8 mm, Löcher 4 mm, 23 Prozent offen, graue Schmutzfahnen an den Schlitzen"), "emissivity": 0.9, "solarAbsorptivity": 0.35, "densityKgM3": 6040, "conductivityWmK": 38, "specificHeatJKgK": 460, "elasticModulusPa": 210000000000, "strengthPa": 140000000, "source": "authored-estimate", "reference": "chilled-beam-catalogues"},
    {"id": "galvanised-steel", "title": T("Hot-dip galvanised sheet steel, dull", "Feuerverzinktes Stahlblech, matt"), "emissivity": 0.28, "solarAbsorptivity": 0.65, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 460, "elasticModulusPa": 210000000000, "strengthPa": 140000000, "source": "literature", "reference": "incropera-2018"},
    {"id": "zinc-plated-steel", "title": T("Zinc-plated threaded rod M8 and nuts, cut with a grinder", "Verzinkte Gewindestange M8 und Muttern, mit dem Trennschleifer abgeschnitten"), "emissivity": 0.3, "solarAbsorptivity": 0.6, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 460, "elasticModulusPa": 210000000000, "strengthPa": 240000000, "source": "literature", "reference": "en-12236"},
    {"id": "aluminium-fin", "title": T("Aluminium fins 0.12 mm at 3 mm pitch, grey with dust", "Aluminiumlamellen 0,12 mm in 3 mm Teilung, grau verstaubt"), "emissivity": 0.5, "solarAbsorptivity": 0.4, "densityKgM3": 2700, "conductivityWmK": 160, "specificHeatJKgK": 900, "source": "authored-estimate", "reference": "incropera-2018"},
    {"id": "copper", "title": T("Copper tube, brown oxidised", "Kupferrohr, braun oxidiert"), "emissivity": 0.6, "solarAbsorptivity": 0.65, "densityKgM3": 8940, "conductivityWmK": 380, "specificHeatJKgK": 385, "source": "literature", "reference": "en-1057"},
    {"id": "cap-plastic", "title": T("Push-on polyethylene pipe caps", "Aufgesteckte Polyethylen-Rohrkappen"), "emissivity": 0.92, "solarAbsorptivity": 0.8, "densityKgM3": 950, "conductivityWmK": 0.4, "specificHeatJKgK": 1900, "source": "literature", "reference": "en-iso-10456"},
    {"id": "nozzle-plastic", "title": T("Black polypropylene induction nozzles", "Schwarze Induktionsdüsen aus Polypropylen"), "emissivity": 0.94, "solarAbsorptivity": 0.9, "densityKgM3": 910, "conductivityWmK": 0.22, "specificHeatJKgK": 1800, "source": "literature", "reference": "en-iso-10456"},
    {"id": "epdm", "title": T("EPDM lip seal of the spigot", "EPDM-Lippendichtung des Stutzens"), "emissivity": 0.93, "solarAbsorptivity": 0.9, "densityKgM3": 1150, "conductivityWmK": 0.25, "specificHeatJKgK": 1000, "source": "literature", "reference": "en-iso-10456"},
    {"id": "aluminium-tape", "title": T("Remnant of aluminium sealing tape on the spigot", "Rest von Aluminium-Dichtband am Stutzen"), "emissivity": 0.15, "solarAbsorptivity": 0.2, "densityKgM3": 2700, "conductivityWmK": 160, "specificHeatJKgK": 900, "source": "literature", "reference": "incropera-2018"},
    {"id": "aluminium", "title": T("Riveted aluminium type plate, blank", "Aufgenietetes Aluminium-Typenschild, ohne Text"), "emissivity": 0.2, "solarAbsorptivity": 0.3, "densityKgM3": 2700, "conductivityWmK": 200, "specificHeatJKgK": 900, "source": "literature", "reference": "incropera-2018"},
    {"id": "softwood", "title": T("Air-dry softwood bearers C24", "Lufttrockene Nadelholz-Kanthölzer C24"), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": 450, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11000000000, "strengthPa": 24000000, "source": "literature", "reference": "en-338"},
    {"id": "pe-foam", "title": T("Closed-cell polyethylene foam blocks 30 kg/m3, grey", "Geschlossenzellige Polyethylen-Schaumstoffklötze 30 kg/m3, grau"), "emissivity": 0.9, "solarAbsorptivity": 0.7, "densityKgM3": 30, "conductivityWmK": 0.05, "specificHeatJKgK": 2300, "elasticModulusPa": 500000, "strengthPa": 40000, "source": "literature", "reference": "en-iso-10456"},
]


def layer(lid, en, de, kind, material, t, k, rho, c, src="literature", ref="en-iso-10456"):
    """🧶 One thermal layer from thickness, conductivity, density and specific heat."""
    return {"id": lid, "title": T(en, de), "kind": kind, "material": material, "thicknessM": t, "resistanceM2KW": r6(t / k), "heatCapacityJM2K": round(t * rho * c, 1), "source": src, "reference": ref}


def region(rid, en, de, model, material, length, geometry, layers, extra, src="authored-estimate", ref="chilled-beam-catalogues"):
    """🔥 One thermal region with its area from AREA and its heat capacity from its layers."""
    out = {"id": rid, "title": T(en, de), "kind": "surface", "model": model, "material": material, "areaM2": round(AREA[rid], 2), "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": 0.2,
           "layers": layers, "heatCapacityJM2K": round(sum(l["heatCapacityJM2K"] for l in layers), 1), "source": src, "reference": ref}
    out.update(extra)
    return out


EMITTERS = [(k, bone, name, side) for k, bone, _ in BEAMS for side, name in ((1, "left"), (-1, "right"))]
THERMAL = {
    "environment": {"airTempC": ROOM_C, "meanRadiantTempC": ROOM_C, "relativeHumidity": 0.5, "windMS": 0.1, "windDirectionDeg": 0, "solarWM2": 0, "diffuseFraction": 1, "pressurePa": 101325},
    "passengers": [],
    "operating": [
        {"id": "primary-air", "title": T("Primary air from the air handling unit", "Primärluft vom Lüftungsgerät"), "levels": [
            {"v": 0, "title": T("No primary air, stored or switched off", "Keine Primärluft, gelagert oder abgeschaltet")},
            {"v": 0.5, "title": T("Half flow, 45 m3/h per beam", "Halber Strom, 45 m3/h je Balken")},
            {"v": 1, "title": T("Design flow, 90 m3/h per beam at 16 degC and about 100 Pa in the plenum", "Auslegungsstrom, 90 m3/h je Balken bei 16 °C und etwa 100 Pa im Luftkasten")}]},
        {"id": "cooling", "title": T("Chilled water through the coils", "Kaltwasser durch die Register"), "levels": [
            {"v": 0, "title": T("Valve closed or drained", "Ventil zu oder entleert")},
            {"v": 1, "title": T("Design flow, 16 degC in and 19 degC out", "Auslegungsstrom, 16 °C Vorlauf und 19 °C Rücklauf")}]},
    ],
    "regions": [
        region("casing", "White coated casings with end caps, brackets and spigots", "Weiß beschichtete Gehäuse mit Stirnblechen, Haltern und Stutzen", "passive", "painted-steel", 0.6, "horizontal-plate-up",
               [layer("sheet", "Coated sheet steel 0.8 mm", "Beschichtetes Stahlblech 0,8 mm", "metal", "painted-steel", TS, 50, 7850, 460, ref="en-10346")], {}),
        region("plates", "Two perforated front plates", "Zwei gelochte Frontplatten", "passive", "perforated-steel", 0.54, "horizontal-plate-down",
               [layer("sheet", "Perforated coated sheet 0.8 mm", "Beschichtetes Lochblech 0,8 mm", "metal", "perforated-steel", 0.001, 38, 6040, 460, src="authored-estimate", ref="chilled-beam-catalogues")], {}),
        region("coils", "Two cooling coils: aluminium fins on copper tubes", "Zwei Kühlregister: Aluminiumlamellen auf Kupferrohren", "hydronic", "aluminium-fin", 0.045, "vertical-plate",
               [layer("fins", "Aluminium fin 0.12 mm", "Aluminiumlamelle 0,12 mm", "metal", "aluminium-fin", 0.00012, 160, 2700, 900)],
               {"areaBasis": "exchange", "hydronic": {"key": "cooling", "rows": [{"v": 1, "supplyTempC": (FLOW_C + RETURN_C) / 2, "returnTempC": (FLOW_C + RETURN_C) / 2}], "flowPosition": 0.5, "filmM2KW": 0.15}, "ratedPowerW": 0, "ratedPowerBasis": "passive"}),
        region("plenums", "Two primary-air plena inside the casings", "Zwei Primärluftkästen in den Gehäusen", "hydronic", "galvanised-steel", 0.13, "horizontal-plate-down",
               [layer("sheet", "Galvanised sheet steel 0.8 mm", "Verzinktes Stahlblech 0,8 mm", "metal", "galvanised-steel", TS, 50, 7850, 460, ref="en-10346")],
               {"hydronic": {"key": "primary-air", "rows": [{"v": 0.5, "supplyTempC": PRIMARY_C + 0.4, "returnTempC": PRIMARY_C + 0.4}, {"v": 1, "supplyTempC": PRIMARY_C + 0.2, "returnTempC": PRIMARY_C + 0.2}], "flowPosition": 0.5, "filmM2KW": 0.08},
                "hidden": T("The plena lie inside the casings behind coil and front plate; no drawing shows them apart from the dark bore of the spigots. Their area is the outside of two ducts of 0.22 x 0.13 x 3.0 m.",
                            "Die Luftkästen liegen in den Gehäusen hinter Register und Frontplatte; keine Zeichnung zeigt sie außer der dunklen Öffnung der Stutzen. Ihre Fläche ist die Außenseite zweier Kanäle 0,22 x 0,13 x 3,0 m.")}),
        region("bearers", "Two squared softwood bearers", "Zwei Nadelholz-Kanthölzer", "passive", "softwood", 0.08, "horizontal-plate-up",
               [layer("timber", "Softwood, thermally active 20 mm", "Nadelholz, thermisch wirksam 20 mm", "timber", "softwood", 0.02, 0.13, 450, 1600, ref="en-338")], {}, src="literature", ref="en-338"),
        region("foam", "Two polyethylene foam blocks", "Zwei Polyethylen-Schaumstoffklötze", "passive", "pe-foam", 0.08, "vertical-plate",
               [layer("foam", "Polyethylene foam, thermally active 20 mm", "Polyethylenschaum, thermisch wirksam 20 mm", "insulation", "pe-foam", 0.02, 0.05, 30, 2300)], {}, src="literature", ref="en-iso-10456"),
    ],
    "emitters": [
        {"id": f"jet-{k}-{name}", "kind": "vent", "title": T(f"Mixed air from the {name} discharge slots of beam {k.upper()}", f"Mischluft aus den {'linken' if name == 'left' else 'rechten'} Ausblasschlitzen von Balken {k.upper()}"), "anchor": f"{k}-slot-{name}",
         "directionDeg": 0 if side > 0 else 180, "diameterM": 0.235, "operatingKey": "primary-air", "volumeFlowM3S": round(SLOT_M3S, 4), "temperatureRiseK": round(MIX_C - ROOM_C, 1), "source": "authored-estimate", "reference": "en-15116"}
        for k, bone, name, side in EMITTERS],
    "assumptions": [
        T(f"Stored and lifted, the beams are drained and at the temperature of the hall. Reinstalled below a slab, each beam receives {PRIMARY_M3S * 3600:.0f} m3/h of primary air at {PRIMARY_C:.0f} degC; its 118 nozzles induce {INDUCTION} times that flow of {ROOM_C:.0f} degC room air up through the front plate and the coil, which cools it to about {OFFCOIL_C:.0f} degC with chilled water of {FLOW_C:.0f}/{RETURN_C:.0f} degC (above the dew point, the coil stays dry); the mixture of {MIX_C:.1f} degC leaves through the two rows of slots at {SLOT_M3S * 1000:.0f} l/s each and follows the ceiling. Per beam about {Q_WATER:.0f} W on the water side and {Q_AIR:.0f} W with the primary air, {(Q_WATER + Q_AIR) / 3:.0f} W/m.",
          f"Gelagert und gehoben sind die Balken entleert und haben Hallentemperatur. Unter einer Decke wieder eingebaut erhält jeder Balken {PRIMARY_M3S * 3600:.0f} m3/h Primärluft mit {PRIMARY_C:.0f} °C; seine 118 Düsen induzieren das {INDUCTION}-fache an {ROOM_C:.0f} °C warmer Raumluft durch Frontplatte und Register, das sie mit Kaltwasser {FLOW_C:.0f}/{RETURN_C:.0f} °C auf etwa {OFFCOIL_C:.0f} °C kühlt (über dem Taupunkt, das Register bleibt trocken); das Gemisch von {MIX_C:.1f} °C verlässt die zwei Schlitzreihen mit je {SLOT_M3S * 1000:.0f} l/s und folgt der Decke. Je Balken etwa {Q_WATER:.0f} W wasserseitig und {Q_AIR:.0f} W mit der Primärluft, {(Q_WATER + Q_AIR) / 3:.0f} W/m."),
        T("A chilled beam has no fan and no motor: it is fed with air and water from elsewhere and draws no power (passive, 0 W). The coil region carries the fin surface as exchange area, with a film resistance that gives the catalogue capacity; the plenum follows the primary air as the circuit of the model.",
          "Ein Kühlbalken hat weder Ventilator noch Motor: er wird von anderswo mit Luft und Wasser versorgt und nimmt keine Leistung auf (passiv, 0 W). Die Registerregion trägt die Lamellenfläche als Austauschfläche mit einem Filmwiderstand, der die Katalogleistung ergibt; der Luftkasten folgt der Primärluft als Kreis des Modells."),
        T("Surfaces carry the emissivities of their state (Incropera): white powder coat 0.9 whatever its yellowing, dull galvanising 0.28, dusty aluminium fins 0.5 (bright foil about 0.1), brown copper 0.6.",
          "Oberflächen haben die Emissionsgrade ihres Zustands (Incropera): weiße Pulverbeschichtung 0,9 unabhängig von der Vergilbung, matte Verzinkung 0,28, staubige Aluminiumlamellen 0,5 (blanke Folie etwa 0,1), braunes Kupfer 0,6."),
    ],
}

STRUCTURE = {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": [], "assumptions": [
    T(f"No support is permanent: each pose names its contacts. Stored, the lower beam lies with its back panel on two 80 x 80 mm softwood bearers 1.8 m apart, two foam blocks of 80 mm on its face flanges carry the upper beam, and the bearers rest with their four ends on the floor (contacts, friction 0.5); lifted, the upper beam hangs by its four side brackets; reinstalled, each beam hangs by its four brackets on new M8 rods from the slab (pins, EN 12236).",
      f"Kein Auflager ist dauerhaft: jede Pose nennt ihre Kontakte. Gelagert liegt der untere Balken mit seinem Rückenblech auf zwei Nadelholz-Kanthölzern 80 x 80 mm im Abstand von 1,8 m, zwei Schaumstoffklötze von 80 mm auf seinen Sichtflanschen tragen den oberen Balken, und die Kanthölzer liegen mit ihren vier Enden auf dem Boden (Kontakte, Reibung 0,5); gehoben hängt der obere Balken an seinen vier seitlichen Haltern; eingebaut hängt jeder Balken mit seinen vier Haltern an neuen Gewindestangen M8 von der Decke (Gelenke, EN 12236)."),
    T(f"The solver treats the whole asset as one rigid body: in the lifted and reinstalled poses the parts left on the floor are counted in the bracket reactions (bearers and foam {M_BEARERS + M_FOAM:.1f} kg, {100 * (M_BEARERS + M_FOAM) / M_TOTAL:.1f} % of the asset; in the lifted pose also the lower beam).",
      f"Der Löser behandelt das ganze Asset als einen starren Körper: in der gehobenen und den Einbauposen gehen die am Boden bleibenden Teile in die Halterreaktionen ein (Kanthölzer und Schaumstoff {M_BEARERS + M_FOAM:.1f} kg, {100 * (M_BEARERS + M_FOAM) / M_TOTAL:.1f} % des Assets; in der gehobenen Pose auch der untere Balken)."),
    T(f"Each casing spans 2.0 m between its bracket pairs as an open folded section of 0.8 mm sheet (A {SEC_A * 1e4:.1f} cm2, I {SEC_I * 1e8:.0f} cm4) and weighs {M_BEAM:.1f} kg with its {M_PLATE:.1f} kg front plate; the open plate rests against its hinge stop. Reinstalled, each coil holds {WATER_N / 9.81:.1f} l of water ({WATER_N:.0f} N) and the duct and pipe connections hang with 15 N on each spigot.",
      f"Jedes Gehäuse spannt 2,0 m zwischen seinen Halterpaaren als offener gekanteter Querschnitt aus 0,8 mm Blech (A {SEC_A * 1e4:.1f} cm2, I {SEC_I * 1e8:.0f} cm4) und wiegt mit seiner {M_PLATE:.1f} kg schweren Frontplatte {M_BEAM:.1f} kg; die offene Platte ruht an ihrem Scharnieranschlag. Eingebaut enthält jedes Register {WATER_N / 9.81:.1f} l Wasser ({WATER_N:.0f} N), und Kanal- und Rohranschlüsse hängen mit 15 N an jedem Stutzen."),
], "clinical": False}

NEW_TAGS = {
    "chilled-beam": T("chilled beam", "Kühlbalken"),
    "active-chilled-beam": T("active chilled beam", "aktiver Kühlbalken"),
    "induction": T("induction", "Induktion"),
    "chilled-water": T("chilled water", "Kaltwasser"),
    "primary-air": T("primary air", "Primärluft"),
    "hinged-plate": T("hinged plate", "Klappblech"),
}
TAG_IDS = ["component", "reclaimed", "used", "hvac", "cooling", "ventilation", "air-conditioning", "chilled-beam", "active-chilled-beam", "induction", "chilled-water", "primary-air", "supply-air", "cooling-coil", "fins", "copper", "aluminium",
           "sheet-steel", "powder-coated", "perforated-sheet", "hinged-plate", "ceiling", "office", "stacked", "foam", "timber", "operating", "thermal"]


def tags():
    """🏷 The tag objects: titles of existing ids from the ticket's tags.json, handwritten titles for the new ids."""
    known = json.load(open(os.path.join(TICKET, "tags.json"), encoding="utf8"))
    return [{"id": t, "title": known[t] if t in known else NEW_TAGS[t]} for t in TAG_IDS]


def binding(stored):
    """🌬 The region binding of a pose: everything indoors and unlit; bearers on the floor, foam between the beams when stored and on the bearers afterwards."""
    out = {r["id"]: {"exposedFraction": 1, "sunlitFraction": 0} for r in THERMAL["regions"]}
    out["bearers"] = {"exposedFraction": 0.75, "sunlitFraction": 0, "contact": {"fraction": 0.25, "tempC": ROOM_C}}
    out["foam"] = {"exposedFraction": 0.5 if stored else 0.75, "sunlitFraction": 0, "contact": {"fraction": 0.5 if stored else 0.25, "tempC": ROOM_C}}
    return out


def document():
    """📄 The whole asset document."""
    m50, m100, m200, m500 = geometry_and_body_50(), geometry_and_body_100(), geometry_and_body_200(), geometry_and_body_500()
    bones = [
        {"id": "floor", "parent": None, "title": T("Hall floor frame (massless, fixed root)", "Hallenboden-Bezug (masselos, feste Wurzel)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.01, "joint": {"type": "fixed"}},
        {"id": "bearers", "parent": "floor", "title": T("Two squared softwood bearers 80 x 80 x 700 mm (stay on the floor)", "Zwei Nadelholz-Kanthölzer 80 x 80 x 700 mm (bleiben am Boden)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": BEARER_HALF, "joint": {"type": "fixed"},
         "mass": {"kg": r6(M_BEARERS), "comX": 0, "comY": BEARER / 2, "distribution": "point", "source": "literature", "reference": "en-338"},
         "section": {"areaM2": BEARER * BEARER, "secondMomentM4": r6(BEARER ** 4 / 12), "extremeFibreM": BEARER / 2, "material": "softwood", "title": T("Squared timber 80 x 80 mm", "Kantholz 80 x 80 mm")}},
        {"id": "foam", "parent": "floor", "title": T("Two polyethylene foam blocks 600 x 80 x 100 mm between the beams (drop onto the bearers when the stack is taken apart)", "Zwei Polyethylen-Schaumstoffklötze 600 x 80 x 100 mm zwischen den Balken (fallen auf die Kanthölzer, wenn der Stapel abgebaut wird)"),
         "x": 0, "y": YA + H, "angleDeg": 0, "lengthM": HALF, "joint": {"type": "prismatic", "axisDeg": 90, "minM": -0.25, "maxM": 0},
         "mass": {"kg": r6(M_FOAM), "comX": 0, "comY": FOAM / 2, "distribution": "point", "source": "literature", "reference": "en-iso-10456"},
         "section": {"areaM2": 0.06, "secondMomentM4": r6(0.1 * 0.6 ** 3 / 12), "extremeFibreM": 0.3, "material": "pe-foam", "title": T("Foam block 600 x 100 mm in plan", "Schaumstoffklotz 600 x 100 mm im Grundriss")}},
    ]
    for k, bone, y0 in BEAMS:
        which = ("lower", "unterer") if k == "a" else ("upper", "oberer")
        bones.append({"id": f"{k}-travel", "parent": "floor", "title": T(f"Travel of the {which[0]} beam across the hall (massless)", f"Fahrweg des {which[1][:-2]}en Balkens quer durch die Halle (masselos)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.01, "joint": {"type": "prismatic", "axisDeg": 0, "minM": -1.5, "maxM": 1.5}})
        bones.append({"id": f"{k}-lift", "parent": f"{k}-travel", "title": T(f"Hoist of the {which[0]} beam (massless)", f"Hub des {which[1][:-2]}en Balkens (masselos)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0.01, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 3.0}})
        bones.append({"id": bone, "parent": f"{k}-lift", "title": T(f"Beam {k.upper()}, the {which[0]} one: casing 3000 x 600 x 210 mm with plenum, coil, spigot, brackets and cut rods{', its front plate fixed in the face' if k == 'a' else ''}; lies face up at rest and is turned over about its long axis for the ceiling",
                                                                     f"Balken {k.upper()}, der {which[1][:-1]}: Gehäuse 3000 x 600 x 210 mm mit Luftkasten, Register, Stutzen, Haltern und abgeschnittenen Stangen{', seine Frontplatte fest in der Sichtfläche' if k == 'a' else ''}; liegt in Ruhe mit der Sichtseite nach oben und wird für die Decke um seine Längsachse gewendet"),
                      "x": 0, "y": r6(y0 + H / 2), "angleDeg": 0, "lengthM": HALF, "joint": {"type": "revolute", "minDeg": -5, "maxDeg": 185},
                      "mass": {"kg": r6(M_BEAM if k == "a" else M_BODY), "comX": 0, "comY": 0, "distribution": "point", "source": "authored-estimate", "reference": "chilled-beam-catalogues"},
                      "section": {"areaM2": r6(SEC_A), "secondMomentM4": float(f"{SEC_I:.4e}"), "extremeFibreM": r6(max(SEC_YC, H - SEC_YC)), "material": "painted-steel", "title": T("Open folded casing section 600 x 210 x 0.8 mm", "Offener gekanteter Gehäusequerschnitt 600 x 210 x 0,8 mm")}})
    bones.append({"id": "plate-b", "parent": "beam-b", "title": T("Front plate of the upper beam: perforated tray 540 x 2994 mm on three hook hinges, open at 100 degrees against the hinge stop at rest", "Frontplatte des oberen Balkens: gelochte Wanne 540 x 2994 mm an drei Hakenscharnieren, in Ruhe 100 Grad geöffnet am Scharnieranschlag"),
                  "x": HX, "y": H / 2, "angleDeg": OPEN_DEG, "lengthM": PLATE_W, "joint": {"type": "revolute", "minDeg": -OPEN_DEG, "maxDeg": 0},
                  "mass": {"kg": r6(M_PLATE), "comX": PLATE_HALF, "comY": -0.002, "distribution": "point", "source": "authored-estimate", "reference": "chilled-beam-catalogues"},
                  "section": {"areaM2": r6(PLATE_W * TS), "secondMomentM4": float(f"{2 * TS * FOLD ** 3 / 3:.4e}"), "extremeFibreM": FOLD, "material": "perforated-steel", "title": T("Perforated tray 540 x 0.8 mm with 18 mm folds", "Gelochte Wanne 540 x 0,8 mm mit 18 mm Kantungen")}})
    anchors, ground, pins = [], [], {"a": [], "b": []}
    n = 0
    for zc in (-REST_Z, REST_Z):
        for x in (-0.30, 0.30):
            aid = f"bearer-ground-{n}"
            ground.append(aid)
            anchors.append({"id": aid, "bone": "bearers", "x": x, "y": 0, "z": zc, "kind": "contact", "support": "contact", "footprintLengthM": 0.10, "footprintWidthM": 0.08, "frictionCoefficient": 0.5,
                            "title": T(f"Bearer at {zc:+.1f} m, {'ahead' if x > 0 else 'rear'} end on the hall floor", f"Kantholz bei {zc:+.1f} m, {'vorderes' if x > 0 else 'hinteres'} Ende auf dem Hallenboden")})
            n += 1
    for k, bone, y0 in BEAMS:
        for i, zc in enumerate(BRACKET_Z):
            for side, name, de in ((1, "left", "linker"), (-1, "right", "rechter")):
                aid = f"{k}-bracket-{i}-{name}"
                pins[k].append(aid)
                anchors.append({"id": aid, "bone": bone, "x": side * ROD_U, "y": -H / 2, "z": zc, "kind": "support", "support": "pin",
                                "title": T(f"Beam {k.upper()}, {name} bracket at {zc:+.1f} m: sling hook or threaded rod", f"Balken {k.upper()}, {de} Halter bei {zc:+.1f} m: Anschlaghaken oder Gewindestange")})
        for side, name, de in ((1, "left", "linken"), (-1, "right", "rechten")):
            anchors.append({"id": f"{k}-slot-{name}", "bone": bone, "x": side * 0.249, "y": H / 2, "z": 0, "kind": "emitter", "title": T(f"Beam {k.upper()}, middle of the {name} row of discharge slots", f"Balken {k.upper()}, Mitte der {de} Schlitzreihe")})
        anchors.append({"id": f"{k}-spigot", "bone": bone, "x": 0, "y": r6(SPIGOT_Q - H / 2), "z": SPIGOT_Z, "kind": "load", "title": T(f"Beam {k.upper()}, primary-air spigot DN 125", f"Balken {k.upper()}, Primärluftstutzen DN 125")})
    off = {"primary-air": 0, "cooling": 0}
    jets_off = {f"jet-{k}-{name}": 0 for k, bone, name, side in EMITTERS}
    jets_on = {j: 1 for j in jets_off}
    closed = {"plate-b": {"angleDeg": -OPEN_DEG}}
    hung = {"a-travel": {"dx": -INSTALL_X}, "a-lift": {"dy": r6(INSTALL_Y - (YA + H / 2))}, "beam-a": {"angleDeg": 180},
            "b-travel": {"dx": INSTALL_X}, "b-lift": {"dy": r6(INSTALL_Y - (YB + H / 2))}, "beam-b": {"angleDeg": 180}, "plate-b": {"angleDeg": -OPEN_DEG}, "foam": {"dy": -H}}
    service = []
    for k, bone, y0 in BEAMS:
        service.append({"id": f"water-{k}", "kind": "imposed", "title": T(f"Water content of coil {k.upper()}, {WATER_N:.0f} N", f"Wasserinhalt von Register {k.upper()}, {WATER_N:.0f} N"), "bone": bone, "x": 0, "y": r6(0.1775 - H / 2), "fxN": 0, "fyN": r6(-WATER_N), "source": "authored-estimate", "reference": "en-1057"})
        service.append({"id": f"connection-{k}", "kind": "imposed", "title": T(f"Duct and pipe connections of beam {k.upper()}, 15 N", f"Kanal- und Rohranschlüsse von Balken {k.upper()}, 15 N"), "anchor": f"{k}-spigot", "fxN": 0, "fyN": -15, "source": "authored-estimate"})
    dry = [l for l in service if l["id"].startswith("connection")]
    all_pins = pins["a"] + pins["b"]

    def th(operating, jets, stored):
        """🌡 The thermal binding of a pose."""
        return {"operating": operating, "regions": binding(stored), "emitters": jets}

    poses = [
        {"id": "stored", "title": T("Stacked on bearers, upper plate open", "Auf Kanthölzern gestapelt, obere Platte offen"), "description": T(
            "The two drained beams lie face up in the hall of the component exchange, the lower on two bearers, the upper on two foam blocks; the front plate of the upper beam is hinged open to its stop at 100 degrees so that buyers see the coil.",
            "Die zwei entleerten Balken liegen mit der Sichtseite nach oben in der Halle der Bauteilbörse, der untere auf zwei Kanthölzern, der obere auf zwei Schaumstoffklötzen; die Frontplatte des oberen Balkens ist bis zum Anschlag bei 100 Grad aufgeklappt, damit Käufer das Register sehen."),
         "bones": {}, "ground": "authored", "contacts": ground, "thermal": th(off, jets_off, True), "loads": []},
        {"id": "stored-closed", "title": T("Stacked, plate closed", "Gestapelt, Platte geschlossen"), "description": T(
            "The same stack with the front plate of the upper beam folded down into its face and latched, ready for lifting.",
            "Derselbe Stapel mit der in ihre Sichtfläche geklappten und verriegelten Frontplatte des oberen Balkens, bereit zum Heben."),
         "bones": closed, "ground": "authored", "contacts": ground, "thermal": th(off, jets_off, True), "loads": []},
        {"id": "lifted", "title": T("Upper beam lifted by its brackets", "Oberer Balken an seinen Haltern gehoben"), "description": T(
            f"Two workers or a four-leg sling at the four side brackets lift the {M_BEAM:.0f} kg upper beam 0.50 m off its foam blocks, the plate latched; the lower beam, the foam and the bearers stay.",
            f"Zwei Arbeiter oder ein vierstrangiges Gehänge an den vier seitlichen Haltern heben den {M_BEAM:.0f} kg schweren oberen Balken 0,50 m von seinen Schaumstoffklötzen, die Platte verriegelt; der untere Balken, der Schaumstoff und die Kanthölzer bleiben."),
         "bones": dict(closed, **{"b-lift": {"dy": 0.5}}), "ground": "authored", "contacts": pins["b"], "thermal": th(off, jets_off, True), "loads": []},
        {"id": "reinstalled", "title": T("Reinstalled below a slab, cooling", "Unter einer Decke wieder eingebaut, kühlend"), "description": T(
            f"Both beams are turned over and hung by their brackets 2.4 m apart with the faces 2.7 m above the floor: {PRIMARY_M3S * 3600:.0f} m3/h of {PRIMARY_C:.0f} degC primary air per beam induce room air through plate and coil, chilled water of {FLOW_C:.0f}/{RETURN_C:.0f} degC cools it, and {MIX_C:.1f} degC mixed air leaves the slots to both sides along the ceiling; bearers and foam lie below on the floor.",
            f"Beide Balken sind gewendet und an ihren Haltern im Abstand von 2,4 m aufgehängt, die Sichtflächen 2,7 m über dem Boden: {PRIMARY_M3S * 3600:.0f} m3/h Primärluft mit {PRIMARY_C:.0f} °C je Balken induzieren Raumluft durch Platte und Register, Kaltwasser {FLOW_C:.0f}/{RETURN_C:.0f} °C kühlt sie, und Mischluft mit {MIX_C:.1f} °C verlässt die Schlitze nach beiden Seiten an der Decke entlang; Kanthölzer und Schaumstoff liegen darunter am Boden."),
         "bones": hung, "ground": "authored", "contacts": all_pins, "thermal": th({"primary-air": 1, "cooling": 1}, jets_on, False), "loads": service},
        {"id": "reinstalled-off", "title": T("Reinstalled, switched off", "Wieder eingebaut, abgeschaltet"), "description": T(
            "The same place below the slab with the air handling unit off and the valves closed: the beams hang at room temperature, their coils filled.",
            "Derselbe Platz unter der Decke bei abgeschaltetem Lüftungsgerät und geschlossenen Ventilen: die Balken hängen bei Raumtemperatur, ihre Register gefüllt."),
         "bones": hung, "ground": "authored", "contacts": all_pins, "thermal": th(off, jets_off, False), "loads": service},
        {"id": "serviced", "title": T("Reinstalled, plate hanging open for cleaning", "Wieder eingebaut, Platte zur Reinigung aufgeklappt"), "description": T(
            "Switched off for the yearly cleaning: the front plate of beam B is unlatched and hangs straight down from its three hinges, the coil can be vacuumed from below.",
            "Für die jährliche Reinigung abgeschaltet: die Frontplatte von Balken B ist entriegelt und hängt an ihren drei Scharnieren senkrecht herab, das Register kann von unten abgesaugt werden."),
         "bones": dict(hung, **{"plate-b": {"angleDeg": 90 - OPEN_DEG}}), "ground": "authored", "contacts": all_pins, "thermal": th(off, jets_off, False), "loads": service},
    ]
    jet_tracks = [{"target": f"emitter:{j}", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 30, "v": 0}, {"t": 90, "v": 1}, {"t": 600, "v": 1}]} for j in jets_off]
    clips = [
        {"id": "lift", "title": T("Close the plate and lift the upper beam", "Platte schließen und oberen Balken heben"), "description": T(
            "The open plate is folded down and latched in three seconds; then the upper beam is taken by its four brackets and lifted 0.50 m off the foam blocks in six seconds.",
            "Die offene Platte wird in drei Sekunden heruntergeklappt und verriegelt; dann wird der obere Balken an seinen vier Haltern gefasst und in sechs Sekunden 0,50 m von den Schaumstoffklötzen gehoben."),
         "durationS": 12, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "stored", "ease": "smooth"}, {"t": 1, "pose": "stored", "ease": "smooth"}, {"t": 4, "pose": "stored-closed", "ease": "smooth"}, {"t": 5, "pose": "stored-closed", "ease": "smooth"}, {"t": 11, "pose": "lifted", "ease": "smooth"}, {"t": 12, "pose": "lifted", "ease": "smooth"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 5.2} for a in ground] + [{"anchor": a, "fromS": 5, "toS": 12} for a in pins["b"]],
         "phases": [{"id": "close", "fromS": 0, "toS": 4, "title": T("Closing the plate", "Platte schließen")}, {"id": "sling", "fromS": 4, "toS": 5, "title": T("Slinging", "Anschlagen")}, {"id": "hoist", "fromS": 5, "toS": 11, "title": T("Hoisting", "Heben")}, {"id": "hold", "fromS": 11, "toS": 12, "title": T("Holding", "Halten")}],
         "events": [{"t": 4, "kind": "motion", "title": T("Plate latched", "Platte verriegelt"), "target": "plate-b"}, {"t": 5.2, "kind": "contact-off", "title": T("Upper beam leaves the foam", "Oberer Balken verlässt den Schaumstoff"), "target": "beam-b"}],
         "tracks": []},
        {"id": "open-for-cleaning", "title": T("Open the plate below the slab", "Platte unter der Decke öffnen"), "description": T(
            "A caretaker turns the two latches after one second and lets the front plate of beam B swing down on its hinges in four seconds until it hangs vertically.",
            "Ein Hauswart dreht nach einer Sekunde die zwei Verschlüsse und lässt die Frontplatte von Balken B in vier Sekunden an ihren Scharnieren herabschwingen, bis sie senkrecht hängt."),
         "durationS": 6, "fps": 25, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "reinstalled-off", "ease": "smooth"}, {"t": 1, "pose": "reinstalled-off", "ease": "smooth"}, {"t": 5, "pose": "serviced", "ease": "smooth"}, {"t": 6, "pose": "serviced", "ease": "smooth"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 6} for a in all_pins],
         "phases": [{"id": "unlatch", "fromS": 0, "toS": 1, "title": T("Unlatching", "Entriegeln")}, {"id": "swing", "fromS": 1, "toS": 5, "title": T("Swinging down", "Herabschwingen")}, {"id": "open", "fromS": 5, "toS": 6, "title": T("Open", "Offen")}],
         "events": [{"t": 1, "kind": "motion", "title": T("Latches released", "Verschlüsse gelöst"), "target": "plate-b"}],
         "tracks": []},
        {"id": "cooling-start", "title": T("Morning start of the cooling", "Morgendlicher Start der Kühlung"), "description": T(
            f"The reinstalled beams hang at room temperature; after thirty seconds the air handling unit starts and the valves open, within a minute the primary air reaches its design flow, the coils cool down and the {MIX_C:.1f} degC jets spread along the ceiling.",
            f"Die wieder eingebauten Balken hängen bei Raumtemperatur; nach dreißig Sekunden startet das Lüftungsgerät und die Ventile öffnen, innerhalb einer Minute erreicht die Primärluft ihren Auslegungsstrom, die Register kühlen ab, und die Strahlen mit {MIX_C:.1f} °C breiten sich an der Decke aus."),
         "durationS": 600, "fps": 1, "loop": False, "rootMotion": "none",
         "keys": [{"t": 0, "pose": "reinstalled-off", "ease": "step"}, {"t": 30, "pose": "reinstalled", "ease": "step"}, {"t": 600, "pose": "reinstalled", "ease": "step"}],
         "contacts": [{"anchor": a, "fromS": 0, "toS": 600} for a in all_pins],
         "phases": [{"id": "still", "fromS": 0, "toS": 30, "title": T("Still", "Stillstand")}, {"id": "run-up", "fromS": 30, "toS": 90, "title": T("Run-up", "Hochlauf")}, {"id": "design", "fromS": 90, "toS": 600, "title": T("Design operation", "Auslegungsbetrieb")}],
         "events": [{"t": 30, "kind": "operating", "title": T("Air handling unit starts, valves open", "Lüftungsgerät startet, Ventile öffnen"), "target": "primary-air"}, {"t": 90, "kind": "operating", "title": T("Design flow reached", "Auslegungsstrom erreicht"), "target": "primary-air"}],
         "tracks": [{"target": "operating:primary-air", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 30, "v": 0}, {"t": 90, "v": 1}, {"t": 600, "v": 1}]},
                    {"target": "operating:cooling", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 30, "v": 0}, {"t": 60, "v": 1}, {"t": 600, "v": 1}]}] + jet_tracks},
    ]
    ids = {"a": "a-casing-back", "b": "b-casing-back"}
    asset = {
        "id": SLUG, "category": "components", "title": T("Used Active Chilled Beam", "Gebrauchter aktiver Kühlbalken"), "summary": SUMMARY,
        "tags": tags(), "provenance": PROVENANCE,
        "dimensions": {"heightM": r6(TOP), "widthM": r6(BEARER_HALF - XMIN), "depthM": r6(LW + 1.565), "massKg": r6(M_TOTAL)},
        "materials": MATERIALS, "rig": {"kind": "mechanical", "root": "floor", "bones": bones},
        "volumes": {"50": volume(m50, "b-plate-sheet", ids), "100": volume(m100, "b-plate", ids), "200": volume(m200, "b-plate", ids, plate_t=0.03), "500": volume(m500, "b-plate", {"a": "a-block", "b": "b-block"}, coil_q=(0.13, 0.205), plate_t=0.075)},
        "anchors": anchors,
        "representations": {"50": representation(50, m50.geometry()), "100": representation(100, m100.geometry()), "200": representation(200, m200.geometry()), "500": representation(500, m500.geometry())},
        "symbols": [], "poses": poses, "clips": clips, "thermal": THERMAL, "structure": STRUCTURE,
        "presentation": {"defaultPose": "stored", "defaultClip": "lift", "defaultScale": 50},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "completion": "authored",
    }
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}
