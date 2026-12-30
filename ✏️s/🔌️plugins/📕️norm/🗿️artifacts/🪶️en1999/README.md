---
name: en1999
kind: user
---

# EN 1999 Aluminium

Shared guide: [norm](../../README.md).

## English

### Status

Implemented in Rust with generated TypeScript, JSON Schema, Protocol Buffers and GraphQL twins, and checked against independent Python oracles (own implementation, sectionproperties, sympy, scipy, anastruct). All 185 national parameter rows of EN 1999 in the shared registry have the status `unverified`: no normative value has been confirmed against the printed standard yet.

### What is covered

Members are evaluated for every EN 1990 combination (6.10a/b per leading action, serviceability, fire), connections for the ultimate and the frequent combinations, sheets and shells for the ultimate combinations; the highest utilisation per check id is kept. Where actions oppose each other, a relieving permanent action takes gamma_G,inf = 1.0 and a relieving variable action is left out, decided per effect within one combination. Line loads are N/m over the whole span, whatever the source of the action.

- Material and section: alloy bands (6082-T6 with two thickness bands; an unknown alloy fails); HAZ strips (b_haz 20/30/35/40 mm, wider for TIG and T-junctions) with rho_o,haz and rho_u,haz; classification by beta/epsilon (class 4 gives a warning and the effective section applies); effective thickness rho_c; edge-stiffened outstands.
- Cross-section: tension, compression, bending about both axes (shape factor capped at 1.25), shear, torsion, shear with torsion, bending with shear, N-M interaction (class 1/2 exponent form; class 3/4 or HAZ linear, with delta M = N e_N for class 4).
- Stability: flexural and torsional buckling (kappa for welded sections, omega_x for a localized transverse weld), lateral-torsional buckling, 6.59/6.60 interaction, free-outline sections with their own section solver.
- Webs: shear buckling per panel, transverse stiffeners, patch loads.
- Connections: bolts (shear, bearing, tension, punching, spacings, block tearing, long joints), rivets (the same without tension and punching), pins, welds (weld metal and HAZ boundary), eccentric fastener groups.
- Serviceability: deflection and stress; an exceeded stress limit is reported as a warning. The limits (span/200, span/100 for a cantilever, 0.8 f_o) are assumptions of this app: EN 1999-1-1 7.2 leaves deflection limits to the project and DIN EN 1999-1-1/NA:2010-12 sets none.
- Fatigue (EN 1999-1-3): range check and Miner sum, also for spectra.
- Fire (EN 1999-1-2): unprotected and insulated member temperature by time stepping, k_0.2proof,theta, buckling and lateral-torsional buckling, critical temperature.
- Cold-formed sheet (1-4) and shells (1-5) with welded shells, fabrication classes A to C and ring stiffeners.

### Workspace

The editor and the read-only viewer open in three handcrafted modes, each with its own window layout on desktop, tablet and mobile: Members (alloy and temper), HAZ and welds (section with heat-affected zones) and Stability (buckling classes). Each mode has one signature window next to the shared outliner, properties, 3D model, checks and diagrams:

- Alloy and temper: a picker of the registered alloy and temper designations with the selected one marked, the product form of the material, the member length and support, and the ρ_haz curves of the chosen alloy over the plate thickness.
- Section and heat-affected zones: the true cross-section profile with its plates (flanges, webs, walls, legs) at their real places and the heat-affected zone of every weld shaded and hatched (b_haz to both sides of the weld, measured from the plate junction and clipped to the plate), rows for width, thickness and weld position of each plate, and the weld runs of the member with add and remove.
- Buckling classes: the cross-section class of every plate (β/ε, class 1 to 4, ρ_c) as table rows, the buckling curves by class and the lateral-torsional curve, with rows for the buckling lengths, the lateral-torsional length and the support.

Every signature window has a text alternative and a table twin, works by keyboard and marks status with a glyph and a word, never colour alone. The editor changes the document only through commands: `setField`, `setFields`, `insertItem`, `removeItem`, `applyRemedy`, `duplicateEntities`, `pasteEntities`, `moveEntity` and `deleteEntities`; the viewer shows the same windows read-only. Labels and norm terms are available in English and German.

