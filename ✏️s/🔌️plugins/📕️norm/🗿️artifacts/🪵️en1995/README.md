---
name: en1995
kind: user
---

# EN 1995 Timber

Shared guide: [norm](../../README.md).

## English

### Status

The state of the tests changes with every run and is not written here; run them with `repo run @semio-tech/norm-en1995-rs:test` (Rust) and `repo run @semio-tech/norm-en1995:test` (TypeScript). The editor has commands and a catalogue panel to create catalogue cases.

### What is covered

Catalogue T-01 to T-124: strength tables (EN 338, EN 14080, LVL, CLT lamellae), k_mod, gamma_M per product (EN and NA-DE), k_def, k_h/k_l/k_vol; tension, compression (k_c,90 from Table 6.1.5), bending, shear with notches (6.60 to 6.62), torsion, combined stresses, net section; stability (k_c, k_crit, lateral restraints); varying sections; serviceability (w_fin = wG(1 + k_def) + wQ(1 + psi2 k_def), slip, floor vibration f1 and velocity response); connections (Johansen modes a to m, rope effect with caps, spacing Tables 8.2/8.4/8.5, axial loads, splitting, block shear, steel plates, split rings, toothed and nail plates); components (gamma method, wall methods A/B, diaphragms, CLT); fire (charring, reduced cross-section, zero-strength layer); bridges (Miner fatigue, pedestrian comfort). The member checks check every ultimate combination per effect.

### Workspace

The editor and the read-only viewer open in three handcrafted modes, each with its own window layout on desktop, tablet and mobile: Members (notched member, k_mod matrix), Connections (dowel and nail layout) and Fire (charring depth). Each mode has one signature window next to the shared outliner, properties, 3D model, checks and diagrams:

- k_mod matrix: service class by load duration (Table 3.1) with the member's class and governing duration marked, a service-class picker and the load-duration class of every action.
- Notched member: elevation with the end notch and typed notches, h_ef, reach and alpha, with rows for depth, span, bearing and notch values and add or remove for notches.
- Fastener layout: plan with a1, a2, a3,t and a4,t, the connection's fastener rows and explicit fastener positions with add or remove.
- Charring depth: the charred cross-section after the fire duration, the char depth curve and the fire duration, section and strength class rows.

Every signature window has a text alternative and a table twin, works by keyboard and marks status with a glyph and a word, never colour alone. The editor changes the document only through commands (`setField`, `setFields`, `insertItem`, `removeItem`, `applyRemedy`, `duplicateEntities`, `pasteEntities`, `moveEntity`, `deleteEntities`); the viewer shows the same windows read-only. Labels and norm terms are available in English and German.

### Not covered

The catalogue and the typed entities overlap on purpose: a case (`cases`: catalogue entry `T-nn`, numeric and text inputs) is a free calculation, a typed entity belongs to the model. Typed entities exist for tapered, curved and pitched-cambered beams (`tapers`), notches and holes on the bottom or top face (`cutouts`), fastener patterns that link a connection to a member, with a2 and explicit positions (`fasteners`), CLT panels with layers (`panels`), `floors`, wall, floor and roof diaphragms (`diaphragms`), `trusses`, `bracings` and stress-laminated bridge `decks`. The ULS equation (`ulsEquation`: 6.10 or 6.10a/6.10b with xi = 0.85) is selectable; M_crit is always computed from the 6.31 eigenvalue.

Split rings, shear plates, toothed plates and nail plates are calculated as catalogue entries but not drawn in the scene. The floor check of a floor member assumes a square panel and a 22 mm deck; use a `floors` entity to enter the panel width and both stiffnesses.

### Unverified values

The registry (`ndp.en1995.*`) holds 746 values: 240 are marked verified, 506 are not. Verified are only the strength rows of the solid timber classes C14 to C50 and D18 to D70, against library tables and not against the printed standard. Unverified are all other values: every glulam, LVL and CLT strength row, every k_mod, k_def and gamma_M value, k_cr, beta_0, beta_n, the fire factors, the deflection, floor and bracing limits, the bridge and deck parameters, the Annex C eta values, the CLT and diaphragm parameters, and the constants of the single catalogue entries. A result that rests on an unverified value says so.

