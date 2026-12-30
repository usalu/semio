---
name: en1992
kind: user
---

# EN 1992 Concrete

Shared guide: [norm](../../README.md).

## English

### Status

The state of the tests changes with every run and is not written here; run them with `repo run @semio-tech/norm-en1992-rs:test` (Rust) and `repo run @semio-tech/norm-en1992:test` (TypeScript). Reinforcement, tendon, punching, anchor and fire pictures are drawn only from the data in the model.

### What is covered

174 catalogue entries in 12 groups (function level, member checks use the same functions): materials and time effects; section resistance (strain compatibility with parabola-rectangle block, N-M curve, constant-N slice of the biaxial surface); shear and torsion; punching and struts (links, perimeters for edge and corner columns, strut-and-tie truss solver); detailing (bond, laps, anchorage); serviceability (stresses, crack width by 7.3.4, deflection, l/d limit); prestress and fatigue; fire (ISO 834 field, 500 degree isotherm, zone method, tabulated data of EN 1992-1-2); bridges and liquid-retaining structures; fastenings to concrete (EN 1992-4: steel, cone, pull-out, splitting, pry-out, edge, interaction, groups); second-order models (nominal curvature and stiffness, general method); annex parts (membrane reinforcement, surface reinforcement, frame corners, corbels, warping torsion, time-dependent behaviour, sandwich shells).

### Not covered

Not drawn: friction and slip losses along the tendon (the force diagram shows constant P0 and Pm,inf). The outer punching perimeter u_out appears only for slabs with stud rows. Link cages follow the outline of the section; inner legs are not drawn.

Idealisations of the member checks: a continuous member is calculated as an end span beside an equal, equally loaded span, an inner span is entered as fixed at both ends. Permanent actions of one row are one source with one factor. Accidental combinations use the accidental strengths of concrete and reinforcement; anchor steel keeps the persistent factor, which is on the safe side. Equilibrium (EQU) and seismic combinations are not formed. An anchor action entered as a line load counts as a force, because the document holds no loaded length. The quasi-permanent crack width counts a section as cracked when the characteristic combination cracks it, because cracks do not close again; without a characteristic effect it is taken as cracked and the check says so. The deflection decides cracking in the same way and includes the shrinkage curvature. An empty or zero input never drops a check: a load without the data that carry it (punching data, links, buckling length, span, anchor lever arm) fails, and a missing demand (column load, bridge stresses, tightness class or its inputs, bearing width) is an unverified basis; both name the field. A number outside its schema bound (a width of 0, a negative cover) fails under its field name, and the member or anchor gets no other check. A member without a fire block gets a row that no fire requirement is entered. A design case that needs a fallback value for an input stays an unverified basis and names the value, unless a clause states the value or it is on the safe side; a section that cannot carry the entered forces fails.

Ranges of our model: lengths and coordinates up to 1000 m, 1000 bars per layer, 100 studs per row, 100 link legs, concrete strengths up to 100 MPa, steel strengths up to 3000 MPa and moduli up to 1,000,000 MPa, and for the fire field sides from 0.02 m, heated sides up to 2.5 m and 240 minutes. Beyond them the row "outside the range of our model" names the field and stays "Unverified basis". Beyond a length or count the member or anchor has no other check, and the scene leaves out what the refused row describes; beyond the fire range only the bending check in fire and the fire pictures are missing. These are limits of the program, not of the standard. A concrete strength below C12/15, the first class of Table 3.1, leaves the checks that read it open. A cover as large as the section, or an effective depth that ends in the cover or outside the section, fails under its field, and the member has no other check. A placed bar counts in full in every resistance; one with an entered length has its own row, which passes when the bar runs through the member, stays open when it ends inside, because the document holds no moment line, and fails when the bar is too short to be anchored on both sides of a section. The search for a remedy has a limit of effort: when even eight times the planned dimensions do not help, or the limit is reached, the row says so and offers no value; fire remedies are found in steps of 10 mm. The scene draws at most 200 bars of a layer, 50 lapped pieces of a bar, 16 links of a member and 40 cracks, and its labels say when it draws fewer than calculated.

### Unverified values (NA-DE and others)