### Not covered

Not modelled: intermediate stiffeners and the spring iteration of stiffened elements, tension field action, orthotropic stiffened shells, angles connected through one leg, sheeting from tests, adhesive joints, natural frequencies. Creep in fire is only flagged, not calculated.

Awaiting table values: web crippling of sheets (the check exists and reports that its ten registry coefficients are missing), Annex H method B, exact eta0/gamma0/xi0 and exponent tables, the alpha_max table, the kappa table, the full Table 3.2 for all product forms.

Drawing limits: the M-N polygon ignores M_z and the class 4 shift. Each plate has one weld position. Box and RHS outlines have a hole only with a uniform wall thickness.

### Unverified values

Every EN 1999 row of the registry is `unverified`. Values that are written in the code instead of being read from the registry are equally unverified: the alloy bands, the limits of Table 6.2, the constants C1/C2 of Table 6.3 (internally consistent: rho_c = 1 at beta3 for all 8 rows), the round-tube rule beta = 3 sqrt(D/t), HAZ widths and their TIG and T-junction factors, the torsional curve, the shear buckling rule, bolt strengths, stress areas and hole clearances, punching d_m = 1.5 d, rivet and filler strengths, and the detail categories 14 to 125.

### 3D views

Extrusions from I, channel, angle and round-tube parametric profiles (box and RHS as polygons, with a hole for a uniform wall thickness); HAZ bands (translucent, dotted-hatch weld role, leader with b_haz and rho_o,haz); the effective-section ghost with the local-buckling half-wave overlay and leaders with rho_c and t_eff; buckling and lateral-torsional mode overlay for the governing mode at utilisation 0.5 or more; failure glyphs; supports and lateral restraints; action glyphs (N, V_z, M_y, resultant of the line load); length and depth dimensions bound to fields; clause badge. Connections: connected plate, bolt or rivet grid, fillet weld, HAZ extent slab (b_haz from the document or from the table), selectable group. Cold-formed sheet (top-hat profile), shell (revolved cylinder with r/t label), fire scenario (thermal glyph at the member temperature), fatigue detail (label with Delta sigma_C).

### Diagrams (table twins, each bound to its report check)

Buckling (classes A and B, Euler hyperbola, y and z markers drag the buckling lengths), lateral-torsional buckling (classes 1/2 and 3/4), M_b,Rd over restraint spacing (marker drags L_LT), M-N polygon with ray and demand marker, classification (beta/epsilon against the three class limits), effective thickness rho_c over beta/epsilon, HAZ factors over plate thickness (markers drag the thickness), b_haz over thickness, S-N on log-log axes with seven fixed reference categories next to the detail's own (demand marker drags the cycle count), fire (ISO 834 gas and aluminium temperature against theta_cr; marker drags the duration in minutes), k_0.2proof,theta and k_E,theta, shell chi_x over lambda_x.

### Editable handles

Member length, buckling lengths y and z, L_LT, depth, width, flange and web thickness (round tube: diameter and wall), one weld-position grip per welded plate. Tied plate widths follow the section (matched by value; a plate whose width was edited away from the formula is no longer dragged along). Connection pitch, gauge, edge distance, rows, per row, bolt diameter, plate thickness, weld length, throat, HAZ width. Sheet span, flat width, thickness. Shell radius, length, thickness. Fire duration and start temperature. Each handle commits its writes on release as one undoable `setFields`.

### Worked examples

Shipped examples: aluminium roof purlin, non-compliant multi-fail.

1. Open "aluminium roof purlin". Select the member and drag the web thickness handle thinner: the effective-section ghost grows thinner strips, the class-4 warning appears and the M-N polygon shrinks.
2. Drag the L_LT handle in the lateral-torsional diagram: M_b,Rd changes and the utilisation colour follows.
3. In "non-compliant multi-fail" read the HAZ band labels and the connection HAZ slab, then use the remedy chips.

Reference values (Python oracle): the highest utilisation of the compliant example is 0.91 (sheet deflection); the non-compliant example fails 33 checks. These values are not confirmed against the printed standard, so no check of either example reads as passing. rho_c = 1 at beta3 for all 8 rows of Table 6.3.

