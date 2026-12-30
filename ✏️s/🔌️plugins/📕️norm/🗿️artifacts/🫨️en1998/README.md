---
name: en1998
kind: user
---

# EN 1998 Earthquake resistance

Shared guide: [norm](../../README.md).

## English

### Status

Partial. The TypeScript twins and codecs are tested, and an independent Python reference reproduces every mutation vector. The Rust crates have not been compiled or run yet, so the checks, views and windows below describe the code, not a proven run. Nothing on this page is verified against the printed standard. The realisation of every specification entry (check, design case, data or not modelled) is listed in `🏅️standards/🔖️1/🪆️subsets/✳️any/🧭️spec-trace`.

### What is covered

Part 1 building checks: design spectrum (all four branches, beta = 0.2) and damping correction, vertical spectrum, base shear F_b with gamma_I, q and lambda, force distribution F_i, fundamental period (C_t, given, Rayleigh), accidental torsion delta = 1 + 0.6 x/L_e for a symmetric plan, left with an unverified basis because EN 1998-1 4.3.3.2.4(2) may ask for 1.2, and 1 + 1.2 x/L_e when the centres of mass and stiffness are apart (shown as information, the storey shears are checked; an irregular plan leaves them open), elevation regularity (soft storey below 0.70 of the storey above, q reduced by 20 %), drift d_r nu / (theta h), P-delta tiers, radiation damping k_f/k_s of at least 1.5, component combination E_x + 0.3 E_y, masonry simplified rule. Parts 2 to 6 simplified checks: bridges (isolated or fixed, bearing displacement), assessment (return-period factor, knowledge levels), silos and tanks (Housner), towers and chimneys, foundations, retaining walls. A zero resistance with a positive demand now fails. The NA-DE plateau acceleration S_aP,R and the ground combination are model inputs.

Checks on further model inputs:

- Part 1: ground type from v_s30, claimed regularity against plan slenderness, recesses and setbacks, seismic joint gap, non-structural elements with an entered importance factor gamma_a, load categories that fit the kind of structure, strong-column ratio per building and per joint, critical regions, diaphragms, steel section class, timber connections, masonry walls, base isolation.
- Part 2: piers and pier bases, bearings and isolators with an entered offset displacement (permanent and half the thermal displacement).
- Part 3: chord rotation, cyclic shear and FRP strengthening of assessed members.
- Part 4: tank shell assessments with their recorded sections, basis and evidence.
- Part 5: liquefaction, slope stability, foundation tie beams, Annex F bearing capacity and piles.
- Part 6: tower period from the bending stiffness.

The catalogue holds 66 design cases. Modal analysis (`C98-04`) is one of them; it takes its own case inputs and is not a document check.

### Not covered

No check was found for the capacity-design shear of beams and columns. Still open: the full retrofit procedure of Part 3 (AS-09) and, for buried pipelines in Part 4, site-specific displacement demands and project resistances (ST-03); the spec trace gives the remaining limits of both. The digital S_aP,R map of the national annex is not included; a plateau chart takes its place. The torsional radius ellipse is not implemented.

### Unverified values

Plan slenderness 4, set-back 0.20, soft storey 0.70 and mass ratio 1.5 (the last two are own assumptions), P-delta 0.2, compression steel share 0.5 and slope safety factor 1.0: registry rows that can fail a check but never show it as passed without the unverified basis; the NA.4 table, where the repository has B-T = 1.25 and C-T = 1.50 and the specification B-T = 1.00 and C-T = 1.25 (conflict, not settled: the repository keeps the larger values, which give the larger seismic action and are on the safe side; the leading checks name both values in their explanation); vertical spectrum a_vg/a_g = 0.9 with T_B/T_C/T_D = 0.05/0.15/1.0 for type 1 (NA-DE value unverified); q_max table, psi_2 for snow, masonry ratios, nu, CF factors, silo, tank and tower constants.

### 3D views

Buildings: plan footprint with bound L_x and L_y; storey slabs coloured by the storey-force, drift and P-delta checks with soft-storey highlight (error hatch and failure glyph) and bound height; column grid; capacity-design joint boxes, from the joint rows of the model or, without any, at every column head in the colour of the node check; mass glyph per storey; centres of mass and stiffness with eccentricity e_0 and accidental eccentricity e_ai; lateral force arrows per system (F_i x delta, shifted by e_ai); first mode shape overlay; drift bars per storey; seismic joints between neighbours coloured by gap against sqrt(d1^2 + d2^2). Silos and tanks as revolved shells with content and base-shear arrow; towers and chimneys as vertical tubes with overturning arrow; footings, retaining walls with seismic thrust, bridge deck on two piers with roller bearings.

