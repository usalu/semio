---
name: en1994
kind: user
---

# EN 1994 Composite steel and concrete

Shared guide: [norm](../../README.md).

## English

### Status

The state of the tests changes with every run and is not written here; run them with `repo run @semio-tech/norm-en1994-rs:test` (Rust) and `repo run @semio-tech/norm-en1994:test` (TypeScript).

### What is covered

Materials; section classification; effective width; global analysis choice; bending resistance by plastic stress block (full and partial shear connection, linear interpolation), hogging moment; shear connectors (P_Rd, minimum degree of connection eta_min, layout and spacing, longitudinal shear V_l,Rd); vertical shear and bending-shear interaction; lateral-torsional buckling (M_cr of the bare beam with warping and inverted U-frame); composite columns (N_pl, M-N polygon, second order, CHS confinement); composite slabs with profiled sheeting (m-k resistance, bending, vertical shear, punching, serviceability); serviceability (staged stresses, deflection with creep and shrinkage, crack control); fire (EN 1994-1-2: protected steel temperature by time stepping, M_fi,Rd, insulation, slab criteria); bridge girders (effective width at supports, cracked analysis, crack control, stud group, fatigue incl. reinforcement).

### Not covered

The concrete and reinforcement property tables of EN 1994-1-2 3.2 are not modelled as checks of their own (C-45 covers the steel strength reduction and specific heat). The rib pitch and the I section of encased columns are derived from the entered sizes, not entered. Concrete inside the ribs is not drawn in the 3D view.

### Unverified values

Every EN 1994 row of the shared registry of nationally determined parameters has the status unverified: no value has been compared with the printed standard yet. Assumptions of note: Table 6.2 k_t,max values and the NA-DE sheeting restriction; k_c C_4 = pi and alpha = 2; transverse reinforcement lever 0.8 d; creep phi = 2.5, shrinkage 0.3 per mille, psi_L 1.1/0.55, NA-DE deflection limits (L/250 EN, L/300 DE total, L/300 variable); rib pitch 0.25 m and developed-length factor 1.2; sheeting S280GD; slab punching critical perimeter at 2 d_p around a 200 mm square; slab fire h_eff limits 60/80/100/120 mm; protection data (lambda 0.12, c 1000, rho 800); reinforcement fatigue 162.5 MPa at 10^6 cycles, k_2 = 9, gamma 1.15; FLM3 surrogate forces 240 kN and 60 kN; rebar at 50 mm from the edge; E_cm from f_ck + 8.

### Workspace

The editor and the viewer open in three handcrafted modes, each with its own window tree on desktop, tablet and phone: Beams (composite section in the centre, beam list and inputs on the left, 3D model, diagrams and checks on the right), Shear connection (stud layout in the centre) and Slabs (composite slab in the centre). The three signature windows are the composite section (slab over the effective width, profiled sheeting, steel section and plastic neutral axis, with the plastic stress blocks), the stud layout along the span (studs in plan with the degree of shear connection and the partial-connection curve) and the composite slab (moment over the span against the bending resistance). Each has a table twin and a text alternative. In the editor they edit through the event-sourced commands setField, insertItem and removeItem (pick the steel section, slab thickness, sheeting height, add or remove a stud, and the draggable slab, sheeting, span and stud-station markers); the viewer shows the same windows read-only. The workspaces are declared with the shared Workspace building block and registered for the shell; the language-agnostic fixtures are in the folder 🖐️handcrafted (file 🔣️.json) of the editor and the viewer. The sheeting ribs of the composite section are drawn schematically (six ribs over the effective width).

### 3D views

Steel I member with deflection overlay from the serviceability check; concrete slab plate with a translucent effective-width ghost; profiled sheeting as thin-walled member with ribs transverse or parallel; shear studs at their stations, coloured by the utilisation per stud (or by the elastic shear flow when that check is absent); fire temperature fields of the steel, slab and reinforcement at mid-span; transverse and hogging rebar; PNA plane; cracked zone; supports, construction restraints; area and point loads; dimensions bound to fields; eta label; clause badge; failure glyphs (lateral-torsional buckling, bending, connection, fatigue, cracking). Columns: CHS, RHS, encased and partially encased steel with concrete body and rebar. Slabs: strip with sheeting, bars, supports and loads.

### Diagrams (table twins)

Plastic stress blocks with PNA; partial-connection M(eta) with draggable marker (writes the stud count); Ollgaard stud load-slip; deflection line (marker writes the span); shear flow against stud resistance; column M-N polygon with alpha_M polygon, demand and utilisation ray; column buckling curve (marker writes the length); slab moment over span.

### Editable handles

Beam span, slab thickness, effective width (writes the spacing when capped, otherwise the span), stud spacing, studs per rib, stud count, sheeting height and orientation, catalogue section; column length, size, wall; slab span, thickness, sheeting height and orientation. Numeric section drags pick the nearest HEB (HEB 300 to HEB 700 offered).

