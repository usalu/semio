---
name: en1997
kind: user
---

# EN 1997 Geotechnical design

Shared guide: [norm](../../README.md).

## English

### Status

The catalogue holds 74 entries. They run on design cases, and the entity checks run them from the document itself: ground, footings, piles, pile groups, retaining and embedded walls, anchors, slopes, uplift cases, laboratory tests and layer water. The mutation vocabulary has 218 kinds, and 175 field paths can be edited through it.

### What is covered

Design approaches and partial factors (A1/A2, M1/M2, R1 to R4, DA1, DA2, DA2*, DA3, DIN 1054 Tables A 2.1 to A 2.3, EQU, UPL, HYD); ground model, stress profile with groundwater, characteristic values (k_n with Student t); EN 1997-2 investigation (CPT classification, c_u, phi' by Kulhawy-Mayne, E_oed, SPT N60, Hatanaka-Uchida, Skempton, DPH, oedometer, triaxial, direct shear, Menard, grain size, Thiem); spread foundations (drained Annex D.4 with eccentricity and tilt, undrained D.3, DIN 4017, sliding, EQU, uplift, hydraulic heave); settlement (stress-strain, Annex F.2, consolidation, secondary, tilt); piles (static and ground tests, tension, transverse, negative skin friction, group, buckling, dynamic); earth pressure and walls (Coulomb, Rankine, passive on curved surface, K0, gravity and cantilever walls, Mononobe-Okabe, reinforced soil, traffic surcharge); embedded walls, anchors, dewatering; slopes (Bishop, Fellenius, Janbu, infinite slope, plane wedge). A ground-model consistency row replaces the old strength heuristic.

### Load cases and groundwater at slopes

A footing load case holds its permanent actions and any number of variable actions, each with a category of EN 1990. Every variable action leads once with its full value and the others accompany it with psi0 of their category; parts that relieve are left out. The vertical load is combined on its own, independent of horizontal force and moment, which is on the safe side. The category "other" takes psi0 0.8, road traffic 0.75. In an accidental situation the others also take psi0, an upper bound of EN 1990 eq. 6.11b. Piles and uplift cases hold any number of variable actions under the same rule: a pile combines compression and tension separately, an uplift case its destabilising forces.

The document gives a groundwater depth but not the shape of the table behind a slope. The slope check therefore computes two models, a table that follows the ground surface and a horizontal level that leaves the ground at the slope face, and takes the less favourable one. The explanation names it, and the extruded check and the 3D view use the same one.

### Not covered

Not drawn: a heat map of the slip-circle search (only the critical circle is drawn) and a separate prism for block failure of a pile group (the equivalent raft with its 1:4 spread is drawn). Only the governing load case (largest eccentricity) of a footing is drawn.

### Unverified values

All values the specification marks `[V]` plus: DIN 1054 Tables A 2.1 to A 2.3 rows for BS-T and BS-A; gamma_H 1.80/1.45/1.30; EQU 1.05/0.95/1.5; UPL 1.0/0.9/1.5; the German annex has no DA1, so DA1 uses the EN values for both annexes; DA1 always verifies both combinations; EQU soil factor 1.25 (EN) and 1.0 (DE); the surcharge enters the seismic wall thrust with the upper bound psi = 1, because a wall has no load category; accidental situation = all factors 1.0; R3/R4 factors; NA-DE xi1/xi2 table; empirical pile resistances (switch without table data); gamma_w 10 kN/m3 (DE) and 9.81 (EN); DIN 4017 exponents; eccentricity limits B/6 and B/3; Caquot-Kerisel comparison values; Broms, Winkler 0.322 and p-multipliers; Converse-Labarre; anchor factors; free lengths; Blum x1.2; Sichardt 3000 and Kusakin 575; CPT alpha_E 4; the DPH table (coarse); investigation spacing; t quantiles between tabulated rows; the presumptive bearing table for geotechnical category 1 (old values). The drawn mechanisms are characteristic-value pictures; the increased active pressure is drawn as the mean of K_a and K_0 (a visual rule, not the DIN 4085 table).

Own assumptions, not norm values (EN 1997-1 7.7.4 and EN 1997-2 4.3.4.1(3) state none): pile head deflection limit 10 mm; CPT cone factor N_kt 20 for a layer without its own value, the cautious end of its plausible range 15 to 20.

### 3D views

Ground: one translucent strata column per layer (soil-class colour, phi'/c'/gamma label, thickness dimension bound to the layer bottom) and the groundwater plane (bound to the level). Footings: footing body with pedestal, hatched effective-area plate centred on the resultant, V/H/M glyphs of the governing load case, five-part bearing failure mechanism (opacity and colour follow the bearing utilisation), sliding plane, dimensions B, L, d, B'. Walls: inverted-T wall, backfill, active and passive wedges, driving and passive pressure surfaces (40 kPa per metre drawing scale), resultants, surcharge, coefficient label. Slopes: embankment, critical Bishop circle, 12 slices coloured by local Fellenius demand, factor label, failure glyph when F < 1. Piles: grid with cap, shaft resistance glyphs per layer, base resistance. Uplift: slab with pore pressure. Settlement: a 21 x 13 dish (exaggerated x25, legend in mm) over all footings. Also drawn: embedded walls with seepage, pore pressure, hydraulic gradient, flow arrows and heave prism; anchors with free and fixed length; pile groups with their equivalent raft; negative skin friction on piles; boreholes, laboratory tests, layer water, characteristic values and design cases.

### Diagrams (table twins)

Earth pressure over elevation per wall (driving, passive, net, resultant markers); CPT and SPT step profiles with groundwater, investigation depth and derived phi' and E_oed markers; bearing capacity factors (log axis) with footing operating points; load-settlement per footing. Further diagrams: embedded-wall pressure, laboratory envelopes, seepage gradient, pore pressure, head along the flow path, settlement trough and profiles, consolidation over time, slip-circle forces, uplift balance, anchor layout, pile-group plan with the reaction of every pile, equivalent raft, pile load-settlement, outcomes per check family and the utilisation of every design case.

### Editable handles

Layer interfaces (write both adjacent fields), groundwater level; footing width, length, embedment, horizontal load tip, position; wall height, embedment, base width, stem thickness; slope height and angle; pile length, diameter, count, position. Further handles: slope circle, embedded walls, anchors, pile groups, layer water, uplift, laboratory tests and investigations. Lengths move on a 0.05 m grid; scalar gauges use the step of their quantity.

### Workspace

The editor and the read-only viewer open on three handcrafted modes: Ground model, Foundations and Retaining. Each mode has its own window tree for desktop, tablet and mobile, led by the signature window of the mode.

- Soil profile log: the layers as a hatched column with gamma, phi', c', c_u and the groundwater level; the groundwater line is a draggable grip, every layer and the add and remove rows commit through the event-sourced commands.
- Footing and contact pressure: the section of each spread foundation with the pressure under its base (trapezoid inside the kern, triangle with reduced contact width outside it), the governing load case, the status of its checks and its editable rows.
- Design approach: the approach (DA1 combinations, DA2, DA2*, DA3, GEO-3) and the design situation as choice rows, the partial factor sets the approach combines (no factor value is invented, the checks read them from the annex), and the pass, warning and fail counts.
- Retaining wall sheet: the earth pressure drawing of the scene, the earth pressure regime and wall movement as choice rows and the editable geometry, backfill, action and seismic rows.

Every diagram has a text alternative and a table twin, every row is keyboard operable and every status is a glyph and a word. The viewer shows the same windows read-only, without the inspector and outliner. The mode and window list is fixed by the language-agnostic fixture `✏️editor/🧪️tests/🖐️handcrafted/🔣️.json`. The DA2* combination wording is unverified against the standard text.

### Worked examples

Shipped examples: compliant, non-compliant, demo.

1. Open "compliant" and drag the footing width handle smaller: the effective-area plate shrinks, the bearing mechanism gets more opaque and red, the settlement dish deepens; stop where the bearing utilisation reaches 100 %.
2. Drag the groundwater level up: the stress profile and the bearing and uplift checks change.
3. In "non-compliant" lower the slope angle handle until the slip-circle factor reaches 1.

Reference values: the independent oracles compare the catalogue with anastruct, groundhog, scipy, PyNiteFEA and sympy, Boussinesq by dblquad. Every comparison carries its own tolerance, from exact table constants to 3 % where methods differ. The examples EX97-01 to EX97-15 of the specification are part of the catalogue tests.

## Deutsch

### Stand

Der Katalog hat 74 Einträge. Sie laufen auf Bemessungsfällen, und die Objektnachweise rechnen sie aus dem Dokument selbst: Baugrund, Fundamente, Pfähle, Pfahlgruppen, Stütz- und Spundwände, Anker, Böschungen, Auftriebsfälle, Laborversuche und Schichtwasser. Das Mutationsvokabular hat 218 Arten, 175 Feldpfade sind darüber bearbeitbar.

### Was abgedeckt ist

Nachweisverfahren und Teilsicherheitsbeiwerte (A1/A2, M1/M2, R1 bis R4, DA1, DA2, DA2*, DA3, DIN 1054 Tabellen A 2.1 bis A 2.3, EQU, UPL, HYD); Baugrundmodell, Spannungsverlauf mit Grundwasser, charakteristische Werte (k_n mit Student-t); Erkundung nach EN 1997-2 (CPT-Klassifizierung, c_u, phi' nach Kulhawy-Mayne, E_oed, SPT N60, Hatanaka-Uchida, Skempton, DPH, Ödometer, Triaxial, Rahmenscherversuch, Menard, Kornverteilung, Thiem); Flachgründungen (drainiert Anhang D.4 mit Ausmitte und Schiefstellung, undrainiert D.3, DIN 4017, Gleiten, EQU, Auftrieb, hydraulischer Grundbruch); Setzung (Spannungs-Dehnungs-Verfahren, Anhang F.2, Konsolidation, Sekundärsetzung, Verkippung); Pfähle (statische und Baugrundversuche, Zug, Quer, negative Mantelreibung, Gruppe, Knicken, dynamisch); Erddruck und Wände (Coulomb, Rankine, Erdwiderstand auf gekrümmter Fläche, K0, Schwergewichts- und Winkelstützwände, Mononobe-Okabe, bewehrte Erde, Verkehrslast); Spundwände, Anker, Wasserhaltung; Böschungen (Bishop, Fellenius, Janbu, unendlich lange Böschung, ebener Keil). Eine Konsistenzprüfung des Baugrundmodells ersetzt die frühere Festigkeitsheuristik.

### Lastfälle und Grundwasser an Böschungen

Ein Lastfall eines Fundaments enthält seine ständigen Einwirkungen und beliebig viele veränderliche, jede mit einer Kategorie nach EN 1990. Jede veränderliche Einwirkung führt einmal mit ihrem vollen Wert, die anderen begleiten sie mit psi0 ihrer Kategorie; günstig wirkende Anteile entfallen. Die Vertikallast wird für sich kombiniert, unabhängig von Horizontalkraft und Moment, das liegt auf der sicheren Seite. Die Kategorie "Sonstige" nutzt psi0 0,8, Straßenverkehr 0,75. In der außergewöhnlichen Situation nutzen die anderen ebenfalls psi0, eine obere Schranke von EN 1990 Gl. 6.11b. Pfähle und Auftriebsfälle enthalten nach derselben Regel beliebig viele veränderliche Einwirkungen: Ein Pfahl kombiniert Druck und Zug getrennt, ein Auftriebsfall seine destabilisierenden Kräfte.

Das Dokument nennt eine Grundwassertiefe, aber nicht die Form des Spiegels hinter einer Böschung. Der Böschungsnachweis rechnet deshalb zwei Modelle, einen Spiegel parallel zur Geländeoberfläche und einen waagerechten, der an der Böschung austritt, und nimmt das ungünstigere. Die Erläuterung nennt es, der Nachweis des räumlichen Gleitkörpers und die 3D-Ansicht nutzen dasselbe.

### Nicht abgedeckt

Nicht gezeichnet: ein Wärmebild der Gleitkreissuche (nur der maßgebende Kreis wird gezeichnet) und ein eigenes Prisma für das Blockversagen einer Pfahlgruppe (gezeichnet wird die Ersatzfläche mit der Lastausbreitung 1:4). Von einem Fundament wird nur der maßgebende Lastfall (größte Ausmitte) gezeichnet.

### Ungeprüfte Werte

Alle Werte, die die Spezifikation mit `[V]` markiert, außerdem: DIN-1054-Tabellen A 2.1 bis A 2.3 für BS-T und BS-A; gamma_H 1,80/1,45/1,30; EQU 1,05/0,95/1,5; UPL 1,0/0,9/1,5; der deutsche Anhang kennt kein DA1, daher nutzt DA1 die EN-Werte für beide Anhänge; DA1 weist immer beide Kombinationen nach; EQU-Bodenbeiwert 1,25 (EN) und 1,0 (DE); die Auflast geht mit der oberen Schranke psi = 1 in den Erdbebenerddruck ein, weil eine Wand keine Lastkategorie hat; außergewöhnliche Situation = alle Beiwerte 1,0; Faktoren R3/R4; NA-DE-Tabelle xi1/xi2; empirische Pfahlwiderstände (Schalter ohne Tabellendaten); gamma_w 10 kN/m3 (DE) und 9,81 (EN); DIN-4017-Exponenten; Ausmittegrenzen B/6 und B/3; Vergleichswerte nach Caquot-Kerisel; Broms, Winkler 0,322 und p-Multiplikatoren; Converse-Labarre; Ankerfaktoren; freie Längen; Blum x1,2; Sichardt 3000 und Kusakin 575; CPT alpha_E 4; die DPH-Tabelle (grob); Erkundungsabstände; t-Quantile zwischen Tabellenzeilen; die Tabelle zulässiger Sohldrücke für Geotechnische Kategorie 1 (alte Werte). Die gezeichneten Mechanismen sind Bilder mit charakteristischen Werten; der erhöhte aktive Erddruck wird als Mittel aus K_a und K_0 gezeichnet (Anschauungsregel, nicht die Tabelle der DIN 4085).

Eigene Annahmen, keine Normwerte (EN 1997-1 7.7.4 und EN 1997-2 4.3.4.1(3) nennen keine): Grenze der Pfahlkopfverschiebung 10 mm; CPT-Kegelfaktor N_kt 20 für eine Schicht ohne eigenen Wert, das vorsichtige Ende seines plausiblen Bereichs 15 bis 20.

### 3D-Ansichten

Baugrund: je Schicht eine durchscheinende Schichtsäule (Farbe nach Bodenklasse, Beschriftung phi'/c'/gamma, Dickenmaß gebunden an die Schichtunterkante) und die Grundwasserebene (an den Wasserstand gebunden). Fundamente: Fundamentkörper mit Sockel, schraffierte Ersatzfläche in der Resultierenden zentriert, V/H/M-Symbole des maßgebenden Lastfalls, fünfteiliger Grundbruchmechanismus (Deckkraft und Farbe folgen der Grundbruchausnutzung), Gleitfuge, Maße B, L, d, B'. Wände: Winkelstützwand, Hinterfüllung, aktiver und passiver Keil, wirkende und passive Druckflächen (Zeichenmaßstab 40 kPa je Meter), Resultierende, Auflast, Beiwertbeschriftung. Böschungen: Damm, kritischer Bishop-Kreis, 12 Lamellen nach örtlichem Fellenius-Wert gefärbt, Faktorbeschriftung, Versagenssymbol bei F < 1. Pfähle: Raster mit Kopfplatte, Mantelwiderstandssymbole je Schicht, Spitzenwiderstand. Auftrieb: Platte mit Porenwasserdruck. Setzung: eine 21 x 13 Mulde (25-fach überhöht, Legende in mm) über allen Fundamenten. Außerdem gezeichnet: Spundwände mit Durchströmung, Porenwasserdruck, hydraulischem Gradienten, Strömungspfeilen und Hebungsprisma; Anker mit freier Länge und Verpressstrecke; Pfahlgruppen mit Ersatzfläche; negative Mantelreibung an Pfählen; Bohrprofile, Laborversuche, Schichtwasser, charakteristische Werte und Bemessungsfälle.

### Diagramme (Tabellenzwillinge)

Erddruck über der Höhe je Wand (wirkend, passiv, netto, Resultierendenmarker); CPT- und SPT-Stufenprofile mit Grundwasser, Erkundungstiefe und abgeleiteten Markern für phi' und E_oed; Grundbruchbeiwerte (logarithmische Achse) mit Betriebspunkten der Fundamente; Last-Setzungs-Linie je Fundament. Weitere Diagramme: Druck auf Spundwände, Bruchgeraden der Laborversuche, hydraulischer Gradient, Porenwasserdruck, Standrohrspiegelhöhe entlang des Fließwegs, Setzungsmulde und Setzungsprofile, Konsolidation über die Zeit, Kräfte am Gleitkreis, Auftriebsbilanz, Ankerlage, Pfahlgruppenplan mit der Reaktion je Pfahl, Ersatzfläche, Last-Setzungs-Linie der Pfähle, Ergebnisse je Nachweisfamilie und die Ausnutzung jedes Bemessungsfalls.

### Editierbare Griffe

Schichtgrenzen (schreiben beide benachbarten Felder), Grundwasserstand; Fundamentbreite, -länge, Einbindetiefe, Spitze der Horizontallast, Lage; Wandhöhe, Einbindung, Fußbreite, Stieldicke; Böschungshöhe und -neigung; Pfahllänge, -durchmesser, -anzahl, -lage. Weitere Griffe: Gleitkreis, Spundwände, Anker, Pfahlgruppen, Schichtwasser, Auftrieb, Laborversuche und Erkundungen. Längen rasten auf 0,05 m; Skalenregler nutzen die Schrittweite ihrer Größe.

### Arbeitsbereich

Editor und Viewer öffnen drei handgefertigte Modi: Baugrundmodell, Gründungen und Stützbauwerke. Jeder Modus hat einen eigenen Fensterbaum für Desktop, Tablet und Mobilgerät, angeführt vom Signaturfenster des Modus.

- Baugrundprofil: die Schichten als schraffierte Säule mit gamma, phi', c', c_u und Grundwasserspiegel; die Grundwasserlinie ist ein ziehbarer Griff, jede Schicht und die Zeilen zum Hinzufügen und Entfernen laufen über die ereignisbasierten Befehle.
- Fundament und Sohldruck: der Schnitt jedes Einzelfundaments mit der Pressung unter der Sohle (Trapez innerhalb der Kernweite, Dreieck mit verkleinerter Kontaktbreite außerhalb), der maßgebende Lastfall, der Stand seiner Nachweise und seine editierbaren Zeilen.
- Nachweisverfahren: das Verfahren (NV1-Kombinationen, NV2, NV2*, NV3, GEO-3) und die Bemessungssituation als Auswahlzeilen, die Teilsicherheitssätze, die das Verfahren kombiniert (kein Faktorwert wird erfunden, die Nachweise lesen ihn aus dem Anhang), und die Anzahl bestandener, gewarnter und nicht bestandener Nachweise.
- Stützwand-Datenblatt: die Erddruckfigur der Szene, Erddruckansatz und Wandbewegung als Auswahlzeilen sowie die editierbaren Zeilen für Geometrie, Hinterfüllung, Einwirkungen und Erdbeben.

Jedes Diagramm hat eine Textalternative und einen Tabellenzwilling, jede Zeile ist per Tastatur bedienbar und jeder Status ist Symbol und Wort. Der Viewer zeigt dieselben Fenster schreibgeschützt, ohne Inspektor und Gliederung. Modi und Fenster legt die sprachunabhängige Fixture `✏️editor/🧪️tests/🖐️handcrafted/🔣️.json` fest. Der Wortlaut der NV2*-Kombination ist gegen den Normtext ungeprüft.

### Durchgerechnete Beispiele

Mitgelieferte Beispiele: erfüllt, nicht erfüllt, Demo.

1. "Erfüllt" öffnen und den Fundamentbreitengriff kleiner ziehen: Die Ersatzfläche schrumpft, der Grundbruchmechanismus wird deckender und rot, die Setzungsmulde vertieft sich; anhalten, wo die Grundbruchausnutzung 100 % erreicht.
2. Den Grundwasserstand nach oben ziehen: Spannungsverlauf sowie Grundbruch- und Auftriebsnachweise ändern sich.
3. In "nicht erfüllt" den Böschungswinkelgriff verkleinern, bis der Gleitkreisfaktor 1 erreicht.

Referenzwerte: Die unabhängigen Orakel vergleichen den Katalog mit anastruct, groundhog, scipy, PyNiteFEA und sympy, Boussinesq per dblquad. Jeder Vergleich hat seine eigene Toleranz, von exakten Tabellenwerten bis 3 % bei abweichenden Verfahren. Die Beispiele EX97-01 bis EX97-15 der Spezifikation gehören zu den Katalogtests.