### 3D views

Member as extruded rectangle (glulam shows lamella lines); with a fire duration above zero the residual section plus charred and zero-strength-layer hulls; supports, bearing pads bound to the c90 check, lateral restraints, end-notch void bound to 6.5.2 or shear; line and point load glyphs; vibration mode with f1 or deformed shape when the serviceability ratio is at least 0.5; dimensions bound to span, width and depth. Connections: stacked timber boxes and steel plates, fastener grid (nail, screw, bolt with 1 mm clearance, dowel), translucent spacing zones a1, a2, a3, a4 each coloured by its own check, governing Johansen mode label.

### Diagrams (table twins)

k_mod over duration and service class; k_c and k_crit curves with y/z markers (drag the buckling lengths); deflection components against L limits; char depth over fire duration (marker drags the duration); floor f1 and velocity response over span; footbridge f1; embedment strength over diameter; Johansen failure-mode bars; required against provided spacings (markers drag the three distances).

### Editable handles

Span (halved display for two spans), width, depth (40 mm lamella snap for glulam), bearing length, lateral restraint spacing, notch depth and distance, fire duration; connection a1, a3, a4, number, rows, diameter, t1, t2 or plate thickness, shear planes; tapers and cutouts: angle, apex depth, inner radius, lamella thickness, apex angle, position, length, depth, hole height, slope and number of rods; fastener patterns: positions, counts and distances.

### Worked examples

Shipped examples: glulam floor beam, glulam footbridge, multi-fail timber, overloaded footbridge.

1. Open "glulam floor beam", drag the depth handle (steps of 40 mm). The k_c/k_crit marker, the deflection components and the vibration check update.
2. Open "overloaded footbridge": the comfort check fails; drag the span handle shorter and watch f1 rise in the footbridge diagram.
3. In "multi-fail timber" select a connection and drag a1; the a1 zone changes colour with its spacing check.

Reference values (specification): worked example E2 gives k_c = 0.28457 and N_Rd = 36.77 kN; example E6 gives 7.532 kN and 4.635 kN; 18 cases (30 values or more) are compared with an independent oracle to 1 %.

## Deutsch

### Stand

Der Stand der Tests ändert sich mit jedem Lauf und steht nicht hier; sie laufen mit `repo run @semio-tech/norm-en1995-rs:test` (Rust) und `repo run @semio-tech/norm-en1995:test` (TypeScript). Der Editor hat Befehle und ein Katalogfeld, um Katalogfälle anzulegen.

### Was abgedeckt ist

Katalog T-01 bis T-124: Festigkeitstabellen (EN 338, EN 14080, Furnierschichtholz, BSP-Lamellen), k_mod, gamma_M je Produkt (EN und NA-DE), k_def, k_h/k_l/k_vol; Zug, Druck (k_c,90 nach Tabelle 6.1.5), Biegung, Schub mit Ausklinkungen (6.60 bis 6.62), Torsion, kombinierte Beanspruchung, Nettoquerschnitt; Stabilität (k_c, k_crit, seitliche Halterungen); veränderliche Querschnitte; Gebrauchstauglichkeit (w_fin = wG(1 + k_def) + wQ(1 + psi2 k_def), Schlupf, Deckenschwingung f1 und Schwinggeschwindigkeit); Verbindungen (Johansen-Brucharten a bis m, Einhängeeffekt mit Obergrenzen, Abstände nach Tabellen 8.2/8.4/8.5, Axiallast, Spalten, Blockversagen, Stahlbleche, Ringdübel, Nagelplatten und Zahnplatten); Bauteile (Gamma-Verfahren, Wandverfahren A/B, Scheiben, BSP); Brand (Abbrand, reduzierter Querschnitt, Schicht ohne Festigkeit); Brücken (Miner-Ermüdung, Fußgängerkomfort). Die Bauteilnachweise prüfen jede Grenzzustandskombination je Beanspruchung.