### Diagrams (table twins)

Spectra (S_e, S_d, T_B, T_C, T_D, 2T_C, 4T_C, T1 marker with S_d, F_b; the marker drags the given T1 when the method is `given`), vertical spectrum, drift per building (limit 1.0, per-storey markers drag the drift fields), NA-DE plateau chart (S x S_aP,R over S_aP,R; the site marker drags S_aP,R), mode shapes, capacity-design ratio per joint, pushover curve and q chart per building, and diagrams for assessed members, foundations and the other structures.

### Editable handles

Plan width and length, storey height, storey permanent action (mass), centre of mass x and y, centre of stiffness x and y, tower height, silo and tank height and radius, wall height. Placement is stored per entity (x, y, z and yaw). 318 field paths have edit rules.

### Workspace

The editor and the read-only viewer open on three handcrafted modes instead of the generic five-window shell: Site and spectrum, Building and Elements. Each mode has its own window tree for desktop, tablet and mobile, led by the signature window of the mode.

- Design spectrum: the elastic and design spectra of the site with their table twin, the ground type, spectrum type and importance class (EN annex) or the subsoil combination (DE annex) as choice rows, the reference ground acceleration, the corner parameters a_g, S, T_B, T_C, T_D and gamma_I, and per building T1 and per system the behaviour factor q (editable), S_d(T1) and the base shear.
- Storey stack: the storeys from the top down with the seismic mass, the storey shear per direction against the shear resistance and the interstorey drift against its limit (EN 1998-1, 4.4.3.2), each status a glyph and a word, the editable height, mass, drift and resistance rows and the rows that add and remove storeys, and the shear and drift drawings of the scene.
- Elements: the members of each building with role, material, minimum dimension and the detailing compatible with q, the status of their checks, the editable section, reinforcement and stiffness rows and the rows that add and remove members.

Every drawing has a text alternative and a table twin, every row is keyboard operable and no status is carried by colour alone. The viewer shows the same windows read-only, without the inspector and outliner. The mode and window list is fixed by the language-agnostic fixture `✏️editor/🧪️tests/🖐️handcrafted/🔣️.json`.

### Worked examples

Shipped examples: seismic RC frame, seismic multi-part, and a failing variant of each.

1. Open "seismic RC frame". In the spectra diagram drag nothing (T1 is computed); instead, drag the storey height handle: T1, S_d, F_b and the drift bars update.
2. Move the centre of stiffness handle away from the centre of mass: e_0 grows, the torsion factor changes and the force arrows shift.
3. Open the failing variant and read the soft-storey highlight; the remedy raises the lower storey stiffness.

Reference values (Rust tests not yet run): spectra at every sampled period, F_b, F_i = F_b m z / sum(m z) and the first eigenmode (numpy eigh) are compared with an independent oracle; drift utilisation d_r nu/(theta h).

## Deutsch

### Stand

Teilweise. Die TypeScript-Zwillinge und Codecs sind getestet, und eine unabhängige Python-Referenz bildet jeden Mutationsvektor nach. Die Rust-Crates wurden noch nicht kompiliert oder ausgeführt; die Nachweise, Ansichten und Fenster unten beschreiben daher den Code, keinen belegten Lauf. Nichts auf dieser Seite ist gegen die gedruckte Norm geprüft. Die Umsetzung jedes Spezifikationseintrags (Nachweis, Bemessungsfall, Daten oder nicht modelliert) steht in `🏅️standards/🔖️1/🪆️subsets/✳️any/🧭️spec-trace`.

### Was abgedeckt ist

Gebäudenachweise nach Teil 1: Bemessungsspektrum (alle vier Zweige, beta = 0,2) und Dämpfungskorrektur, vertikales Spektrum, Basisquerkraft F_b mit gamma_I, q und lambda, Verteilung der Kräfte F_i, Grundperiode (C_t, angegeben, Rayleigh), zufällige Torsion delta = 1 + 0,6 x/L_e (vereinfachtes Verfahren nur bei regulärem Grundriss), Regelmäßigkeit im Aufriss (weiches Geschoss unter 0,70 des darüberliegenden, q um 20 % abgemindert), Verschiebung d_r nu / (theta h), P-Delta-Stufen, Strahlungsdämpfung k_f/k_s mindestens 1,5, Komponentenkombination E_x + 0,3 E_y, vereinfachte Regel für Mauerwerk. Vereinfachte Nachweise der Teile 2 bis 6: Brücken (isoliert oder fest, Lagerverschiebung), Bewertung (Wiederkehrperiodenfaktor, Kenntnisstufen), Silos und Tanks (Housner), Türme und Schornsteine, Gründungen, Stützwände. Eine Beanspruchbarkeit null bei positiver Beanspruchung schlägt nun fehl. Die NA-DE-Plateau-Beschleunigung S_aP,R und die Baugrundkombination sind Modelleingaben.