## Deutsch

### Stand

In Rust umgesetzt, mit generierten Zwillingen in TypeScript, JSON Schema, Protocol Buffers und GraphQL, und gegen unabhängige Python-Orakel geprüft (eigene Umsetzung, sectionproperties, sympy, scipy, anastruct). Alle 185 nationalen Parameterzeilen der EN 1999 im gemeinsamen Register haben den Status `unverified`: Noch kein Normwert wurde an der gedruckten Norm bestätigt.

### Was abgedeckt ist

Bauteile werden für jede EN-1990-Kombination ausgewertet (6.10a/b je führender Einwirkung, Gebrauchstauglichkeit, Brand), Anschlüsse für die Kombinationen der Tragfähigkeit und die häufige Kombination, Bleche und Schalen für die Kombinationen der Tragfähigkeit; je Nachweiskennung wird die höchste Ausnutzung behalten. Wirken Einwirkungen gegeneinander, erhält eine entlastende ständige Einwirkung gamma_G,inf = 1,0 und eine entlastende veränderliche entfällt, je Schnittgröße innerhalb einer Kombination entschieden. Streckenlasten sind N/m über die ganze Spannweite, unabhängig von der Quelle der Einwirkung.

- Werkstoff und Querschnitt: Legierungsbänder (6082-T6 mit zwei Dickenbändern; eine unbekannte Legierung schlägt fehl); WEZ-Streifen (b_haz 20/30/35/40 mm, breiter bei WIG und T-Stößen) mit rho_o,haz und rho_u,haz; Klassifizierung nach beta/epsilon (Klasse 4 gibt eine Warnung, der wirksame Querschnitt gilt); wirksame Dicke rho_c; randausgesteifte Kragteile.
- Querschnittstragfähigkeit: Zug, Druck, Biegung um beide Achsen (Formbeiwert auf 1,25 begrenzt), Querkraft, Torsion, Querkraft mit Torsion, Biegung mit Querkraft, N-M-Interaktion (Klasse 1/2 Exponentenform; Klasse 3/4 oder WEZ linear, mit delta M = N e_N bei Klasse 4).
- Stabilität: Biege- und Drillknicken (kappa für geschweißte Querschnitte, omega_x für eine örtliche Quernaht), Biegedrillknicken, Interaktion 6.59/6.60, Querschnitte mit freiem Umriss über einen eigenen Querschnittslöser.
- Stege: Schubbeulen je Feld, Quersteifen, örtliche Lasten.
- Anschlüsse: Schrauben (Abscheren, Lochleibung, Zug, Durchstanzen, Abstände, Blockversagen, lange Anschlüsse), Niete (dasselbe ohne Zug und Durchstanzen), Bolzen, Schweißnähte (Schweißgut und WEZ-Grenze), exzentrische Verbindungsmittelgruppen.
- Gebrauchstauglichkeit: Durchbiegung und Spannung; eine überschrittene Spannungsgrenze wird als Warnung gemeldet. Die Grenzwerte (Stützweite/200, Stützweite/100 für Kragarme, 0,8 f_o) sind Annahmen dieser App: EN 1999-1-1 7.2 überlässt Durchbiegungsgrenzen dem Projekt, und DIN EN 1999-1-1/NA:2010-12 legt keine fest.
- Ermüdung (EN 1999-1-3): Schwingbreitenprüfung und Miner-Summe, auch für Kollektive.
- Brand (EN 1999-1-2): Temperatur ungeschützter und bekleideter Bauteile im Zeitschritt, k_0,2proof,theta, Knicken und Biegedrillknicken, kritische Temperatur.
- Kaltgeformtes Blech (1-4) und Schalen (1-5) mit geschweißten Schalen, Fertigungsklassen A bis C und Ringsteifen.

### Arbeitsbereich

Editor und schreibgeschützter Betrachter öffnen in drei handgefertigten Modi mit je eigenem Fensterlayout für Desktop, Tablet und Mobilgerät: Bauteile (Legierung und Zustand), WEZ und Schweißnähte (Querschnitt mit Wärmeeinflusszonen) und Stabilität (Knickklassen). Jeder Modus hat ein Signaturfenster neben den gemeinsamen Fenstern Gliederung, Eigenschaften, 3D-Modell, Nachweise und Diagramme:

