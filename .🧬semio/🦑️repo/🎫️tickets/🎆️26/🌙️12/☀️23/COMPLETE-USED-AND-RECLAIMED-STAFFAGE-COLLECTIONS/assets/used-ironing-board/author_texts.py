"""📝 The bilingual texts of the staffage asset `used-ironing-board`: summary, provenance, assumptions and the design decisions of every scale.

@see ./author-used-ironing-board.py — the authoritative script that states the numbers and writes the document
"""


def T(en, de):
    """🗣️ A bilingual text, English first."""
    return {"en": en, "de": de}


SUMMARY = T(
    "A used folding ironing board from a flat clearance: an ironing surface of 120 x 38 cm with a tapered nose, a pressed tray of galvanised expanded metal under a felt pad and a washed-out cotton cover, a sheet-steel iron rest behind the square end and two scissor frames of white powder-coated steel tube Ø22 mm on 0.46 m wide feet. A ratchet rail with a wire lever locks the sliding leg top in four notches, ironing surface 0.72 to 0.96 m high. Its use left an iron-shaped scorch mark on the cover and one black rubber cap in place of a lost white one. 6.7 kg, stored folded against a wall.",
    "Ein gebrauchtes klappbares Bügelbrett aus einer Haushaltsauflösung: eine Bügelfläche von 120 x 38 cm mit verjüngter Spitze, eine gepresste Wanne aus verzinktem Streckmetall unter Filzpolster und ausgewaschenem Baumwollbezug, eine Bügeleisenablage aus Stahlblech hinter dem geraden Ende und zwei Scherengestelle aus weiß pulverbeschichtetem Stahlrohr Ø22 mm auf 0,46 m breiten Füßen. Eine Rastschiene mit Drahthebel hält das gleitende Beinende in vier Rasten, Bügelfläche 0,72 bis 0,96 m hoch. Der Gebrauch hinterließ einen bügeleisenförmigen Brandfleck im Bezug und eine schwarze Gummikappe anstelle einer verlorenen weißen. 6,7 kg, zusammengeklappt an einer Wand gelagert.")

NOTES = T(
    "Modelled to a second-hand four-leg steel ironing board of the common 120 x 38 cm size: tray 1.200 x 0.380 m and 20 mm deep, pad and cover 8 mm, iron rest 0.27 x 0.20 m, overall length 1.47 m; two tube frames Ø22 x 1.0 mm, 1.14 m long, riveted 0.40 m below their tops, feet 0.46 m wide; folded 59 mm thick. Masses from section x density: tubes 0.518 kg/m, tray 2.0 kg, rest 0.71 kg, pad and cover 0.47 kg. Nothing is measured; dimensions and masses are catalogue-typical values.",
    "Nach einem gebrauchten Vierfuß-Bügelbrett aus Stahl der gängigen Größe 120 x 38 cm modelliert: Wanne 1,200 x 0,380 m und 20 mm tief, Polster und Bezug 8 mm, Ablage 0,27 x 0,20 m, Gesamtlänge 1,47 m; zwei Rohrgestelle Ø22 x 1,0 mm, 1,14 m lang, 0,40 m unter ihren oberen Enden vernietet, Füße 0,46 m breit; zusammengeklappt 59 mm dick. Massen aus Querschnitt mal Dichte: Rohre 0,518 kg/m, Wanne 2,0 kg, Ablage 0,71 kg, Polster und Bezug 0,47 kg. Nichts ist gemessen; Abmessungen und Massen sind katalogtypische Werte.")