Nachweise zu weiteren Modelleingaben:

- Teil 1: Baugrundklasse aus v_s30, angegebene Regelmäßigkeit gegen Grundrissschlankheit, Rücksprünge und Einzüge, Fugenbreite zwischen Gebäuden, nichttragende Bauteile mit eingegebenem Bedeutungsbeiwert gamma_a, Lastkategorien passend zur Bauwerksart, Verhältnis starke Stütze-schwacher Riegel je Gebäude und je Knoten, kritische Bereiche, Deckenscheiben, Stahl-Querschnittsklasse, Holzverbindungen, Mauerwerkswände, Basisisolierung.
- Teil 2: Pfeiler und Pfeilerfüße, Lager und Isolatoren mit eingegebener Vorverschiebung (ständige und halbe Temperaturverschiebung).
- Teil 3: Sehnendrehwinkel, zyklischer Schub und Faserverbund-Verstärkung bewerteter Bauteile.
- Teil 4: Bewertungen der Tankschale mit erfassten Querschnitten, Grundlagen und Belegen.
- Teil 5: Bodenverflüssigung, Böschungsstabilität, Fundamentbalken, Grundbruch und Pfähle nach Anhang F.
- Teil 6: Turmperiode aus der Biegesteifigkeit.

Der Katalog enthält 66 Bemessungsfälle. Die Modalanalyse (`C98-04`) ist einer davon; sie hat eigene Eingaben und ist kein Dokumentnachweis.

### Nicht abgedeckt

Für die Kapazitätsbemessung der Querkraft von Riegeln und Stützen wurde kein Nachweis gefunden. Offen sind außerdem das vollständige Ertüchtigungsverfahren in Teil 3 (AS-09) und für erdverlegte Rohrleitungen in Teil 4 standortspezifische Verschiebungen und projektbezogene Widerstände (ST-03); die verbleibenden Grenzen beider stehen in der Spezifikationsverfolgung. Die digitale S_aP,R-Karte des Nationalen Anhangs ist nicht enthalten; an ihrer Stelle steht ein Plateau-Diagramm. Die Torsionsradius-Ellipse ist nicht umgesetzt.

### Ungeprüfte Werte

Torsionsgrenze delta höchstens 1,6 (eigene Grenze, keine Klausel); angegebenes T1 höchstens 1,5 x C_t-Schätzung und k_f/k_s mindestens 1,5; die Tabelle NA.4, bei der das Repository B-T = 1,25 und C-T = 1,50 hat, die Spezifikation B-T = 1,00 und C-T = 1,25 (Widerspruch, nicht geklärt: Das Repository behält die größeren Werte, die die größere Erdbebeneinwirkung ergeben und auf der sicheren Seite liegen; die führenden Nachweise nennen beide Werte in ihrer Begründung); vertikales Spektrum a_vg/a_g = 0,9 mit T_B/T_C/T_D = 0,05/0,15/1,0 für Typ 1 (NA-DE-Wert ungeprüft); q_max-Tabelle, psi_2 für Schnee, Mauerwerksverhältnisse, nu, CF-Faktoren, Silo-, Tank- und Turmkonstanten.

### 3D-Ansichten

Gebäude: Grundriss mit gebundenem L_x und L_y; Geschossdecken, gefärbt nach den Nachweisen für Geschosskräfte, Verschiebung und P-Delta mit Hervorhebung weicher Geschosse (Fehlerschraffur und Versagenssymbol) und gebundener Höhe; Stützenraster; Knotenkästen der Kapazitätsbemessung aus den Knotenzeilen des Modells oder, wenn keine vorhanden sind, an jedem Stützenkopf in der Farbe des Knotennachweises; Massensymbol je Geschoss; Massen- und Steifigkeitsmittelpunkt mit Ausmitte e_0 und zufälliger Ausmitte e_ai; Horizontalkraftpfeile je System (F_i x delta, um e_ai verschoben); Überlagerung der ersten Eigenform; Verschiebungsbalken je Geschoss; Erdbebenfugen zwischen Nachbarn, gefärbt nach Fugenbreite gegen sqrt(d1^2 + d2^2). Silos und Tanks als Rotationsschalen mit Inhalt und Basisquerkraftpfeil; Türme und Schornsteine als senkrechte Rohre mit Kipppfeil; Fundamente, Stützwände mit seismischem Schub, Brückenplatte auf zwei Pfeilern mit Rollenlagern.