- Legierung und Zustand: eine Auswahl der registrierten Legierungs- und Zustandsbezeichnungen mit markierter Auswahl, die Produktform des Werkstoffs, Länge und Lagerung des Bauteils und die ρ_haz-Kurven der gewählten Legierung über der Blechdicke.
- Querschnitt und Wärmeeinflusszonen: das wahre Querschnittsprofil mit seinen Blechen (Flansche, Stege, Wände, Schenkel) an ihren wirklichen Orten, die Wärmeeinflusszone jeder Naht schattiert und schraffiert (b_haz beidseits der Naht, ab dem Blechanschluss gemessen und auf das Blech begrenzt), Zeilen für Breite, Dicke und Nahtlage jedes Blechs sowie die Schweißnähte des Bauteils mit Hinzufügen und Entfernen.
- Knickklassen: die Querschnittsklasse jedes Blechs (β/ε, Klasse 1 bis 4, ρ_c) als Tabellenzeilen, die Knickkurven nach Klasse und die Biegedrillknickkurve, mit Zeilen für die Knicklängen, die Biegedrillknicklänge und die Lagerung.

Jedes Signaturfenster hat eine Textalternative und einen Tabellenzwilling, ist per Tastatur bedienbar und kennzeichnet den Status mit Zeichen und Wort, nie nur mit Farbe. Der Editor ändert das Dokument nur über Befehle: `setField`, `setFields`, `insertItem`, `removeItem`, `applyRemedy`, `duplicateEntities`, `pasteEntities`, `moveEntity` und `deleteEntities`; der Betrachter zeigt dieselben Fenster schreibgeschützt. Beschriftungen und Normbegriffe gibt es auf Englisch und Deutsch.

### Nicht abgedeckt

Nicht modelliert: Zwischensteifen und die Federiteration ausgesteifter Elemente, Zugfeldwirkung, orthotrop ausgesteifte Schalen, einschenklig angeschlossene Winkel, Bleche aus Versuchen, Klebungen, Eigenfrequenzen. Kriechen im Brandfall wird nur gemeldet, nicht berechnet.

Warten auf Tabellenwerte: Stegkrüppeln von Blechen (der Nachweis existiert und meldet, dass seine zehn Registerbeiwerte fehlen), Anhang H Verfahren B, genaue Tabellen für eta0/gamma0/xi0 und Exponenten, die Tabelle alpha_max, die kappa-Tabelle, die vollständige Tabelle 3.2 für alle Erzeugnisformen.

Grenzen der Darstellung: Das M-N-Polygon vernachlässigt M_z und die Verschiebung bei Klasse 4. Jedes Blech hat eine Nahtlage. Umrisse von Kasten und Rechteckrohr haben nur bei einheitlicher Wanddicke ein Loch.

### Ungeprüfte Werte

Jede EN-1999-Zeile des Registers ist `unverified`. Ebenso ungeprüft sind Werte, die im Code stehen, statt aus dem Register gelesen zu werden: die Legierungsbänder, die Grenzen der Tabelle 6.2, die Konstanten C1/C2 der Tabelle 6.3 (in sich konsistent: rho_c = 1 bei beta3 in allen 8 Zeilen), die Rundrohrregel beta = 3 sqrt(D/t), die WEZ-Breiten und ihre Faktoren für WIG und T-Stöße, die Torsionskurve, die Regel zum Schubbeulen, Schraubenfestigkeiten, Spannungsquerschnitte und Lochspiele, Durchstanzen d_m = 1,5 d, Niet- und Zusatzwerkstofffestigkeiten sowie die Kerbfallkategorien 14 bis 125.

### 3D-Ansichten