REFERENCES = [
    {"id": "iso-10456-2007", "citation": "ISO 10456:2007 Building materials and products - Hygrothermal properties - Tabulated design values and procedures for determining declared and design thermal values (steel 7800 kg/m3, 50 W/(m K), 450 J/(kg K); polypropylene 910 kg/m3, 0.22 W/(m K), 1800 J/(kg K); rubber 1200 kg/m3, 0.17 W/(m K), 1400 J/(kg K); textile and felt layers 0.05-0.06 W/(m K), 1300 J/(kg K))."},
    {"id": "en-10305-3", "citation": "EN 10305-3:2016 Steel tubes for precision applications - Technical delivery conditions - Part 3: Welded cold sized tubes (steel grade E235: minimum yield strength 235 MPa; outside diameter 22 mm, wall 1.0 mm)."},
    {"id": "en-10346", "citation": "EN 10346:2015 Continuously hot-dip coated steel flat products for cold forming - Technical delivery conditions (DX51D+Z: yield strength at least 140 MPa)."},
    {"id": "incropera-2018", "citation": "Bergman, T. L., Lavine, A. S., Incropera, F. P., DeWitt, D. P. (2018). Fundamentals of Heat and Mass Transfer, 8th ed., Wiley (Table A.11 total emissivities: white paints 0.90-0.93, cloth 0.75-0.90, galvanised sheet metal oxidised 0.28)."},
    {"id": "din-33402-2", "citation": "DIN 33402-2:2020-12 Ergonomie - Körpermaße des Menschen - Teil 2: Werte (elbow height above the standing surface of adults; the ironing surface is set about 0.10 to 0.15 m below it, authored estimate 0.72 to 0.96 m)."},
    {"id": "iec-60311", "citation": "IEC 60311:2016 Electric irons for household or similar use - Methods for measuring performance (soleplate temperature settings marked with one, two and three dots; cotton setting of three dots about 140 to 210 degC)."},
    {"id": "semio-used-household", "citation": "Semio staffage content, used and reclaimed completion 2026-12-23: dimensions, masses and loads authored from catalogue-typical second-hand four-leg steel ironing boards (ironing surface 120 x 38 cm, height 0.70-0.96 m, 5-7 kg, tube Ø22 mm), household irons (1.2-1.6 kg) and laundry masses; tagged authored-estimate, nothing is measured."},
]

ASSUMPTIONS_THERMAL = [
    T("All parts are inert and passive: radiation, convection and contact conduction with heat capacity, no internal heat; the board has no electrical part (0 W, stated on the cover region). The iron is a load and a contact temperature, never a part of the asset.",
      "Alle Teile sind träge und passiv: Strahlung, Konvektion und Kontaktleitung mit Wärmekapazität, keine innere Wärme; das Brett hat kein elektrisches Teil (0 W, an der Region des Bezugs angegeben). Das Bügeleisen ist eine Last und eine Kontakttemperatur, nie ein Teil des Assets."),
    T("Aged surfaces: the washed-out, yellowed cotton cover reads emissivity 0.88 and solar absorptance 0.45 (a new pale cover about 0.35), its scorch mark 0.90 and 0.75; the dulled zinc of tray and rest 0.28 instead of about 0.13 for bright new zinc (authored estimates after Incropera Table A.11); the white powder coat 0.90 and 0.30.",
      "Gealterte Oberflächen: der ausgewaschene, vergilbte Baumwollbezug hat Emissionsgrad 0,88 und solare Absorption 0,45 (ein neuer heller Bezug etwa 0,35), sein Brandfleck 0,90 und 0,75; das matt angelaufene Zink von Wanne und Ablage 0,28 statt etwa 0,13 bei blankem neuem Zink (Schätzwerte nach Incropera Tabelle A.11); die weiße Pulverbeschichtung 0,90 und 0,30."),
    T("Each region has one layer: cover and pad 8 mm (0.05 W/(m K)), tray sheet 0.8 mm, rest sheet 1 mm, tube wall 1 mm (steel 50 W/(m K), 7850 kg/m3, 450 J/(kg K)), cap wall 2 mm (polypropylene of ISO 10456). Areas are the outer surfaces of the 1:50 model.",
      "Jede Region hat eine Schicht: Bezug und Polster 8 mm (0,05 W/(m K)), Wannenblech 0,8 mm, Ablageblech 1 mm, Rohrwand 1 mm (Stahl 50 W/(m K), 7850 kg/m3, 450 J/(kg K)), Kappenwand 2 mm (Polypropylen nach ISO 10456). Die Flächen sind die Außenflächen des 1:50-Modells."),
    T("Indoors (depot at 18 degC, no sun). Stored, the caps stand on the floor at 17 degC; carried, the hands warm 3 % of the cover to 32 degC; in use the soleplate of an iron at the cotton setting (150 degC at the cloth, IEC 60311 three dots 140 to 210 degC) covers 4 % of the cover and the shirt 20 %; parked, the soleplate keeps 18 % of the rest at 160 degC.",
      "Innenraum (Lager bei 18 °C, keine Sonne). Gelagert stehen die Kappen auf dem 17 °C warmen Boden; getragen erwärmen die Hände 3 % des Bezugs auf 32 °C; in Gebrauch bedeckt die Sohle eines Bügeleisens in Baumwollstufe (150 °C am Stoff, IEC 60311 drei Punkte 140 bis 210 °C) 4 % des Bezugs und das Hemd 20 %; abgestellt hält die Sohle 18 % der Ablage auf 160 °C."),
]