### Worked examples

Shipped examples: composite floor beam, composite floor beam (failing), composite bridge girder, composite bridge showcase.

1. Open "composite floor beam (failing)". The stud rows and the slab's m-k bending row fail; select the stud row and drag the stud count marker in the M(eta) diagram upwards until the connection check no longer fails; it then reads Unverified basis, because the values are not confirmed.
2. Open the floor beam and drag the span handle: the effective-width ghost and the deflection overlay change; the deflection line marker shows the span.
3. Open the bridge girder and view the hogging cracked zone and the stud group.

Reference values: the committed oracle cases hold SI inputs that a Python oracle (scipy, shapely) and the production evaluators both compute; the scenario `oracle-comparison-en1994-1` compares them. The scene oracle (`🎬️scene/🔮️oracles`) checks the drawn plastic neutral axis against the force equilibrium of a shapely section.

## Deutsch

### Stand

Der Stand der Tests ändert sich mit jedem Lauf und steht nicht hier; sie laufen mit `repo run @semio-tech/norm-en1994-rs:test` (Rust) und `repo run @semio-tech/norm-en1994:test` (TypeScript).

### Was abgedeckt ist

Baustoffe; Querschnittsklassifizierung; mitwirkende Breite; Wahl der Schnittgrößenermittlung; Biegetragfähigkeit nach plastischem Spannungsblock (volle und teilweise Verdübelung, lineare Interpolation), negatives Moment; Verbundmittel (P_Rd, Mindestverdübelungsgrad eta_min, Anordnung und Abstände, Längsschub V_l,Rd); Querkraft und Interaktion Biegung-Querkraft; Biegedrillknicken (M_cr des Stahlträgers mit Wölbung und des umgekehrten U-Rahmens); Verbundstützen (N_pl, M-N-Polygon, Theorie zweiter Ordnung, Umschnürung bei Rundrohr); Verbunddecken mit Profilblech (m-k-Verfahren, Biegung, Querkraft, Durchstanzen, Gebrauchstauglichkeit); Gebrauchstauglichkeit (Spannungen nach Bauzuständen, Durchbiegung mit Kriechen und Schwinden, Rissbreitenbegrenzung); Brand (EN 1994-1-2: Temperatur geschützter Stahlteile im Zeitschritt, M_fi,Rd, Wärmedämmung, Deckenkriterien); Brückenträger (mitwirkende Breite an Stützen, gerissene Schnittgrößenermittlung, Rissbreitenbegrenzung, Dübelgruppe, Ermüdung einschließlich Bewehrung).

### Nicht abgedeckt

Die Tabellen der Beton- und Bewehrungseigenschaften nach EN 1994-1-2, 3.2 sind nicht als eigene Nachweise modelliert (C-45 deckt die Abminderung der Stahlfestigkeit und die spezifische Wärme ab). Der Rippenabstand und der I-Querschnitt einbetonierter Stützen werden aus den eingegebenen Maßen abgeleitet, nicht eingegeben. Beton in den Rippen wird in der 3D-Ansicht nicht gezeichnet.

### Ungeprüfte Werte

Jede EN-1994-Zeile im gemeinsamen Verzeichnis der national festzulegenden Parameter hat den Status ungeprüft: Noch kein Wert wurde mit der gedruckten Norm verglichen. Wichtige Annahmen: Tabelle 6.2 Werte k_t,max und die NA-DE-Einschränkung für Profilbleche; k_c C_4 = pi und alpha = 2; Hebelarm der Querbewehrung 0,8 d; Kriechen phi = 2,5, Schwinden 0,3 Promille, psi_L 1,1/0,55, NA-DE-Durchbiegungsgrenzen (L/250 EN, L/300 DE gesamt, L/300 veränderlich); Rippenabstand 0,25 m und Abwicklungsfaktor 1,2; Profilblech S280GD; kritischer Rundschnitt der Decke bei 2 d_p um ein 200-mm-Quadrat; Grenzen h_eff der Deckenbrandprüfung 60/80/100/120 mm; Bekleidungsdaten (lambda 0,12, c 1000, rho 800); Bewehrungsermüdung 162,5 MPa bei 10^6 Zyklen, k_2 = 9, gamma 1,15; Ersatzkräfte FLM3 240 kN und 60 kN; Bewehrung 50 mm vom Rand; E_cm aus f_ck + 8.

### Arbeitsbereich

