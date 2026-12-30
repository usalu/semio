---
name: en1993
kind: user
---

# EN 1993 Steel

Shared guide: [norm](../../README.md). EN 1993 is the reference editor: it is the only one that re-evaluates per entity.

## English

### Status

The state of the tests changes with every run and is not written here; run them with `repo run @semio-tech/norm-en1993-rs:test` (Rust) and `repo run @semio-tech/norm-en1993:test` (TypeScript).

### What is covered

In the model checks: tension, compression, bending about both axes, shear in both directions, torsion (St. Venant share), bending with shear and axial force, class 1 to 4 with effective properties, flexural and lateral-torsional buckling, interaction by Annex A and Annex B, shear buckling of unstiffened webs, fire (EN 1993-1-2: steel temperature with temperature-dependent specific heat, k_y, chi_fi), bolts (shear, bearing, spacings of Table 3.3, shear-tension interaction), welds (directional method), fatigue (EN 1993-1-9, S-N with cut-off, Miner), plated panels, silo shells (EN 1993-1-6, Annex D), piles, tension components, cold-formed members, towers and crane runways (simplified checks). Every ultimate row of a member is checked, not only the governing one.

Also evaluated in the model checks: frames (alpha_cr from the eigenvalue solution and, below the limit of Eq. 5.1, that is 10 for elastic and 15 for plastic analysis, second-order checks of every bar), storeys (alpha_cr against the same limits, sway, bracing; without a frame model a storey below the limit fails, because the sway moments are not amplified automatically), warping torsion, M_cr with lateral and torsional restraints, member method 6.3.4, parametric sections, built-up members, weld groups, the component method for end plates, base plates and bolt rows, hollow-section joints, foundation blocks, shear lag, patch loading, stiffened plates and the reduced stress method, edge-stiffener buckling and purlins (1-3), stainless member interaction and fire reduction (1-4), cables with sag and Ernst modulus (1-11), sheet piles with corrosion loss (5) and rainflow counting. The brittle-fracture check (1-10 Table 2.1) uses the design temperature and the temperature shifts of the member.

Library level only, without a caller in the model: the fatigue strength curve for shear stresses and the C_m rows of Table B.3 for transverse loading.

Load combinations (EN 1990 Eq. 6.10, accidental 6.11b, characteristic 6.14b) are formed per check from the characteristic load cases: a relieving permanent load gets gamma_G,inf, a relieving variable load is left out, every source leads once, interactions take all their effects from one combination. The EN annex also allows the pair 6.10a/b, which gives lower effects; EN 1993 stays with Eq. 6.10 there, on the safe side, while EN 1990 itself offers the pair for buildings. In fire the ultimate effects are multiplied by 0.65, or 0.7 with a storage load.

### Not covered

Shells other than the cylinder (1-6); towers, bridges, piles and crane runways beyond the simplified checks (3-1, 3-2, 2, 5, 6). The deflection check starts from the peak characteristic moment and the declared moment diagram (at least the 5/48 of a uniform load); a frame member with design node loads only has no characteristic value and is reported as not applicable. The self-weight of members and frame bars is not generated and has to be entered as a permanent action. Seismic combinations (EN 1998) and the equilibrium limit state are not checked. A base plate is checked for the one entered pair of N and M. Most cells of the brittle-fracture table (1-10 Table 2.1) are not transcribed; the check then reports "not applicable" instead of a limit. The class-4 shift of the centroid is applied about the y axis only; the shift about the z axis is zero. The NA-DE value of k_b is not implemented (bearing uses the EN form). lambda_c0 = 0.5 of the simplified lateral-torsional check is a constant in the code, not a registry value.

### Unverified values

The tabulated and recommended values of the standard come from the registry of norm values; some constants of formulas still stand in the program. Each check names the rows it rests on. As long as one of them is not confirmed in print, the check never passes: it stays `unverifiedBasis`. Three kinds of rows have no entry and stay open for that reason: the plate factor k under lateral pressure, the design cases that only combine entered values, and the buckling length from the nomogram, which EN 1993-1-1 does not contain. The floor frequency, the Horne approximation beside an eigenvalue, the section class 1 to 3 and the scope of the thin-shell checks are information without a verdict.