ASSUMPTIONS_STRUCTURE = [
    T("Stored: the folded board (6.7 kg) stands on the two caps of its rear foot and leans 10 degrees back; the two caps of its front foot press against the wall 1.47 m up with about 5 N, held by friction 0.5 on the floor.",
      "Gelagert: das geklappte Brett (6,7 kg) steht auf den beiden Kappen seines hinteren Fußes und lehnt 10 Grad zurück; die beiden Kappen seines vorderen Fußes drücken in 1,47 m Höhe mit etwa 5 N an die Wand, gehalten von der Reibung 0,5 am Boden."),
    T("Carried: the lower hand is a pin on the left edge 0.95 m from the nose, the upper hand a vertical roller on the right edge 0.50 m from the nose; the centre of mass lies between them, so both carry upwards.",
      "Getragen: die untere Hand ist ein Gelenklager an der linken Kante 0,95 m von der Spitze, die obere ein senkrechtes Rollenlager an der rechten Kante 0,50 m von der Spitze; der Schwerpunkt liegt dazwischen, beide tragen nach oben."),
    T("Set up: the two frames are a scissor riveted 0.40 m below their tops; the inner frame hinges in two brackets 0.36 m from the nose, the top of the outer frame sits in a notch of the rail, so the board rests on four caps 1.03 m apart (rear feet 0.32 m in front of the end of the rest, front feet 0.12 m behind the nose). Ironing presses with the weight of the iron (1.4 kg) and 20 N of the hand 0.45 m from the nose; the parked iron stands 0.19 m beyond the rear feet and cannot tip the board (3 N m against 38 N m).",
      "Aufgestellt: die beiden Gestelle sind eine Schere, 0,40 m unter ihren oberen Enden vernietet; das innere Gestell lagert in zwei Laschen 0,36 m von der Spitze, das obere Ende des äußeren sitzt in einer Raste der Schiene, das Brett steht so auf vier Kappen im Abstand von 1,03 m (hintere Füße 0,32 m vor dem Ende der Ablage, vordere 0,12 m hinter der Spitze). Beim Bügeln drücken das Gewicht des Eisens (1,4 kg) und 20 N der Hand 0,45 m von der Spitze; das abgestellte Eisen steht 0,19 m hinter den hinteren Füßen und kann das Brett nicht kippen (3 N m gegen 38 N m)."),
    T("Members: each frame two welded precision tubes Ø22 x 1.0 mm of E235 (EN 10305-3; A 1.32e-4 m2, I 7.3e-9 m4 for the pair), the tray a pressed pan of galvanised sheet DX51D (EN 10346) with a 20 mm rim. Masses are section x density (steel 7850 kg/m3): tubes 0.518 kg/m, inner frame 1.61 kg, outer frame 1.61 kg, board 3.52 kg.",
      "Stäbe: jedes Gestell zwei geschweißte Präzisionsrohre Ø22 x 1,0 mm aus E235 (EN 10305-3; A 1,32e-4 m2, I 7,3e-9 m4 für das Paar), die Wanne eine gepresste Schale aus verzinktem Blech DX51D (EN 10346) mit 20 mm Rand. Massen aus Querschnitt mal Dichte (Stahl 7850 kg/m3): Rohre 0,518 kg/m, inneres Gestell 1,61 kg, äußeres Gestell 1,61 kg, Brett 3,52 kg."),
]