Editor und Viewer öffnen in drei handgefertigten Modi, jeder mit eigenem Fensterbaum für Desktop, Tablet und Telefon: Träger (Verbundquerschnitt in der Mitte, Trägerliste und Eingaben links, 3D-Modell, Diagramme und Nachweise rechts), Verdübelung (Dübelanordnung in der Mitte) und Decken (Verbunddecke in der Mitte). Die drei Leitfenster sind der Verbundquerschnitt (Platte über der mitwirkenden Breite, Profilblech, Stahlprofil und plastische Nulllinie, mit den plastischen Spannungsblöcken), die Dübelanordnung über die Spannweite (Dübel im Grundriss mit Verdübelungsgrad und Teilverdübelungskurve) und die Verbunddecke (Moment über der Spannweite gegen die Biegetragfähigkeit). Jedes hat einen Tabellenzwilling und eine Textalternative. Im Editor ändern sie über die ereignisbasierten Befehle setField, insertItem und removeItem (Stahlprofil wählen, Plattendicke, Profilblechhöhe, Dübel hinzufügen oder entfernen und die ziehbaren Marker für Platte, Profilblech, Spannweite und Dübelstationen); der Viewer zeigt dieselben Fenster schreibgeschützt. Die Arbeitsbereiche sind mit dem gemeinsamen Baustein Workspace deklariert und für die Shell registriert; die sprachunabhängigen Fixtures liegen im Ordner 🖐️handcrafted (Datei 🔣️.json) von Editor und Viewer. Die Profilblechrippen des Verbundquerschnitts sind schematisch gezeichnet (sechs Rippen über der mitwirkenden Breite).

### 3D-Ansichten

Stahl-I-Träger mit Durchbiegungsüberlagerung aus dem Gebrauchsnachweis; Betonplatte mit durchscheinendem Geisterbild der mitwirkenden Breite; Profilblech als dünnwandiges Bauteil mit Rippen quer oder parallel; Kopfbolzendübel an ihren Stationen, gefärbt nach der Ausnutzung je Dübel (oder nach dem elastischen Schubfluss, wenn dieser Nachweis fehlt); Temperaturfelder von Stahl, Platte und Bewehrung im Brandfall in Feldmitte; Quer- und Stützbewehrung; Ebene der plastischen Nulllinie; gerissener Bereich; Lager, Montagehalterungen; Flächen- und Einzellasten; an Felder gebundene Maße; eta-Beschriftung; Abschnittsplakette; Versagenssymbole (Biegedrillknicken, Biegung, Verbindung, Ermüdung, Rissbildung). Stützen: Rundrohr, Rechteckrohr, einbetonierte und teilweise einbetonierte Stahlprofile mit Betonkörper und Bewehrung. Decken: Streifen mit Profilblech, Stäben, Lagern und Lasten.

### Diagramme (Tabellenzwillinge)

Plastische Spannungsblöcke mit Nulllinie; teilweise Verdübelung M(eta) mit ziehbarem Marker (schreibt die Dübelzahl); Ollgaard-Dübelkennlinie; Durchbiegungslinie (Marker schreibt die Spannweite); Schubfluss gegen Dübeltragfähigkeit; Stützen-M-N-Polygon mit alpha_M-Polygon, Beanspruchung und Ausnutzungsstrahl; Stützenknickkurve (Marker schreibt die Länge); Deckenmoment über der Spannweite.

### Editierbare Griffe

Trägerspannweite, Plattendicke, mitwirkende Breite (schreibt den Abstand, wenn begrenzt, sonst die Spannweite), Dübelabstand, Dübel je Rippe, Dübelzahl, Profilblechhöhe und -ausrichtung, Katalogprofil; Stützenlänge, -größe, -wand; Deckenspannweite, -dicke, Profilblechhöhe und -ausrichtung. Numerische Profilzüge wählen das nächste HEB (HEB 300 bis HEB 700 angeboten).

### Durchgerechnete Beispiele

Mitgelieferte Beispiele: Verbunddeckenträger, Verbunddeckenträger (nicht erfüllt), Verbundbrückenträger, Verbundbrücken-Gesamtbeispiel.

1. "Verbunddeckenträger (nicht erfüllt)" öffnen. Die Dübelzeilen und die m-k-Biegezeile der Decke schlagen fehl; die Dübelzeile wählen und den Dübelzahl-Marker im M(eta)-Diagramm nach oben ziehen, bis der Verbindungsnachweis nicht mehr fehlschlägt; er lautet dann "Ungeprüfte Grundlage", weil die Werte nicht bestätigt sind.
2. Den Deckenträger öffnen und den Spannweitengriff ziehen: Geisterbild der mitwirkenden Breite und Durchbiegungsüberlagerung ändern sich; der Marker der Durchbiegungslinie zeigt die Spannweite.
3. Den Brückenträger öffnen und den gerissenen Stützbereich sowie die Dübelgruppe ansehen.

Referenzwerte: Die eingecheckten Orakelfälle enthalten SI-Eingaben, die ein Python-Orakel (scipy, shapely) und die produktiven Berechnungen beide auswerten; das Szenario `oracle-comparison-en1994-1` vergleicht sie. Das Szenen-Orakel (`🎬️scene/🔮️oracles`) prüft die gezeichnete plastische Nulllinie gegen das Kräftegleichgewicht eines shapely-Querschnitts.