Extrusionen aus parametrischen Profilen I, U, Winkel und Rundrohr (Kasten und Rechteckrohr als Polygone, mit Loch bei einheitlicher Wanddicke); WEZ-Bänder (durchscheinend, gepunktete Schweißschraffur, Hinweislinie mit b_haz und rho_o,haz); das Geisterbild des wirksamen Querschnitts mit der Überlagerung lokaler Beulhalbwellen und Hinweislinien mit rho_c und t_eff; Überlagerung von Knick- und Biegedrillform für die maßgebende Form ab Ausnutzung 0,5; Versagenssymbole; Lager und seitliche Halterungen; Einwirkungssymbole (N, V_z, M_y, Resultierende der Streckenlast); an Felder gebundene Längen- und Höhenmaße; Abschnittsplakette. Anschlüsse: angeschlossenes Blech, Schrauben- oder Nietbild, Kehlnaht, WEZ-Ausdehnungsplatte (b_haz aus dem Dokument oder der Tabelle), wählbare Gruppe. Kaltgeformtes Blech (Hutprofil), Schale (Rotationszylinder mit r/t-Beschriftung), Brandszenario (Temperatursymbol bei der Bauteiltemperatur), Ermüdungskerbfall (Beschriftung mit Delta sigma_C).

### Diagramme (Tabellenzwillinge, jeweils an ihren Berichtsnachweis gebunden)

Knicken (Klassen A und B, Euler-Hyperbel, y- und z-Marker ziehen die Knicklängen), Biegedrillknicken (Klassen 1/2 und 3/4), M_b,Rd über dem Halterungsabstand (Marker zieht L_LT), M-N-Polygon mit Strahl und Beanspruchungsmarker, Klassifizierung (beta/epsilon gegen die drei Klassengrenzen), wirksame Dicke rho_c über beta/epsilon, WEZ-Faktoren über der Blechdicke (Marker ziehen die Dicke), b_haz über der Dicke, S-N in doppeltlogarithmischer Darstellung mit sieben festen Vergleichskerbfällen neben dem eigenen (Beanspruchungsmarker zieht die Lastspielzahl), Brand (ISO-834-Gas- und Aluminiumtemperatur gegen theta_cr; Marker zieht die Dauer in Minuten), k_0,2proof,theta und k_E,theta, Schale chi_x über lambda_x.

### Editierbare Griffe

Stablänge, Knicklängen y und z, L_LT, Höhe, Breite, Flansch- und Stegdicke (Rundrohr: Durchmesser und Wand), je geschweißtem Blech ein Griff für die Nahtlage. Gekoppelte Blechbreiten folgen dem Profil (per Wertübereinstimmung; ein Blech, dessen Breite von der Formel weg bearbeitet wurde, wird nicht mehr mitgezogen). Anschluss: Abstand in Kraftrichtung und quer dazu, Randabstand, Reihen, je Reihe, Schraubendurchmesser, Blechdicke, Nahtlänge, Kehlnahtdicke, WEZ-Breite. Blech: Spannweite, abgewickelte Breite, Dicke. Schale: Radius, Länge, Dicke. Brand: Dauer und Starttemperatur. Jeder Griff übernimmt seine Änderungen beim Loslassen als ein rückgängig machbares `setFields`.

### Durchgerechnete Beispiele

Mitgelieferte Beispiele: Aluminium-Dachpfette, nicht erfüllt mit mehreren Fehlern.

1. "Aluminium-Dachpfette" öffnen. Den Stab wählen und den Stegdickengriff dünner ziehen: Das Geisterbild des wirksamen Querschnitts bekommt dünnere Streifen, die Warnung für Klasse 4 erscheint und das M-N-Polygon schrumpft.
2. Den L_LT-Griff im Biegedrilldiagramm ziehen: M_b,Rd ändert sich und die Ausnutzungsfarbe folgt.
3. In "nicht erfüllt mit mehreren Fehlern" die WEZ-Bandbeschriftungen und die WEZ-Platte am Anschluss lesen, dann die Abhilfe-Vorschläge nutzen.

Referenzwerte (Python-Orakel): Die höchste Ausnutzung des erfüllten Beispiels ist 0,91 (Durchbiegung des Blechs); das nicht erfüllte Beispiel verfehlt 33 Nachweise. Die Werte sind nicht gegen die gedruckte Norm bestätigt, daher gilt kein Nachweis beider Beispiele als erfüllt. rho_c = 1 bei beta3 für alle 8 Zeilen der Tabelle 6.3.