def decisions(silhouette, retained, merged, omitted, thin, hatching, styles, overlays):
    """🗒️ The eight decision texts of one representation."""
    return {"silhouette": T(*silhouette), "retained": T(*retained), "merged": T(*merged), "omitted": T(*omitted), "thinElements": T(*thin), "hatching": T(*hatching), "styles": T(*styles), "overlays": T(*overlays)}


NO_HATCH = ("None: no part is cut.", "Keine: kein Teil ist geschnitten.")
TONES = ("Cover 0.84, scorch 0.38, zinc 0.55 to 0.70, white tube 0.86, white caps 0.93, black rubber 0.15.", "Bezug 0,84, Brandfleck 0,38, Zink 0,55 bis 0,70, weißes Rohr 0,86, weiße Kappen 0,93, schwarzer Gummi 0,15.")
OVERLAYS = ("One shape per part and region: cover, tray, rest, legs and plastics each carry their own thermal region.", "Eine Form je Teil und Region: Bezug, Wanne, Ablage, Beine und Kunststoffteile tragen je ihre eigene thermische Region.")

REP_DECISIONS = {
    50: decisions(
        ("Folded board 6.0 x 30.0 mm in the side view and 9.3 mm wide from ahead: every part is drawn as the solid it is and placed by its bone, so the three views agree in every pose. Side: the 22 mm cover over the tray rim, the rest plate on its rods, the notched rail, the two frames in one plane with their four feet. Front: the tapered ironing surface with the scorch mark, the rest below it, the feet standing out left and right behind the nose and under the rest.",
         "Geklapptes Brett 6,0 x 30,0 mm in der Seitenansicht und 9,3 mm breit von vorn: jedes Teil ist als der Körper gezeichnet, der es ist, und von seinem Knochen platziert, die drei Ansichten stimmen so in jeder Pose überein. Seite: der 22-mm-Bezug über dem Wannenrand, die Ablage auf ihren Stäben, die Rastschiene, die beiden Gestelle in einer Ebene mit ihren vier Füßen. Vorn: die verjüngte Bügelfläche mit dem Brandfleck, darunter die Ablage, die Füße links und rechts hinter der Spitze und unter der Ablage."),
        ("Tray 20 mm, cover 22 mm, rest plate 12 mm on two rods Ø8, rail with five notches, two hinge brackets, wire lever Ø6 with its grip Ø14, eight tubes Ø22, four foot caps Ø26, two scissor rivets Ø10.",
         "Wanne 20 mm, Bezug 22 mm, Ablageblech 12 mm auf zwei Stäben Ø8, Rastschiene mit fünf Rasten, zwei Lagerlaschen, Drahthebel Ø6 mit Griff Ø14, acht Rohre Ø22, vier Fußkappen Ø26, zwei Scherenniete Ø10."),
        ("Pad and cover are one shape; the expanded metal lies inside the tray outline.", "Polster und Bezug sind eine Form; das Streckmetall liegt im Umriss der Wanne."),
        ("The mesh pattern of the expanded metal, the drawstring of the cover, the weave of the cloth, screws and spot welds.", "Das Muster des Streckmetalls, die Kordel des Bezugs, das Gewebe, Schrauben und Schweißpunkte."),
        ("Tubes at their true Ø22 with a 0.18 mm pen (0.62 mm wide), rods, lever, rivets and brackets with a 0.13 mm pen.", "Rohre in wahren Ø22 mit 0,18-mm-Stift (0,62 mm breit), Stäbe, Hebel, Niete und Laschen mit 0,13-mm-Stift."),
        NO_HATCH, TONES, OVERLAYS),
    100: decisions(
        ("Folded board 3.0 x 15.0 mm and 4.7 mm wide: tray and cover as two plain slabs on an outline of 18 points, the rest plate, the rail as a plain strip, the two frames and their feet; the scorch mark a blot of seven points.",
         "Geklapptes Brett 3,0 x 15,0 mm und 4,7 mm breit: Wanne und Bezug als zwei glatte Platten auf einem Umriss aus 18 Punkten, das Ablageblech, die Schiene als glatter Streifen, die beiden Gestelle mit ihren Füßen; der Brandfleck ein Fleck aus sieben Punkten."),
        ("Tray, cover, rest, rail, two hinge brackets 20 mm wide, eight tubes Ø22, four caps Ø26.", "Wanne, Bezug, Ablage, Schiene, zwei 20 mm breite Lagerlaschen, acht Rohre Ø22, vier Kappen Ø26."),
        ("The rods of the rest into its plate (15 mm), the notches into the rail, the mesh into the tray.", "Die Stäbe der Ablage in ihr Blech (15 mm), die Rasten in die Schiene, das Streckmetall in die Wanne."),
        ("Lever and grip (6 and 14 mm), the scissor rivets (10 mm).", "Hebel und Griff (6 und 14 mm), die Scherenniete (10 mm)."),
        ("Tubes at their true Ø22 with a 0.18 mm pen (0.40 mm wide).", "Rohre in wahren Ø22 mit 0,18-mm-Stift (0,40 mm breit)."),
        NO_HATCH, TONES, OVERLAYS),
    200: decisions(
        ("Folded board 1.5 x 7.5 mm and 2.3 mm wide: the board as tray, cover and rest plates on an outline of 12 points with a blunt nose, the frames as tubes with plugged feet, one bracket and the rail as bars; the scorch mark a blot of five points.",
         "Geklapptes Brett 1,5 x 7,5 mm und 2,3 mm breit: das Brett als Wannen-, Bezugs- und Ablageplatte auf einem Umriss aus 12 Punkten mit stumpfer Spitze, die Gestelle als Rohre mit Fußstopfen, eine Lasche und die Schiene als Stäbe; der Brandfleck ein Fleck aus fünf Punkten."),
        ("Tray 14 mm, cover 20 mm, rest 14 mm, rail 30 mm wide, one bracket bar, eight tubes Ø22, four caps Ø30.", "Wanne 14 mm, Bezug 20 mm, Ablage 14 mm, Schiene 30 mm breit, ein Laschenstab, acht Rohre Ø22, vier Kappen Ø30."),
        ("The two hinge brackets into one bar across, the rail widened from 16 to 30 mm, the caps from Ø26 to Ø30.", "Die beiden Lagerlaschen zu einem Querstab, die Schiene von 16 auf 30 mm verbreitert, die Kappen von Ø26 auf Ø30."),
        ("Lever, grip, rivets, rods and the rounded corners of the rest.", "Hebel, Griff, Niete, Stäbe und die gerundeten Ecken der Ablage."),
        ("Tubes at their true Ø22 with a 0.18 mm pen (0.29 mm wide, 0.24 mm at 1:350).", "Rohre in wahren Ø22 mit 0,18-mm-Stift (0,29 mm breit, 0,24 mm bei 1:350)."),
        NO_HATCH, TONES, OVERLAYS),
    500: decisions(
        ("Folded board sign 0.6 x 3.0 mm and 0.9 mm wide: three widened plates for tray, cover and rest on an outline of eight points, each frame as one widened panel 30 mm thick with its foot bar. It keeps the characteristic outline: the tapered nose, the tongue of the rest and the feet standing out on both sides.",
         "Zeichen des geklappten Bretts 0,6 x 3,0 mm und 0,9 mm breit: drei verbreiterte Platten für Wanne, Bezug und Ablage auf einem Umriss aus acht Punkten, jedes Gestell als eine verbreiterte, 30 mm dicke Tafel mit ihrem Fußstab. Es behält den kennzeichnenden Umriss: die verjüngte Spitze, die Zunge der Ablage und die beidseits vorstehenden Füße."),
        ("Tray, cover, rest, two frame panels, two foot bars.", "Wanne, Bezug, Ablage, zwei Gestelltafeln, zwei Fußstäbe."),
        ("Widened for print: the board from 30 to 40 mm (tray 20, cover 22 mm, 5 mm proud on both faces), the two tubes of each frame merged into one panel 30 mm thick (their 0.3 m gap is 0.3 mm of paper at 1:1000 and would close under the pen), feet and caps into one bar Ø30, the rest plate from 12 to 22 mm; the folded pack grows from 59 to 68 mm.",
         "Für den Druck verbreitert: das Brett von 30 auf 40 mm (Wanne 20, Bezug 22 mm, beidseits 5 mm vorstehend), die beiden Rohre jedes Gestells zu einer 30 mm dicken Tafel verschmolzen (ihr Abstand von 0,3 m ist bei 1:1000 0,3 mm Papier und liefe unter dem Stift zu), Füße und Kappen zu einem Stab Ø30, das Ablageblech von 12 auf 22 mm; das geklappte Paket wächst von 59 auf 68 mm."),
        ("Rail, brackets, lever, rivets, the cross tubes at the leg tops, the scorch mark.", "Schiene, Laschen, Hebel, Niete, die Querrohre an den Beinenden, der Brandfleck."),
        ("Every shape under a 0.25 mm pen, so the panels and bars print 0.31 mm wide and still 0.28 mm at 1:1000.", "Jede Form unter 0,25-mm-Stift, Tafeln und Stäbe drucken so 0,31 mm breit und bei 1:1000 noch 0,28 mm."),
        NO_HATCH, ("Cover 0.84, zinc 0.60 to 0.70, white tube 0.86, caps 0.93 and 0.15.", "Bezug 0,84, Zink 0,60 bis 0,70, weißes Rohr 0,86, Kappen 0,93 und 0,15."), OVERLAYS),
}