A check that rests on one has the status "Unverified basis", which is not a compliant verdict, and lists the ids of the values. A held limit whose numbers exist only in the program (for example the moment transfer at an edge column and the simplified fatigue check of concrete) and a held strut-and-tie row, whose truss the program sets itself, have the same status. No value of the German annex is verified yet; of the recommended EN values only some are. Unverified are among others: accidental alpha_cc (DE 0.85) and gamma_c (DE 1.3) against 1.0 and 1.2 in the specification; DE punching k1 and the V_Rd,max factor (1.4 v_Rd,c); the wall edge factor beta 1.35; strut and node strengths (DE 1.1/0.75/0.75); the quasi-permanent prestress stress (0.65 f_pk); friction and unbonded values; crack-width limits for prestress and liquid tightness; the l/d DE cap and lambda_lim DE limit; the DE cover table by structural class; minimum column reinforcement (DE 0.15); maximum slab bar spacing (DE 250); every fire table value; redistribution factors (DE 0.64/0.8); bridge cover and fct limits; gamma_s fatigue values; tie forces; spalling addition. The prestressing S-N values (185/150/120/80 MPa), Tables 7.2N/7.3N, 6.1 and 3.1 are coded as literals and not registered as NDPs. Verdicts and colours always come from the report, not from these pictures.

### Workspace

The editor and the viewer open in three handcrafted modes, each with its own window tree on desktop, tablet and phone: Sections (RC section designer in the centre, strain and stress block and M-N interaction beside it, member list and inputs on the left), Members (3D model over the member diagrams, checks, section tabs) and Serviceability (crack width panel, diagrams, checks). The four signature windows draw the section (concrete outline, cover, bars), the strain and stress block, the M-N interaction and the crack width with tension layers; each has a table twin and a text alternative. In the editor they edit through the event-sourced commands setField, insertItem and removeItem (bar count, bar diameter, add or remove a layer, cover by dragging the cover marker); the viewer shows the same windows read-only. The workspaces are declared with the shared Workspace building block and registered for the shell; the language-agnostic fixtures are the files 🧪️tests/🖐️handcrafted/🔣️.json of the editor and the viewer.

### 3D views

Concrete member or plate with deflected shape, governing utilisation and clause badge; cover shell (red when the cover check fails); one bar per reinforcement bar with per-station flexure utilisation, labels and anchorage-length dimensions; link cage with 135 degree hooks; parabolic tendon with duct and P/e label; supports and load glyphs; crack pattern (with s_r,max, width exaggerated x10) when the crack check exists; 500 degree isotherm and reduced section at the start face; N-My-Mz capacity surface with the design point and margin; punching: column prism and the rounded perimeters u0 and u1 clipped at edges and corners; anchors: block, shaft with head, base plate, 35 degree cone cut at the edge distance, tension and shear glyphs, shear-cone failure glyph.

### Diagrams (table twins)

Interaction N-M (capacity polygon, design point, utilisation ray), stress block (strain plane, block, neutral axis), tendon eccentricity (draggable marker), tendon force, deflection (L/250, L/500), fire section and fire capacity, material laws, creep and shrinkage, prestress loss and limit, moment-curvature, crack width against moment, crack pattern, shear, torsion and shear, strut-and-tie, bond and anchorage, fatigue stress range, second-order effects, liquid pressure.

### Editable handles

Span, width, height, effective depth, cover, link spacing, layer count and diameter (catalogue values), tendon eccentricity, fire axis distance, column width and depth, anchor h_ef, diameter and edge distance c1. Section corners, single bar positions and tendon control points are edited the same way when the member defines them.

### Worked examples

Shipped examples: compliant office frame, compliant prestressed beam, failing prestressed beam, failing under-reinforced section, liquid-retaining FEM anchor.

1. Open "failing under-reinforced": the flexure check fails with a cross and diagonal hatching; the N-M diagram shows the demand outside the polygon. Drag the layer-diameter handle through the catalogue sizes until the check no longer fails; it then reads Unverified basis, because the values are not confirmed. The remedy chip proposes the required area.
2. Open "compliant prestressed beam": drag the tendon eccentricity marker in the diagram; the 3D tendon follows and the stress and crack checks update.
3. Select a column in the office frame and widen it with the width handle: the punching perimeters change.

Reference values (hand values from the specification): second-order example E-11 gives e2 = 18.66 mm; the catalogue is compared with a Python oracle using shapely and scipy.

## Deutsch