### Arbeitsbereich

Editor und schreibgeschützter Betrachter öffnen in drei handgefertigten Modi mit je eigenem Fensterlayout für Desktop, Tablet und Mobilgerät: Bauteile (ausgeklinktes Bauteil, k_mod-Matrix), Verbindungen (Stabdübel- und Nagelbild) und Brand (Abbrandtiefe). Jeder Modus hat ein Signaturfenster neben den gemeinsamen Fenstern Gliederung, Eigenschaften, 3D-Modell, Nachweise und Diagramme:

- k_mod-Matrix: Nutzungsklasse mal Lasteinwirkungsdauer (Tabelle 3.1) mit markierter Klasse und maßgebender Dauer des Bauteils, Auswahl der Nutzungsklasse und Dauerklasse jeder Einwirkung.
- Ausgeklinktes Bauteil: Ansicht mit Endausklinkung und typisierten Ausklinkungen, h_ef, Reichweite und Alpha, mit Zeilen für Höhe, Spannweite, Auflager und Ausklinkungswerte sowie Hinzufügen und Entfernen von Ausklinkungen.
- Verbindungsmittelbild: Grundriss mit a1, a2, a3,t und a4,t, die Verbindungsmittelzeilen der Verbindung und explizite Lagen mit Hinzufügen und Entfernen.
- Abbrandtiefe: der verkohlte Querschnitt nach der Branddauer, die Abbrandkurve und Zeilen für Branddauer, Querschnitt und Festigkeitsklasse.

Jedes Signaturfenster hat eine Textalternative und einen Tabellenzwilling, ist per Tastatur bedienbar und kennzeichnet den Status mit Zeichen und Wort, nie nur mit Farbe. Der Editor ändert das Dokument nur über Befehle (`setField`, `setFields`, `insertItem`, `removeItem`, `applyRemedy`, `duplicateEntities`, `pasteEntities`, `moveEntity`, `deleteEntities`); der Betrachter zeigt dieselben Fenster schreibgeschützt. Beschriftungen und Normbegriffe gibt es auf Englisch und Deutsch.

### Nicht abgedeckt

Katalog und typisierte Objekte überschneiden sich absichtlich: Ein Fall (`cases`: Katalogeintrag `T-nn`, Zahlen- und Texteingaben) ist eine freie Berechnung, ein typisiertes Objekt gehört zum Modell. Typisierte Objekte gibt es für einfach und doppelt geneigte, gekrümmte und Satteldachträger mit gekrümmtem Untergurt (`tapers`), Ausklinkungen und Löcher an der Unter- oder Oberseite (`cutouts`), Verbindungsmittelbilder, die eine Verbindung einem Bauteil zuordnen, mit a2 und expliziten Lagen (`fasteners`), BSP-Platten mit Lagen (`panels`), Decken (`floors`), Wand-, Decken- und Dachscheiben (`diaphragms`), Fachwerke (`trusses`), Aussteifungen (`bracings`) und quer vorgespannte Brückendecks (`decks`). Die GZT-Gleichung (`ulsEquation`: 6.10 oder 6.10a/6.10b mit xi = 0,85) ist wählbar; M_crit wird immer aus dem Eigenwert nach 6.31 berechnet.

Ringdübel, Scheibendübel, Zahnplatten und Nagelplatten werden als Katalogeinträge berechnet, aber in der Szene nicht gezeichnet. Der Deckennachweis eines Deckenbauteils nimmt ein quadratisches Feld und 22 mm Beplankung an; mit einem `floors`-Objekt lassen sich Feldbreite und beide Steifigkeiten eingeben.

### Ungeprüfte Werte