VOLUME_DECISIONS = {
    50: [
        T("1:50 is the full board at its 7.5 mm feature: the tray a 20 mm rim ring with the 4 mm expanded-metal sheet inside (declared sheet), the cover a 22 mm slab 4 mm proud of the rim, the rest plate 12 mm on two Ø8 rods (slender), the rail a strip with its five notches cut out, two hinge brackets, the wire lever Ø6 (slender) with its rubber grip, both frames as four tubes Ø22 with their cross tubes, feet and caps Ø26 (the replaced rubber cap 8 mm longer), two rivets Ø10 through the scissor.",
          "1:50 ist das ganze Brett bei seinem 7,5-mm-Merkmal: die Wanne ein 20-mm-Randring mit dem 4-mm-Streckmetallblech darin (als Blech erklärt), der Bezug eine 22-mm-Platte, 4 mm über den Rand vorstehend, das Ablageblech 12 mm auf zwei Stäben Ø8 (schlank), die Schiene ein Streifen mit ihren fünf ausgeschnittenen Rasten, zwei Lagerlaschen, der Drahthebel Ø6 (schlank) mit Gummigriff, beide Gestelle als vier Rohre Ø22 mit Querrohren, Füßen und Kappen Ø26 (die ersetzte Gummikappe 8 mm länger), zwei Niete Ø10 durch die Schere."),
        T("Traces of use as geometry: the scorch mark is a 1 mm texture solid in the shape of a soleplate on the cover, the black rubber cap replaces a lost white one. Thermal: every body solid is the surface of its region. Structure: the tray as a plate member inset 20 mm, the tubes as the members they are, joints at the two brackets, the two rivets and the notch, mass markers at the three centres of mass.",
          "Gebrauchsspuren als Geometrie: der Brandfleck ist ein 1 mm dicker Texturkörper in Form einer Bügelsohle auf dem Bezug, die schwarze Gummikappe ersetzt eine verlorene weiße. Thermisch: jeder Körper ist die Oberfläche seiner Region. Tragwerk: die Wanne als um 20 mm eingerückte Platte, die Rohre als die Stäbe, die sie sind, Gelenke an den beiden Laschen, den beiden Nieten und der Raste, Massenmarken an den drei Schwerpunkten."),
    ],
    100: [
        T("1:100 at its 15 mm feature: tray and cover are two plain slabs on an outline of 18 points, the rest plate takes its rods in (15 mm), the rail is a plain strip, the brackets are 20 mm wide, the caps Ø26 x 34 mm; lever, grip and rivets are left out. The tubes keep Ø22. Structure: plate member inset 30 mm, joints at the brackets, the scissor and the notch.",
          "1:100 bei seinem 15-mm-Merkmal: Wanne und Bezug sind zwei glatte Platten auf einem Umriss aus 18 Punkten, das Ablageblech nimmt seine Stäbe auf (15 mm), die Schiene ist ein glatter Streifen, die Laschen sind 20 mm breit, die Kappen Ø26 x 34 mm; Hebel, Griff und Niete entfallen. Die Rohre behalten Ø22. Tragwerk: Platte um 30 mm eingerückt, Gelenke an den Laschen, der Schere und der Raste."),
    ],
    200: [
        T("1:200 at its 30 mm feature: tray 14 mm, cover 20 mm and rest 14 mm as plates on an outline of 12 points (drawn at these thicknesses), one bracket bar across, the rail a bar 30 mm wide, caps Ø30 x 40 mm; the tubes keep their true Ø22, which the drawing of their feet states. Structure: plate member inset 40 mm, one pivot joint, the scissor joints and the notch.",
          "1:200 bei seinem 30-mm-Merkmal: Wanne 14 mm, Bezug 20 mm und Ablage 14 mm als Platten auf einem Umriss aus 12 Punkten (in diesen Dicken gezeichnet), ein Laschenstab quer, die Schiene ein 30 mm breiter Stab, Kappen Ø30 x 40 mm; die Rohre behalten ihre wahren Ø22, die die Zeichnung ihrer Füße angibt. Tragwerk: Platte um 40 mm eingerückt, ein Drehgelenk, die Scherengelenke und die Raste."),
    ],
    500: [
        T("Minimal: 1:500 at its 75 mm feature, widened for print: tray (20 mm) and cover (22 mm) as plates on an outline of eight points, together 40 mm instead of 30, the rest plate 22 mm instead of 12, each frame one panel 30 mm thick instead of two tubes Ø22, each foot one bar Ø30 that takes its caps in (the caps stay as Ø31 x 75 mm surfaces of their region in the thermal list); rail, brackets, lever and scorch mark are left out. The folded pack is 68 mm thick instead of 59. Structure: plate member inset 50 mm, the frame panels and foot bars; the connections lie inside the members at this scale. The model is already minimal: one solid per region and tube.",
          "Minimal: 1:500 bei seinem 75-mm-Merkmal, für den Druck verbreitert: Wanne (20 mm) und Bezug (22 mm) als Platten auf einem Umriss aus acht Punkten, zusammen 40 statt 30 mm, das Ablageblech 22 statt 12 mm, jedes Gestell eine 30 mm dicke Tafel statt zweier Rohre Ø22, jeder Fuß ein Stab Ø30, der seine Kappen aufnimmt (die Kappen bleiben als Flächen Ø31 x 75 mm ihrer Region in der thermischen Liste); Schiene, Laschen, Hebel und Brandfleck entfallen. Das geklappte Paket ist 68 statt 59 mm dick. Tragwerk: Platte um 50 mm eingerückt, die Gestelltafeln und Fußstäbe; die Verbindungen liegen in diesem Maßstab in den Stäben. Das Modell ist bereits minimal: ein Körper je Region und Rohr."),
    ],
}