### Stand

Die TypeScript-Tests bestehen, und die Schema-Zwillinge weichen nicht voneinander ab (22.12.2026). Der aktuelle Rust-Code ist noch nicht geprüft oder getestet. Bewehrung, Spannglied, Durchstanzen, Dübel und Brand werden nur aus den Daten des Modells gezeichnet.

### Was abgedeckt ist

174 Katalogeinträge in 12 Gruppen (Funktionsebene; die Bauteilnachweise nutzen dieselben Funktionen): Baustoffe und zeitabhängige Effekte; Querschnittstragfähigkeit (Dehnungsverträglichkeit mit Parabel-Rechteck-Block, N-M-Kurve, Schnitt der zweiachsigen Fläche bei konstantem N); Querkraft und Torsion; Durchstanzen und Druckstreben (Schubbewehrung, Rundschnitte für Rand- und Eckstützen, Fachwerklöser für Stabwerkmodelle); Konstruktion (Verbund, Übergreifung, Verankerung); Gebrauchstauglichkeit (Spannungen, Rissbreite nach 7.3.4, Durchbiegung, l/d-Grenze); Vorspannung und Ermüdung; Brand (ISO-834-Feld, 500-Grad-Isotherme, Zonenmethode, Tabellen der EN 1992-1-2); Brücken und Flüssigkeitsbehälter; Befestigungen im Beton (EN 1992-4: Stahl, Betonausbruch, Herausziehen, Spalten, Betonkantenbruch, Interaktion, Gruppen); Modelle zweiter Ordnung (Nennkrümmung und Nennsteifigkeit, allgemeines Verfahren); Anhangsteile (Bewehrung für ebenen Spannungszustand, Oberflächenbewehrung, Rahmenecken, Konsolen, Wölbkrafttorsion, zeitabhängiges Verhalten, Schalenelemente im Sandwichmodell).

### Nicht abgedeckt

Nicht gezeichnet: Reibungs- und Schlupfverluste entlang des Spannglieds (das Kraftdiagramm zeigt konstantes P0 und Pm,inf). Der äußere Rundschnitt u_out erscheint nur bei Platten mit Dübelreihen. Bügelkörbe werden nur als Rechteckkorb gezeichnet.

Vereinfachungen der Bauteilnachweise: Ein Durchlaufträger wird als beidseitig eingespanntes Feld gerechnet (qL²/12 über den Stützen, qL²/24 im Feld), weil das Dokument keine Felderzahl enthält. Ständige Einwirkungen einer Zeile sind eine Ursache mit einem Beiwert. Außergewöhnliche Kombinationen verwenden die außergewöhnlichen Festigkeiten von Beton und Betonstahl; Ankerstahl behält den Beiwert der ständigen Situation, das liegt auf der sicheren Seite. Kombinationen für das Gleichgewicht (EQU) und für Erdbeben werden nicht gebildet. Eine als Linienlast eingegebene Ankereinwirkung zählt als Kraft, weil das Dokument keine Belastungslänge enthält. Die quasi-ständige Rissbreite zählt einen Querschnitt als gerissen, wenn ihn die charakteristische Kombination reißen lässt, weil sich Risse nicht wieder schließen; ohne charakteristische Einwirkung gilt er als gerissen, und der Nachweis sagt das. Die Durchbiegung entscheidet weiterhin mit dem quasi-ständigen Moment über die Rissbildung. Eine leere oder auf 0 gesetzte Eingabe lässt keinen Nachweis entfallen: Eine Last ohne die Angaben, die sie aufnehmen (Durchstanzen, Bügel, Knicklänge, Stützweite, Hebelarm des Dübels), ist nicht erfüllt, und eine fehlende Beanspruchung (Stützenlast, Brückenspannungen, Dichtheitsklasse oder ihre Eingaben, Auflagerbreite) ist eine ungeprüfte Grundlage; beide nennen das Feld. Eine Zahl außerhalb ihrer Schemagrenze (Breite 0, negative Betondeckung) ist unter ihrem Feldnamen nicht erfüllt, und das Bauteil oder der Dübel erhält keinen weiteren Nachweis. Ein Bauteil ohne Brandangaben erhält eine Zeile, dass keine Brandschutzanforderung angegeben ist. Ein Bemessungsfall, der für eine Eingabe einen Ersatzwert braucht, bleibt eine ungeprüfte Grundlage und nennt den Wert, außer eine Normstelle gibt ihn an oder er liegt auf der sicheren Seite; ein Querschnitt, der die eingegebenen Schnittgrößen nicht aufnehmen kann, ist nicht erfüllt.

