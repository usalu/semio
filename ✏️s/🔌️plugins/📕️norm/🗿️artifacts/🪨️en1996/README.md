---
name: en1996
kind: user
---

# EN 1996 Masonry

Shared guide: [norm](../../README.md).

## English

### Status

The state of the tests changes with every run and is not written here; run them with `repo run @semio-tech/norm-en1996-rs:test` (Rust) and `repo run @semio-tech/norm-en1996:test` (TypeScript).

### What is covered

In the wall document checks: slenderness 5.5.1, material conformance, compression at top, middle and bottom with Phi_m (Annex G) and eccentricities, concentrated loads 6.1.3 (60 degree spreading, bearing area check; each load states its type of action, permanent, imposed or snow, which sets its partial and combination factors; a lifting load fails), shear 6.2 (f_vk with the EN cap or NA-DE f_vlt), lateral flexure 6.3 with earth pressure, reinforced walls 6.6, durability and bed joint, fire (EN 1996-1-2 tabulated), simplified method of EN 1996-3 with NA-DE limits and basement. New wall checks: unit fit and running-bond overlap, sill plus opening height, A_b against 0.45 A_ef, fire load. All 40 catalogue ids can run from the document; the two alternative lateral models (yield lines, arching) only warn and never fail.

Most of them run only when the document holds the matching data: wind for M-30 to M-33, piers and lintels for M-15 and M-61, ties and anchors for M-50 and M-51, confining elements for M-43, prestress for M-44, bars for M-05, M-41, M-42 and M-45, soil data for M-34, an isotherm depth for M-91, and shear walls or in-plane shear for M-20, M-21, M-81 and M-82. Chases and movement joints are checked too.

### Workspace

The editor and the read-only viewer open in three handcrafted modes, each with its own window layout on desktop, tablet and mobile: Walls (wall panel, reduction factor), Concentrated loads (eccentricity) and Lateral loads. Each mode has its own signature windows next to the shared outliner, properties, 3D model, checks and diagrams:

- Wall panel: elevation of the wall with its openings and supports (held edges, floor bearings), rows for length, height, thickness, held sides and bearing depth, and add or remove for openings.
- Reduction factor: Φ at top, middle and bottom as table rows, Φ over the height and Φ_m over the slenderness, with rows for height, thickness, held sides and Φ∞.
- Eccentricity: e at top, middle (e_mk) and bottom as table rows and the e(z) curve with the limits 0.05 t and 0.2 t, rows for the declared eccentricities and add or remove for the concentrated loads of the first load case.
- Lateral loads: the coefficient α₁ and the lateral capacity over the aspect ratio, with rows for wind and earth action and the panel geometry.

Every signature window has a text alternative and a table twin, works by keyboard and marks status with a glyph and a word, never colour alone. The editor changes the document only through `setField`, `setFields`, `insertItem`, `removeItem` and `applyRemedy`; the viewer shows the same windows read-only. Labels and norm terms are available in English and German.

### Not covered

No coefficient of the Annex E tables is transcribed. The yield-line solver stands in for them and gives the collapse load (square panel: 24 m/l^2, all edges fixed 48, SSFF 8, XXFF 16, FXFF 2), not the table coefficients. Not drawn: the two leaves of a cavity wall (its ties are drawn), ring beams, header, English and Flemish bonds, shear-wall compression zones and overturn line, plaster equivalent in fire, moment contours.

### Unverified values

All 361 EN 1996 values in the national-parameter registry are marked unverified; none has been compared with the printed standard. They include: delta shape factor table; K tables (clay groups 3 and 4, thin layer, lightweight, NA-DE computed with k, alpha, beta); f_k caps; f_vk0 table (0.30/0.20/0.10, thin layer 0.30, lightweight 0.15); NA-DE f_vlt = 0.45 f_bt,cal sqrt(1 + sigma/f_bt,cal) with f_bt,cal = 0.026 f_b and the EN cap 0.065 f_b; f_xk table; bond strength; K_E and G; creep and shrinkage; gamma_M by execution class and gamma_S; rho_2, wall-stiffening and slenderness limits; Phi_2; pier and lintel rules; flange overhang; accidental eccentricity; the yield-line replacement of Annex E coefficients; arching coefficient and l_a/t at most 25; EN 1996-3 limits and N_min; reinforced, confined and prestressed limits; tie densities; movement joints; frost and cover; l/d limits; execution limits; Phi_s; fire rows (all except clay group 1 come from the earlier code); mu_fi scaling; q ranges; psi factors; mortar requirement by exposure. The check rows state these ids.