### Diagramme (Tabellenzwillinge)

Spektren (S_e, S_d, T_B, T_C, T_D, 2T_C, 4T_C, T1-Marker mit S_d, F_b; der Marker zieht das angegebene T1, wenn das Verfahren `given` ist), vertikales Spektrum, Verschiebung je Gebäude (Grenze 1,0, Marker je Geschoss ziehen die Verschiebungsfelder), NA-DE-Plateau-Diagramm (S x S_aP,R über S_aP,R; der Standortmarker zieht S_aP,R), Eigenformen, Verhältnis der Kapazitätsbemessung je Knoten, Pushover-Kurve und q-Diagramm je Gebäude sowie Diagramme für bewertete Bauteile, Gründungen und die übrigen Tragwerke.

### Editierbare Griffe

Grundrissbreite und -länge, Geschosshöhe, ständige Geschosseinwirkung (Masse), Massenmittelpunkt x und y, Steifigkeitsmittelpunkt x und y, Turmhöhe, Silo- und Tankhöhe und -radius, Wandhöhe. Die Platzierung wird je Objekt gespeichert (x, y, z und Drehung). 318 Feldpfade haben Bearbeitungsregeln.

### Arbeitsbereich

Editor und Viewer öffnen drei handgefertigte Modi statt der generischen Fünf-Fenster-Oberfläche: Standort und Spektrum, Gebäude und Bauteile. Jeder Modus hat einen eigenen Fensterbaum für Desktop, Tablet und Mobilgerät, angeführt vom Signaturfenster des Modus.

- Bemessungsspektrum: die elastischen und Bemessungsspektren des Standorts mit Tabellenzwilling, Baugrundtyp, Spektrumtyp und Bedeutungskategorie (EN-Anhang) oder die Untergrundkombination (DE-Anhang) als Auswahlzeilen, die Referenz-Bodenbeschleunigung, die Eckwerte a_g, S, T_B, T_C, T_D und gamma_I sowie je Gebäude T1 und je System der Verhaltensbeiwert q (editierbar), S_d(T1) und der Basisschub.
- Geschossstapel: die Geschosse von oben nach unten mit seismischer Masse, Stockwerksquerkraft je Richtung gegen den Schubwiderstand und Stockwerksverschiebung gegen ihren Grenzwert (EN 1998-1, 4.4.3.2), jeder Status als Symbol und Wort, die editierbaren Zeilen für Höhe, Masse, Verschiebung und Widerstand, die Zeilen zum Hinzufügen und Entfernen von Geschossen und die Schub- und Verschiebungszeichnungen der Szene.
- Bauteile: die Bauteile jedes Gebäudes mit Rolle, Werkstoff, Mindestabmessung und der mit q verträglichen Konstruktion, der Stand ihrer Nachweise, die editierbaren Zeilen für Querschnitt, Bewehrung und Steifigkeit und die Zeilen zum Hinzufügen und Entfernen von Bauteilen.

Jede Zeichnung hat eine Textalternative und einen Tabellenzwilling, jede Zeile ist per Tastatur bedienbar und kein Status wird allein durch Farbe vermittelt. Der Viewer zeigt dieselben Fenster schreibgeschützt, ohne Inspektor und Gliederung. Modi und Fenster legt die sprachunabhängige Fixture `✏️editor/🧪️tests/🖐️handcrafted/🔣️.json` fest.

### Durchgerechnete Beispiele

Mitgelieferte Beispiele: seismischer Stahlbetonrahmen, seismisch mehrteilig und je eine nicht erfüllte Variante.

1. "Seismischer Stahlbetonrahmen" öffnen. Im Spektrumdiagramm lässt sich nichts ziehen (T1 wird berechnet); stattdessen den Geschosshöhengriff ziehen: T1, S_d, F_b und die Verschiebungsbalken aktualisieren sich.
2. Den Steifigkeitsmittelpunkt vom Massenmittelpunkt wegbewegen: e_0 wächst, der Torsionsfaktor ändert sich und die Kraftpfeile verschieben sich.
3. Die nicht erfüllte Variante öffnen und die Hervorhebung des weichen Geschosses lesen; die Abhilfe erhöht die Steifigkeit des unteren Geschosses.

Referenzwerte (Rust-Tests noch nicht ausgeführt): Spektren an jeder Stützstelle, F_b, F_i = F_b m z / Summe(m z) und die erste Eigenform (numpy eigh) werden mit einem unabhängigen Orakel verglichen; Verschiebungsausnutzung d_r nu/(theta h).