Bereiche unseres Modells: Längen und Koordinaten bis 1000 m, 1000 Stäbe je Lage, 100 Dübel je Reihe, 100 Bügelschnitte und für das Temperaturfeld Seiten ab 0,02 m, beflammte Seiten bis 2,5 m und 240 Minuten. Darüber nennt die Zeile "außerhalb des Bereichs unseres Modells" das Feld und bleibt "Ungeprüfte Grundlage". Bei einer Länge oder Anzahl hat das Bauteil oder der Dübel keinen weiteren Nachweis, und die Szene lässt weg, was die abgelehnte Zeile beschreibt; außerhalb des Brandbereichs fehlen nur der Biegenachweis im Brandfall und die Brandbilder. Das sind Grenzen des Programms, nicht der Norm. Die Szene zeichnet höchstens 200 Stäbe einer Lage, 50 gestoßene Stücke eines Stabs und 40 Risse, und ihre Beschriftungen sagen, wenn weniger gezeichnet als berechnet ist.

### Ungeprüfte Werte (NA-DE und andere)

Ein Nachweis, der auf einem solchen Wert beruht, hat den Status "Ungeprüfte Grundlage", der kein Konformitätsnachweis ist, und nennt die Kennungen der Werte. Denselben Status haben eine eingehaltene Grenze, deren Zahlen nur im Programm stehen (zum Beispiel die Momentenübertragung an einer Randstütze und der vereinfachte Ermüdungsnachweis des Betons), und eine eingehaltene Stabwerkzeile, deren Fachwerk das Programm selbst festlegt. Noch kein Wert des deutschen Anhangs ist geprüft, von den empfohlenen EN-Werten nur einige. Ungeprüft sind unter anderem: außergewöhnliches alpha_cc (DE 0,85) und gamma_c (DE 1,3) gegenüber 1,0 und 1,2 in der Spezifikation; DE-k1 beim Durchstanzen und der V_Rd,max-Faktor (1,4 v_Rd,c); der Wandrandbeiwert beta 1,35; Streben- und Knotenfestigkeiten (DE 1,1/0,75/0,75); die quasi-ständige Spannstahlspannung (0,65 f_pk); Reibungs- und Werte ohne Verbund; Rissbreitengrenzen für Vorspannung und Dichtigkeit; die DE-Kappung von l/d und die DE-Grenze lambda_lim; die DE-Betondeckungstabelle nach Expositionsklasse; Mindestbewehrung von Stützen (DE 0,15); größter Stababstand in Platten (DE 250); jeder Brandtabellenwert; Umlagerungsfaktoren (DE 0,64/0,8); Brückendeckung und fct-Grenzen; gamma_s bei Ermüdung; Zugkräfte; Abplatzzuschlag. Die Spannstahl-S-N-Werte (185/150/120/80 MPa), die Tabellen 7.2N/7.3N, 6.1 und 3.1 sind als Literale kodiert und nicht als NDP registriert. Urteile und Farben stammen immer aus dem Bericht, nicht aus diesen Bildern.

### Arbeitsbereich

Editor und Viewer öffnen in drei handgefertigten Modi, jeder mit eigenem Fensterbaum für Desktop, Tablet und Telefon: Querschnitte (Stahlbetonquerschnitt in der Mitte, Dehnungs- und Spannungsblock und M-N-Interaktion daneben, Bauteilliste und Eingaben links), Bauteile (3D-Modell über den Bauteildiagrammen, Nachweise, Querschnitts-Reiter) und Gebrauchstauglichkeit (Rissbreitenfenster, Diagramme, Nachweise). Die vier Leitfenster zeichnen den Querschnitt (Betonumriss, Deckung, Stäbe), den Dehnungs- und Spannungsblock, die M-N-Interaktion und die Rissbreite mit Zuglagen; jedes hat einen Tabellenzwilling und eine Textalternative. Im Editor ändern sie über die ereignisbasierten Befehle setField, insertItem und removeItem (Stabanzahl, Stabdurchmesser, Lage hinzufügen oder entfernen, Deckung durch Ziehen der Deckungsmarke); der Viewer zeigt dieselben Fenster schreibgeschützt. Die Arbeitsbereiche sind mit dem gemeinsamen Baustein Workspace deklariert und für die Shell registriert; die sprachunabhängigen Fixtures sind die Dateien 🧪️tests/🖐️handcrafted/🔣️.json von Editor und Viewer.