### 3D views

Per wall: three utilisation zones (bottom, middle, top) as cut solids bound to the compression checks; window plates (glass) and door plates; concrete lintels with their declared bearing length; floor plate with bearing depth; base and held-edge supports by support sides; dimensions for length, height, thickness; failure glyphs (crushing, sliding, buckling). A hidden `bond` layer shows explicit running bond (half-unit offset, mortar joints inset); the overlap rule max(0.4 hu, 45 mm) colours an invalid bond in the error style; after 3 000 units, further walls show only bed-joint lines, up to 3 000 lines. The first 50 walls carry the analytical overlays, such as the arch thrust line. Loads: resultant N_Ed at top and bottom with eccentricity (declared + bearing + rotation, at least 0.05 t), concentrated loads with the 60 degree spreading zone, wind pressure, indicative yield-line regions. Reinforcement: vertical bars and bed-joint layers.

### Diagrams (table twins)

Eccentricity over height (limits 0.05 t and 0.2 t; markers drag the declared eccentricities), Phi at top, middle, bottom, capacity N_Ed against N_Rd, slenderness Phi_m over h_ef/t, f_k over f_b, shear f_vk, lateral alpha over h/l, lateral capacity w_Rd over h/l, fire t_min over the fire class, M-N curve of reinforced walls, prestress, chases, movement joints, bearing enhancement, check outcomes, bracing, diaphragm and design cases.

### Editable handles

Wall length, height, thickness, held sides (stepper); opening width, height, position, sill; floor bearing depth and span; eccentricity at top and bottom; concentrated load position and bearing length; fire class (diagram marker). Wall placements are stored in the document, but no handle drags them.

### Worked examples

Shipped examples: load-bearing wall, multi-fail masonry, full catalogue, full showcase, masonry showcase.

1. Open "load-bearing wall" and drag the wall height handle: Phi at the middle falls, the middle zone changes colour toward the warning ramp, the slenderness marker moves. The upper limit h/t is checked.
2. Widen an opening with its width handle: the lintel bearing and the pier compression zones update.
3. Open "multi-fail masonry" and step through failing rows with ]; each remedy is solved on the real check.

Reference values: Annex E closed forms SSSS 24, XXXX 48, SSFF 8, XXFF 16, FXFF 2 (times m/l^2); fire thickness for clay group 1 from the table.

## Deutsch

### Stand

Der Stand der Tests ändert sich mit jedem Lauf und steht nicht hier; sie laufen mit `repo run @semio-tech/norm-en1996-rs:test` (Rust) und `repo run @semio-tech/norm-en1996:test` (TypeScript).

### Was abgedeckt ist

In den Wand-Dokumentnachweisen: Schlankheit 5.5.1, Baustoffkonformität, Druck oben, in der Mitte und unten mit Phi_m (Anhang G) und Exzentrizitäten, Einzellasten 6.1.3 (60-Grad-Ausbreitung, Prüfung der Aufstandsfläche; jede Last nennt ihre Einwirkungsart, ständig, Nutzlast oder Schnee, die ihre Teilsicherheits- und Kombinationsbeiwerte festlegt; eine abhebende Last fällt durch), Schub 6.2 (f_vk mit EN-Kappung oder NA-DE f_vlt), Biegung quer 6.3 mit Erddruck, bewehrte Wände 6.6, Dauerhaftigkeit und Lagerfuge, Brand (EN 1996-1-2 tabellarisch), vereinfachtes Verfahren der EN 1996-3 mit NA-DE-Grenzen und Keller. Neue Wandnachweise: Steinpassung und Überbindung, Brüstung plus Öffnungshöhe, A_b gegen 0,45 A_ef, Brandlast. Alle 40 Katalogkennungen können aus dem Dokument laufen; die beiden alternativen Quermodelle (Bruchlinien, Gewölbewirkung) warnen nur und schlagen nie fehl.