Reduction of the ultimate effects in fire 0.65 and 0.7 (source not yet found); all EN 1990 factors. Table 6.2: hot-finished hollow S420 curve a, a0 from 460 MPa; CHS M_N,Rd exponent 1.7; Table B.3 C_m rows for transverse loading; Annex A factors as transcribed; k_c values 0.94/0.86; EN 1993-1-2 Table 3.1 k_p column and k_sh = 1; E_s for stainless; Spangler formula; 1-7 plate coefficient; fatigue shear cut-off 0.457 Delta tau_C. The specification values 0.4552 and 0.6442 for Eq. 6.61/6.62 were replaced by 0.4565 and 0.6418 (gamma_M1 inside n, as the standard requires). No third-party section-property library was available, so section constants are not cross-checked by one. Own assumptions, not norm values: the load-deformation law of the bolts in the instantaneous-centre method (mu, lambda, delta_max) and the estimated effective section of class 4. A pass that uses one is reported as unverified, a fail stays a fail.

### Workspace

The editor and the viewer open in three handcrafted modes, each with its own window tree on desktop, tablet and phone: Members (profile view in the centre, member list and inputs on the left, 3D model, diagrams and checks on the right), Connections (bolt layout in the centre) and Stability (buckling curve chart in the centre, diagrams and checks beside it). The three signature windows are the profile view (outline of the catalogue section with the class of the flange and the web and a catalogue picker), the buckling curve chart (curves a0 to d with the chi point of each axis) and the bolted connection layout (plate, bolts, pitch, gauge, end and edge distance, minima of EN 1993-1-8 Table 3.3 named in words). Each has a table twin and a text alternative. In the editor they edit through the event-sourced command setField (pick a section, buckling length factors 0.5 to 2.0, rows, bolts per row, bolt diameter, and the draggable pitch, gauge, end and edge distance markers); the viewer shows the same windows read-only. The workspaces are declared with the shared Workspace building block and registered for the shell; the language-agnostic fixtures are in the folder 🖐️handcrafted (file 🔣️.json) of the editor and the viewer.

### 3D views

Members extruded from the catalogue section with end supports, lateral restraints, length dimension, clause badge, buckling mode overlay and failure glyphs; bolted and welded joints as end plate, bolt grid, fillet weld and a selectable group; plated panels; silo shells with the Janssen pressure zone; tension components; cold-formed members; piles with pile heads; design-action glyphs; wind on tower legs; wheel loads on crane runways; fire thermal glyph; fatigue groups with labels. Stiffeners, section tapers and weld symbols are not drawn; the cable diameter is a nominal glyph size.

### Diagrams (table twins)

Buckling curves with y and z markers bound to the buckling lengths; lateral-torsional chi_LT and M_b,Rd over the restraint spacing (draggable marker); M-N polygon with demand and utilisation ray; classification stress block; S-N (log-log) with spectrum and damage; fire temperature and k_theta curves.

### Editable handles

Member length, restraint spacing, catalogue section height; bolt pitch, gauge, end and edge distance, row count and per-row count; weld length and throat; panel a, b, t; silo radius, depth, t; pile embedded length. A numeric section drag picks a catalogue section (inserting it when missing).

### Worked examples

Shipped examples: "HEB 240 Compliant Frame" and "Overloaded Steel Frame" (does not comply).

1. Open "HEB 240 Compliant Frame", select the member. Drag the length handle up: the utilisation colour moves toward the warning ramp, the buckling diagram marker moves, and the checks window shows the changed rows only (per-entity re-evaluation).
2. Drag the restraint-spacing handle: the chi_LT diagram marker follows; shorten it to recover capacity.
3. Open "Overloaded Steel Frame": drag the bolt pitch below the Table 3.3 minimum; the spacing check turns red and the chip offers the minimum distance.

Reference values (oracle and standalone tests): Eq. 6.61 = 0.4565 and Eq. 6.62 = 0.6418 for the NA-DE example E06; steel temperature E12 within 3 K of the specification; M_cr by Hermite finite elements agrees with scipy within 0.5 %.

## Deutsch

### Stand