### 3D-Ansichten

Betonbauteil oder -platte mit verformter Lage, maßgebender Ausnutzung und Abschnittsplakette; Deckungshülle (rot, wenn die Deckungsprüfung fehlschlägt); je Stab ein Bewehrungsstab mit Biegeausnutzung je Stelle, Beschriftungen und Verankerungslängen-Maßen; Bügelkorb mit 135-Grad-Haken; parabelförmiges Spannglied mit Hüllrohr und P/e-Beschriftung; Lager und Lastsymbole; Rissbild (mit s_r,max, Breite zehnfach überhöht), sofern der Rissnachweis existiert; 500-Grad-Isotherme und Restquerschnitt an der Anfangsfläche; Tragfähigkeitsfläche N-My-Mz mit Bemessungspunkt und Reserve; Durchstanzen: Stützenkörper und abgerundete Rundschnitte u0 und u1, an Rändern und Ecken beschnitten; Dübel: Block, Schaft mit Kopf, Ankerplatte, 35-Grad-Kegel am Randabstand abgeschnitten, Zug- und Querkraftsymbole, Versagenssymbol des Ausbruchkegels.

### Diagramme (Tabellenzwillinge)

Interaktion N-M (Tragfähigkeitspolygon, Bemessungspunkt, Ausnutzungsstrahl), Spannungsblock (Dehnungsebene, Block, Nulllinie), Spanngliedausmitte (ziehbarer Marker), Spanngliedkraft, Durchbiegung (L/250, L/500), Brandquerschnitt und Brandtragfähigkeit, Stoffgesetze, Kriechen und Schwinden, Vorspannverlust und -grenze, Momenten-Krümmung, Rissbreite über dem Moment, Rissbild, Querkraft, Torsion und Querkraft, Stabwerkmodell, Verbund und Verankerung, Ermüdungsschwingbreite, Theorie zweiter Ordnung, Flüssigkeitsdruck.

### Editierbare Griffe

Spannweite, Breite, Höhe, statische Nutzhöhe, Betondeckung, Bügelabstand, Lagenzahl und Durchmesser (Katalogwerte), Spanngliedausmitte, Achsabstand im Brandfall, Stützenbreite und -tiefe, Dübeleinbindetiefe h_ef, Durchmesser und Randabstand c1. Querschnittsecken, einzelne Stablagen und Spanngliedstützpunkte lassen sich ebenso bearbeiten, wenn das Bauteil sie definiert.

### Durchgerechnete Beispiele

Mitgelieferte Beispiele: erfüllter Bürorahmen, erfüllter Spannbetonträger, nicht erfüllter Spannbetonträger, nicht erfüllter unterbewehrter Querschnitt, Flüssigkeitsbehälter mit FEM-Dübel.

1. "Nicht erfüllter unterbewehrter Querschnitt" öffnen: Der Biegenachweis schlägt mit Kreuz und diagonaler Schraffur fehl; das N-M-Diagramm zeigt die Beanspruchung außerhalb des Polygons. Den Durchmessergriff der Lage durch die Katalogwerte ziehen, bis der Nachweis nicht mehr fehlschlägt; er lautet dann "Ungeprüfte Grundlage", weil die Werte nicht bestätigt sind. Der Abhilfe-Vorschlag nennt die erforderliche Fläche.
2. "Erfüllter Spannbetonträger" öffnen: den Ausmitten-Marker im Diagramm ziehen; das 3D-Spannglied folgt, Spannungs- und Rissnachweise aktualisieren sich.
3. Im Bürorahmen eine Stütze wählen und mit dem Breitengriff verbreitern: Die Rundschnitte ändern sich.

Referenzwerte (Handwerte aus der Spezifikation): Das Beispiel zur Theorie zweiter Ordnung E-11 ergibt e2 = 18,66 mm; der Katalog wird mit einem Python-Orakel (shapely, scipy) verglichen.