Die meisten laufen nur, wenn das Dokument die passenden Daten enthält: Wind für M-30 bis M-33, Pfeiler und Stürze für M-15 und M-61, Anker für M-50 und M-51, Einfassungselemente für M-43, Vorspannung für M-44, Stäbe für M-05, M-41, M-42 und M-45, Bodendaten für M-34, eine Isothermentiefe für M-91 und Schubwände oder Schub in Wandebene für M-20, M-21, M-81 und M-82. Auch Schlitze und Bewegungsfugen werden nachgewiesen.

### Arbeitsbereich

Editor und schreibgeschützter Betrachter öffnen in drei handgefertigten Modi mit je eigenem Fensterlayout für Desktop, Tablet und Mobilgerät: Wände (Wandtafel, Abminderungsfaktor), Einzellasten (Ausmitte) und Horizontallasten. Jeder Modus hat eigene Signaturfenster neben den gemeinsamen Fenstern Gliederung, Eigenschaften, 3D-Modell, Nachweise und Diagramme:

- Wandtafel: Ansicht der Wand mit Öffnungen und Auflagern (gehaltene Ränder, Deckenauflager), Zeilen für Länge, Höhe, Dicke, gehaltene Seiten und Auflagertiefe sowie Hinzufügen und Entfernen von Öffnungen.
- Abminderungsfaktor: Φ an Kopf, Mitte und Fuß als Tabellenzeilen, Φ über die Höhe und Φ_m über die Schlankheit, mit Zeilen für Höhe, Dicke, gehaltene Seiten und Φ∞.
- Ausmitte: e an Kopf, Mitte (e_mk) und Fuß als Tabellenzeilen und die Kurve e(z) mit den Grenzen 0,05 t und 0,2 t, Zeilen für die angesetzten Ausmitten sowie Hinzufügen und Entfernen der Einzellasten des ersten Lastfalls.
- Horizontallasten: der Beiwert α₁ und die Querkraftragfähigkeit über das Seitenverhältnis, mit Zeilen für Wind- und Erddruckeinwirkung und die Tafelgeometrie.

Jedes Signaturfenster hat eine Textalternative und einen Tabellenzwilling, ist per Tastatur bedienbar und kennzeichnet den Status mit Zeichen und Wort, nie nur mit Farbe. Der Editor ändert das Dokument nur über `setField`, `setFields`, `insertItem`, `removeItem` und `applyRemedy`; der Betrachter zeigt dieselben Fenster schreibgeschützt. Beschriftungen und Normbegriffe gibt es auf Englisch und Deutsch.

### Nicht abgedeckt

Kein Beiwert der Tabellen des Anhangs E ist übertragen. An ihrer Stelle steht der Bruchlinienlöser; er liefert die Traglast (Quadratplatte: 24 m/l^2, alle Ränder eingespannt 48, SSFF 8, XXFF 16, FXFF 2), nicht die Tabellenbeiwerte. Nicht gezeichnet: die beiden Schalen einer zweischaligen Wand (ihre Anker sind gezeichnet), Ringbalken, Binder-, englischer und flämischer Verband, Druckzone und Kipplinie von Schubwänden, Putzäquivalent im Brandfall, Momentenlinien.

### Ungeprüfte Werte

Alle 361 Werte der EN 1996 im Register der nationalen Parameter sind als ungeprüft markiert; keiner wurde mit der gedruckten Norm verglichen. Dazu gehören: Tabelle des Formbeiwerts delta; K-Tabellen (Ziegelgruppen 3 und 4, Dünnbettmörtel, Leichtmörtel, NA-DE mit k, alpha, beta berechnet); f_k-Kappungen; f_vk0-Tabelle (0,30/0,20/0,10, Dünnbett 0,30, Leichtmörtel 0,15); NA-DE f_vlt = 0,45 f_bt,cal sqrt(1 + sigma/f_bt,cal) mit f_bt,cal = 0,026 f_b und die EN-Kappung 0,065 f_b; f_xk-Tabelle; Haftscherfestigkeit; K_E und G; Kriechen und Schwinden; gamma_M nach Ausführungsklasse und gamma_S; rho_2, Aussteifungs- und Schlankheitsgrenzen; Phi_2; Pfeiler- und Sturzregeln; Flanschüberstand; ungewollte Ausmitte; der Bruchlinienersatz für die Beiwerte aus Anhang E; Gewölbewirkung und l_a/t höchstens 25; Grenzen der EN 1996-3 und N_min; Grenzen für bewehrtes, umschnürtes und vorgespanntes Mauerwerk; Ankerdichten; Bewegungsfugen; Frost und Deckung; l/d-Grenzen; Ausführungsgrenzen; Phi_s; Brandzeilen (außer Ziegelgruppe 1 aus dem früheren Code); mu_fi-Skalierung; q-Bereiche; psi-Beiwerte; Mörtelanforderung nach Exposition. Die Nachweiszeilen nennen diese Kennungen.