Der Stand der Tests ändert sich mit jedem Lauf und steht nicht hier; sie laufen mit `repo run @semio-tech/norm-en1993-rs:test` (Rust) und `repo run @semio-tech/norm-en1993:test` (TypeScript).

### Was abgedeckt ist

In den Modellnachweisen: Zug, Druck, Biegung um beide Achsen, Querkraft in beiden Richtungen, Torsion (St.-Venant-Anteil), Biegung mit Querkraft und Normalkraft, Klassen 1 bis 4 mit wirksamen Querschnittswerten, Biegeknicken und Biegedrillknicken, Interaktion nach Anhang A und Anhang B, Schubbeulen unausgesteifter Stege, Brand (EN 1993-1-2: Stahltemperatur mit temperaturabhängiger spezifischer Wärme, k_y, chi_fi), Schrauben (Abscheren, Lochleibung, Abstände nach Tabelle 3.3, Interaktion Abscheren-Zug), Schweißnähte (richtungsbezogenes Verfahren), Ermüdung (EN 1993-1-9, S-N mit Abschneidegrenze, Miner), Plattenfelder, Silokonstruktionen (EN 1993-1-6, Anhang D), Pfähle, Zugglieder, kaltgeformte Bauteile, Türme und Kranbahnen (vereinfachte Nachweise). Es wird jede Grenzzustandszeile eines Stabs geprüft, nicht nur die maßgebende.

Ebenfalls in den Modellnachweisen ausgewertet: Rahmen (alpha_cr aus der Eigenwertlösung und unterhalb der Grenze nach Gl. 5.1, also 10 bei elastischer und 15 bei plastischer Berechnung, Nachweise nach Theorie II. Ordnung für jeden Stab), Geschosse (alpha_cr gegen dieselben Grenzen, Schiefstellung, Aussteifung; ohne Rahmenmodell versagt der Nachweis eines Geschosses unterhalb der Grenze, weil die Horizontalmomente nicht automatisch vergrößert werden), Wölbkrafttorsion, M_cr mit seitlichen Halterungen und Drehhalterungen, Bauteilverfahren 6.3.4, parametrische Querschnitte, zusammengesetzte Stäbe, Schweißnahtgruppen, das Komponentenverfahren für Stirnplatten, Fußplatten und Schraubenreihen, Hohlprofilknoten, Fundamentblöcke, Schubverzerrung, Lasteinleitung, ausgesteifte Platten und das Verfahren der reduzierten Spannungen, Knicken der Randsteife und Pfetten (1-3), Interaktion und Abminderung im Brandfall für nichtrostende Stäbe (1-4), Seile mit Durchhang und Ernst-Modul (1-11), Spundwände mit Korrosionsverlust (5) und Rainflow-Zählung. Der Sprödbruchnachweis (1-10 Tabelle 2.1) verwendet die Bemessungstemperatur und die Temperaturverschiebungen des Stabs.

Nur auf Bibliotheksebene, ohne Aufruf im Modell: die Ermüdungsfestigkeitskurve für Schubspannungen und die C_m-Zeilen der Tabelle B.3 für Querbelastung.

Lastkombinationen (EN 1990 Gl. 6.10, außergewöhnlich 6.11b, charakteristisch 6.14b) werden je Nachweis aus den charakteristischen Lastfällen gebildet: Eine entlastende ständige Last erhält gamma_G,inf, eine entlastende veränderliche Last entfällt, jede Quelle ist einmal Leiteinwirkung, Interaktionen nehmen alle Schnittgrößen aus einer Kombination. Der EN-Anhang erlaubt auch das Paar 6.10a/b, das kleinere Schnittgrößen liefert; EN 1993 bleibt dort bei Gl. 6.10 auf der sicheren Seite, während EN 1990 selbst das Paar für Gebäude anbietet. Im Brandfall werden die Schnittgrößen der Tragfähigkeit mit 0,65 vervielfacht, mit Lagerlast mit 0,7.

### Nicht abgedeckt