Das Register (`ndp.en1995.*`) enthält 746 Werte: 240 sind als geprüft markiert, 506 nicht. Geprüft sind nur die Festigkeitszeilen der Vollholzklassen C14 bis C50 und D18 bis D70, und zwar gegen Bibliothekstabellen, nicht gegen die gedruckte Norm. Ungeprüft sind alle übrigen Werte: jede Festigkeitszeile für Brettschichtholz, Furnierschichtholz und BSP, alle Werte für k_mod, k_def und gamma_M, k_cr, beta_0, beta_n, die Brandbeiwerte, die Grenzwerte für Durchbiegung, Decken und Aussteifung, die Brücken- und Deckparameter, die eta-Werte in Anhang C, die BSP- und Scheibenparameter sowie die Konstanten einzelner Katalogeinträge. Ein Ergebnis, das auf einem ungeprüften Wert beruht, weist darauf hin.

### 3D-Ansichten

Stab als extrudiertes Rechteck (Brettschichtholz zeigt Lamellenlinien); bei Branddauer größer null Restquerschnitt sowie Hüllen für verkohlte Schicht und Schicht ohne Festigkeit; Lager, Auflagerplatten gebunden an den c90-Nachweis, seitliche Halterungen, Ausklinkungsraum gebunden an 6.5.2 oder Schub; Linien- und Punktlastsymbole; Schwingungsform mit f1 oder verformte Lage, wenn das Gebrauchsverhältnis mindestens 0,5 beträgt; an Spannweite, Breite und Höhe gebundene Maße. Verbindungen: gestapelte Holzquader und Stahlbleche, Verbindungsmittelfeld (Nagel, Schraube, Bolzen mit 1 mm Spiel, Stabdübel), durchscheinende Abstandszonen a1, a2, a3, a4, jeweils nach ihrem eigenen Nachweis gefärbt, Beschriftung der maßgebenden Johansen-Bruchart.

### Diagramme (Tabellenzwillinge)

k_mod über Dauer und Nutzungsklasse; Kurven k_c und k_crit mit y/z-Markern (ziehen die Knicklängen); Durchbiegungsanteile gegen L-Grenzen; Abbrandtiefe über der Branddauer (Marker zieht die Dauer); Decken-f1 und Schwinggeschwindigkeit über der Spannweite; Fußgängerbrücken-f1; Lochleibungsfestigkeit über dem Durchmesser; Johansen-Bruchartbalken; erforderliche gegen vorhandene Abstände (Marker ziehen die drei Abstände).

### Editierbare Griffe

Spannweite (bei zwei Feldern halbiert dargestellt), Breite, Höhe (40-mm-Lamellenraster bei Brettschichtholz), Auflagerlänge, Abstand seitlicher Halterungen, Ausklinkungstiefe und -abstand, Branddauer; Verbindung a1, a3, a4, Anzahl, Reihen, Durchmesser, t1, t2 oder Blechdicke, Scherflächen; veränderliche Querschnitte und Ausschnitte: Winkel, Firsthöhe, Innenradius, Lamellendicke, Firstwinkel, Lage, Länge, Tiefe, Lochhöhe, Neigung und Anzahl der Stäbe; Verbindungsmittelbilder: Lagen, Anzahlen und Abstände.

### Durchgerechnete Beispiele

Mitgelieferte Beispiele: Brettschichtholz-Deckenträger, Brettschichtholz-Fußgängerbrücke, Holz mit mehreren Fehlern, überlastete Fußgängerbrücke.

1. "Brettschichtholz-Deckenträger" öffnen und den Höhengriff ziehen (Schritte von 40 mm). Marker k_c/k_crit, Durchbiegungsanteile und Schwingungsnachweis aktualisieren sich.
2. "Überlastete Fußgängerbrücke" öffnen: Der Komfortnachweis schlägt fehl; den Spannweitengriff kürzer ziehen und f1 im Brückendiagramm steigen sehen.
3. In "Holz mit mehreren Fehlern" eine Verbindung wählen und a1 ziehen; die a1-Zone ändert ihre Farbe mit dem Abstandsnachweis.

Referenzwerte (Spezifikation): Das Beispiel E2 ergibt k_c = 0,28457 und N_Rd = 36,77 kN; Beispiel E6 ergibt 7,532 kN und 4,635 kN; 18 Fälle (mindestens 30 Werte) werden mit einem unabhängigen Orakel auf 1 % verglichen.