### 3D-Ansichten

Je Wand: drei Ausnutzungszonen (unten, Mitte, oben) als geschnittene Körper, gebunden an die Drucknachweise; Fensterflächen (Glas) und Türflächen; Betonstürze mit der angegebenen Auflagerlänge; Deckenplatte mit Auflagertiefe; Fuß- und Randlager nach Haltungsseiten; Maße für Länge, Höhe, Dicke; Versagenssymbole (Zerdrücken, Gleiten, Knicken). Eine ausgeblendete Ebene `bond` zeigt den expliziten Läuferverband (Halbsteinversatz, eingerückte Mörtelfugen); die Überbindungsregel max(0,4 hu, 45 mm) färbt einen ungültigen Verband im Fehlerstil; nach 3 000 Steinen zeigen weitere Wände nur noch Lagerfugenlinien, höchstens 3 000. Die ersten 50 Wände tragen die rechnerischen Überlagerungen, etwa die Gewölbedrucklinie. Lasten: Resultierende N_Ed oben und unten mit Ausmitte (angegeben + Auflager + Verdrehung, mindestens 0,05 t), Einzellasten mit 60-Grad-Ausbreitungszone, Winddruck, anschauliche Bruchlinienbereiche. Bewehrung: senkrechte Stäbe und Lagerfugenbewehrung.

### Diagramme (Tabellenzwillinge)

Ausmitte über der Höhe (Grenzen 0,05 t und 0,2 t; Marker ziehen die angegebenen Ausmitten), Phi oben, Mitte, unten, Tragfähigkeit N_Ed gegen N_Rd, Schlankheit Phi_m über h_ef/t, f_k über f_b, Schub f_vk, Querbeanspruchung alpha über h/l, Quertragfähigkeit w_Rd über h/l, Brand t_min über der Feuerwiderstandsklasse, M-N-Kurve bewehrter Wände, Vorspannung, Schlitze, Bewegungsfugen, Erhöhung der Teilflächenpressung, Nachweisergebnisse, Aussteifung, Deckenscheibe und Bemessungsfälle.

### Editierbare Griffe

Wandlänge, -höhe, -dicke, gehaltene Seiten (Schrittschalter); Öffnungsbreite, -höhe, -lage, Brüstungshöhe; Auflagertiefe und Spannweite der Decke; Ausmitte oben und unten; Lage und Auflagerlänge der Einzellast; Feuerwiderstandsklasse (Diagramm-Marker). Wandplatzierungen stehen im Dokument, aber kein Griff verschiebt sie.

### Durchgerechnete Beispiele

Mitgelieferte Beispiele: tragende Wand, Mauerwerk mit mehreren Fehlern, vollständiger Katalog, vollständige Übersicht, Mauerwerksübersicht.

1. "Tragende Wand" öffnen und den Wandhöhengriff ziehen: Phi in der Mitte fällt, die mittlere Zone wandert zur Warnskala, der Schlankheitsmarker bewegt sich. Die obere Grenze h/t wird geprüft.
2. Eine Öffnung mit ihrem Breitengriff verbreitern: Sturzauflager und Druckzonen der Pfeiler aktualisieren sich.
3. "Mauerwerk mit mehreren Fehlern" öffnen und mit ] die nicht erfüllten Zeilen durchgehen; jede Abhilfe wird am echten Nachweis gelöst.

Referenzwerte: geschlossene Lösungen des Anhangs E: SSSS 24, XXXX 48, SSFF 8, XXFF 16, FXFF 2 (mal m/l^2); Brandwanddicke für Ziegelgruppe 1 aus der Tabelle.