Andere Schalen als der Zylinder (1-6); Türme, Brücken, Pfähle und Kranbahnen über die vereinfachten Nachweise hinaus (3-1, 3-2, 2, 5, 6). Der Durchbiegungsnachweis geht vom größten charakteristischen Moment und dem angegebenen Momentenverlauf aus (mindestens die 5/48 der Gleichlast); ein Rahmenstab nur mit Bemessungsknotenlasten hat keinen charakteristischen Wert und wird als nicht anwendbar gemeldet. Das Eigengewicht von Bauteilen und Rahmenstäben wird nicht erzeugt und ist als ständige Einwirkung einzugeben. Erdbebenkombinationen (EN 1998) und der Grenzzustand der Lagesicherheit werden nicht nachgewiesen. Eine Fußplatte wird für das eine eingegebene Paar aus N und M nachgewiesen. Die meisten Zellen der Tabelle zur Sprödbruchsicherheit (1-10 Tabelle 2.1) sind nicht übertragen; der Nachweis meldet dann "nicht anwendbar" statt eines Grenzwerts. Die Schwerpunktverschiebung bei Klasse 4 wird nur um die y-Achse angesetzt; um die z-Achse ist sie null. Der NA-DE-Wert k_b ist nicht umgesetzt (die Lochleibung nutzt die EN-Form). lambda_c0 = 0,5 des vereinfachten Biegedrillknicknachweises ist eine Konstante im Code, kein Registerwert.

### Ungeprüfte Werte

Die Tabellenwerte und empfohlenen Werte der Norm kommen aus dem Verzeichnis der Normwerte, einzelne Konstanten von Formeln stehen noch im Programm. Jeder Nachweis nennt die Zeilen, auf denen er beruht. Solange eine davon nicht im Druck bestätigt ist, gilt der Nachweis nie als erfüllt: Er bleibt `unverifiedBasis`. Drei Arten von Zeilen haben keinen Eintrag und bleiben deshalb offen: der Plattenbeiwert k unter Querdruck, die Bemessungsfälle, die nur eingegebene Werte verknüpfen, und die Knicklänge aus dem Nomogramm, das EN 1993-1-1 nicht enthält. Die Deckenfrequenz, die Näherung nach Horne neben einem Eigenwert, die Querschnittsklassen 1 bis 3 und der Geltungsbereich der Dünnschalennachweise sind Angaben ohne Urteil.

Abminderung der Schnittgrößen im Brandfall 0,65 und 0,7 (Quelle noch nicht gefunden); alle Beiwerte aus EN 1990. Tabelle 6.2: warmgefertigte Hohlprofile S420 Linie a, a0 ab 460 MPa; M_N,Rd-Exponent bei Rundrohren 1,7; Zeilen C_m in Tabelle B.3 für Querbelastung; Faktoren in Anhang A wie übertragen; k_c-Werte 0,94/0,86; Spalte k_p in Tabelle 3.1 der EN 1993-1-2 und k_sh = 1; E_s für nichtrostenden Stahl; Spangler-Formel; Plattenbeiwert aus 1-7; Schub-Abschneidegrenze bei Ermüdung 0,457 Delta tau_C. Die Spezifikationswerte 0,4552 und 0,6442 für Gl. 6.61/6.62 wurden durch 0,4565 und 0,6418 ersetzt (gamma_M1 in n, wie die Norm es verlangt). Eine Bibliothek Dritter für Querschnittswerte stand nicht zur Verfügung; Querschnittskonstanten sind daher nicht damit gegengeprüft. Eigene Annahmen, keine Normwerte: das Last-Verformungs-Gesetz der Schrauben im Verfahren des Momentanpols (mu, lambda, delta_max) und der geschätzte wirksame Querschnitt der Klasse 4. Ein erfüllter Nachweis damit gilt als ungeprüft, ein nicht erfüllter bleibt nicht erfüllt.

### Arbeitsbereich

Editor und Viewer öffnen in drei handgefertigten Modi, jeder mit eigenem Fensterbaum für Desktop, Tablet und Telefon: Bauteile (Profilansicht in der Mitte, Bauteilliste und Eingaben links, 3D-Modell, Diagramme und Nachweise rechts), Anschlüsse (Schraubenbild in der Mitte) und Stabilität (Knicklinien-Diagramm in der Mitte, Diagramme und Nachweise daneben). Die drei Leitfenster sind die Profilansicht (Umriss des Katalogprofils mit der Klasse von Flansch und Steg und einer Katalogauswahl), das Knicklinien-Diagramm (Linien a0 bis d mit dem Chi-Punkt je Achse) und das Schraubenbild des Anschlusses (Blech, Schrauben, Loch-, Reihen-, End- und Randabstand, Mindestwerte nach EN 1993-1-8 Tabelle 3.3 in Worten benannt). Jedes hat einen Tabellenzwilling und eine Textalternative. Im Editor ändern sie über den ereignisbasierten Befehl setField (Profil wählen, Knicklängenbeiwerte 0,5 bis 2,0, Reihen, Schrauben je Reihe, Schraubendurchmesser und die ziehbaren Marker für Loch-, Reihen-, End- und Randabstand); der Viewer zeigt dieselben Fenster schreibgeschützt. Die Arbeitsbereiche sind mit dem gemeinsamen Baustein Workspace deklariert und für die Shell registriert; die sprachunabhängigen Fixtures liegen im Ordner 🖐️handcrafted (Datei 🔣️.json) von Editor und Viewer.

### 3D-Ansichten

Stäbe aus dem Katalogprofil mit Endlagern, seitlichen Halterungen, Längenmaß, Abschnittsplakette, Knickfigur und Versagenssymbolen; geschraubte und geschweißte Anschlüsse als Stirnplatte, Schraubenfeld, Kehlnaht und wählbare Gruppe; Plattenfelder; Silokonstruktionen mit Janssen-Druckzone; Zugglieder; kaltgeformte Bauteile; Pfähle mit Pfahlköpfen; Bemessungslastsymbole; Wind auf Turmstielen; Raddrücke auf Kranbahnen; Brandsymbol; Ermüdungsgruppen mit Beschriftung. Steifen, Profilvoute und Schweißsymbole werden nicht gezeichnet; der Seildurchmesser ist eine nominelle Symbolgröße.

### Diagramme (Tabellenzwillinge)

Knicklinien mit y- und z-Markern, gebunden an die Knicklängen; Biegedrillknicken chi_LT und M_b,Rd über dem Abstand der Halterungen (ziehbarer Marker); M-N-Polygon mit Beanspruchung und Ausnutzungsstrahl; Klassifizierungs-Spannungsblock; S-N (doppeltlogarithmisch) mit Kollektiv und Schädigung; Brandtemperatur- und k_theta-Kurven.

### Editierbare Griffe

Stablänge, Halterungsabstand, Profilhöhe aus dem Katalog; Schraubenabstand in Kraftrichtung und quer dazu, End- und Randabstand, Reihenzahl und Zahl je Reihe; Nahtlänge und Kehlnahtdicke; Plattenfeld a, b, t; Silo-Radius, -Tiefe, t; Einbindelänge des Pfahls. Ein numerischer Zug am Profil wählt ein Katalogprofil (und fügt es bei Bedarf ein).

### Durchgerechnete Beispiele

Mitgelieferte Beispiele: "HEB 240 konformer Rahmen" und "Überlasteter Stahlrahmen" (erfüllt die Nachweise nicht).

1. "HEB 240 konformer Rahmen" öffnen, den Stab wählen. Den Längengriff nach oben ziehen: Die Ausnutzungsfarbe wandert zur Warnskala, der Marker im Knickdiagramm verschiebt sich, das Nachweisfenster zeigt nur die geänderten Zeilen (Neuauswertung je Objekt).
2. Den Halterungsabstand ziehen: Der Marker im chi_LT-Diagramm folgt; verkürzen stellt Tragfähigkeit wieder her.
3. "Überlasteter Stahlrahmen" öffnen: Den Schraubenabstand unter das Minimum der Tabelle 3.3 ziehen; der Abstandsnachweis wird rot, der Vorschlag nennt das Mindestmaß.

Referenzwerte (Orakel und eigenständige Tests): Gl. 6.61 = 0,4565 und Gl. 6.62 = 0,6418 für das NA-DE-Beispiel E06; Stahltemperatur E12 innerhalb 3 K der Spezifikation; M_cr mit Hermite-Finiten-Elementen stimmt mit scipy auf 0,5 % überein.
