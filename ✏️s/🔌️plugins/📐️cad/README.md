---
name: cad
kind: user
---

# CAD

## English

The CAD editor models 3D objects: curves, surfaces, solids and building parts. Four windows show the model, Shape, Building, Energy and Structure, and each has its own tools. The Actions panel lists the tools and commands by group: Draw, Edit, Transform, Measure, View and More. The lists with their shortcuts are at the end of this page.

Shortcuts use `mod` for Ctrl on Windows and Linux and ⌘ on macOS, and `alt` for Alt or Option.

### Starting and finishing a tool

Pick a tool in the Actions panel or press its shortcut. Ten tools have one, `Shift` with a letter: Line (L), Polyline (P), Circle (C), Arc (A), Plane (E), Box (B), Place Wall (W), Place Slab (S), Place Column (O) and Place Beam (M). While a tool runs, its prompt says what to do next, for example "Click or drag from the first corner".

Press Enter to finish a step that takes several picks or a selection, and to apply a typed value. Press Escape to abort the running tool. A right click without a drag takes the tool's right-button option, else steps back, else aborts the tool.

### Typing values

While a tool runs, a number you type goes to its value row, for example "Typed distance", "Typed angle", "Typed radius" or "Typed factor". Enter applies it; a value held in the row is applied by a click or by Enter. Some prompts name a letter that switches the input, such as H for a height or N for a number of sides.

### Snaps, grid and Shift

Object Snap sets which points the pointer snaps to: Endpoint, Intersection, Midpoint, Centre, Quadrant, Perpendicular, Tangent, Edge, Nearest on curve and Grid. Grid Step sets the grid to 0.1, 0.25, 0.5, 1 or 5 m. Each of the four windows has an Object snaps group where snapping can be turned off. Shift constrains the input that the prompt names; for Box it makes the base a square. Quadrant, Tangent and Nearest on curve apply to curves only.

### Undo

`Ctrl`/`⌘`+`Z` undoes the last edit and `Ctrl`/`⌘`+`Shift`+`Z` brings it back. While a tool runs, undo steps the tool back. Copy, cut and paste use `Ctrl`/`⌘`+`C`, `X` and `V`.

### Layers, colours and materials

Every object is on a layer or on none. Add, rename, reorder or delete layers, and set a layer's colour or material, with the layer commands and the Inspection panel. The Layers section of the artifact panel hides, locks or moves the selection to a layer. A hidden layer hides its objects and snapping skips them; a locked layer blocks picking and the gumball for them. An object's colour is the first of: its own colour, its own material, its layer's colour, its layer's material, the colour of its type. Seven material presets are available. Deleting a layer leaves its objects unassigned, and undo restores the assignment.

### Annotations

The Annotate tools add linear, aligned and angular dimensions, radius dimensions and notes to the document. A dimension anchored to an object follows it when the object is moved, turned, scaled or resized. Click an annotation to select it, drag to move its dimension line or note text, and press Delete or Backspace to delete it. Edit the text and offset in the Inspection panel. A Radius Dimension takes a centre and a rim point, or a typed radius. An Angle Dimension can be selected but not moved.

### Construction planes

The ground plane (XY), front plane (XZ) and side plane (YZ) are built in. Plane from Three Points and Plane from Face add named planes, and a tool that makes a plane makes it active. Switch the active plane with the plane buttons in the window, the artifact panel or Set Construction Plane; `mod+alt+p` moves to the next plane. Typed coordinates and the drawn grid follow the active plane.

Choose **Look at Construction Plane** from the View menu or command palette, or press `mod+alt+shift+8`, to face the active plane straight on. The view looks from the plane's positive normal with its Y axis up.

### Display modes, section and pick filter

Display Mode offers Shaded, Shaded with Edges, Wireframe and X-ray. Section Plane places a section along X, Y or Z at a position you enter, switches it on or off, flips its side and moves it forward or back. Pick Filter limits picking to everything, objects, faces, edges or vertices; `mod+alt+shift+p` cycles through the filters.

### Import and export

Import CAD File adds the content of a file to the open document. Export Model writes the whole model and Export Selected writes the selection. Export shows progress and can be cancelled. Exports to formats that drop data show a loss notice. The table below lists what each format keeps and loses. Models over 16 MiB of base64 are refused for SVG. PDF is not available: export SVG and print it.

| Format | Import | Export | Keeps | Loses |
|---|---|---|---|---|
| STEP (`.step`, `.stp`) | yes | exact solids, in metres | colours as styled items, layer names | object names |
| IFC (`.ifc`) | yes | IFC4, triangles at tolerance 0.1 | one product per solid, layer name, colour | exact geometry, object names |
| glTF (`.gltf`), GLB (`.glb`) | yes, node transforms applied | triangles at tolerance 0.1 | one material per colour, layer names | object names |
| OBJ (`.obj`) | yes, one object per `o` or `g` part | triangles at tolerance 0.1 | geometry | materials; metres assumed (no unit in file) |
| STL (`.stl`) | yes, one object | triangles at tolerance 0.1 | geometry | colours; metres assumed |
| PLY (`.ply`) | yes, one object | triangles at tolerance 0.1 | geometry | vertex colours; metres assumed |
| DXF (`.dxf`) | yes, one object per layer | triangles at tolerance 0.1 | geometry | layer colours; metres assumed |
| DWG (`.dwg`) | yes, one object per layer | triangles at tolerance 0.1 | geometry | layer colours; metres assumed |
| JSON (`.json`) | yes | exact | model space | nothing known |
| PNG (`.png`) | no | picture of the view | the picture | the model |
| SVG (`.svg`) | no | line drawing of the view, visible and hidden lines | the drawing | the model |

STEP import reads each solid as one object and keeps the names, colours and layers of the file. Over 512 parts, a file loads as one object.

### Examples

The example picker opens ready-made documents. The house example comes first.

### Extensions

Four extensions add to the CAD plugin. None adds commands or artifact kinds.

- **CAD AEC Building**: a STEP import profile for building parts, plus a mutation and an inference for CAD documents.
- **CAD AEC Building Structure**: structure computers, transforms and STEP import.
- **CAD AEC Building Energy**: energy computers and STEP import.
- **CAD Spatial Shape**: computers for shape statistics and properties.

### Known limits

- The native (wgpu) viewport has no edge, face or vertex picking. It picks whole objects only.
- There is no PDF export.
- Surface Extend is missing.
- Changes to nested geometry made by moving through the version history (time travel) do not reach other users yet.
- Import names its current stage and can be cancelled between the parts of a file, but shows no percentage; a file with a single part is one step.
- Angle dimensions cannot be moved.

## Deutsch

Der CAD-Editor modelliert 3D-Objekte: Kurven, Flächen, Körper und Gebäudeteile. Vier Fenster zeigen das Modell, Form, Gebäude, Energie und Tragwerk, und jedes hat eigene Werkzeuge. Das Aktionen-Panel listet Werkzeuge und Befehle nach Gruppen: Zeichnen, Bearbeiten, Transformieren, Messen, Ansicht und Weiteres. Die Listen mit den Tastenkürzeln stehen am Ende dieser Seite.

Tastenkürzel verwenden `mod` für Strg unter Windows und Linux sowie ⌘ unter macOS, und `alt` für Alt beziehungsweise Option.

### Werkzeug starten und beenden

Ein Werkzeug im Aktionen-Panel wählen oder sein Tastenkürzel drücken. Zehn Werkzeuge haben eines: Umschalt mit einem Buchstaben, Linie (L), Polylinie (P), Kreis (C), Bogen (A), Ebene (E), Quader (B), Wand (W), Platte (S), Stütze (O) und Träger (M). Während ein Werkzeug läuft, sagt der Hinweis, was als Nächstes zu tun ist, zum Beispiel „Ab der ersten Ecke klicken oder ziehen“.

Enter beendet einen Schritt, der mehrere Punkte oder eine Auswahl verlangt, und übernimmt einen eingegebenen Wert. Escape bricht das laufende Werkzeug ab. Ein Rechtsklick ohne Ziehen wählt die Rechtsklick-Option des Werkzeugs, sonst geht er einen Schritt zurück, sonst bricht er das Werkzeug ab.

### Werte eingeben

Während ein Werkzeug läuft, geht eine eingetippte Zahl in dessen Wertzeile, zum Beispiel „Eingegebene Distanz“, „Eingegebener Winkel“, „Eingegebener Radius“ oder „Eingegebener Faktor“. Enter übernimmt sie; ein in der Zeile gehaltener Wert wird durch einen Klick oder Enter übernommen. Manche Hinweise nennen einen Buchstaben, der die Eingabe umschaltet, etwa H für eine Höhe oder N für eine Anzahl von Seiten.

### Fang, Raster und Umschalt

Objektfang legt fest, an welchen Punkten der Zeiger einrastet: Endpunkt, Schnittpunkt, Mittelpunkt, Zentrum, Quadrant, Lotpunkt, Tangentenpunkt, Kante, Nächster Kurvenpunkt und Raster. Rasterweite stellt das Raster auf 0,1, 0,25, 0,5, 1 oder 5 m. Jedes der vier Fenster hat eine Gruppe „Objektfang“, in der sich der Fang abschalten lässt. Umschalt beschränkt die Eingabe, die der Hinweis nennt; beim Quader macht sie die Grundfläche zum Quadrat. Quadrant, Tangentenpunkt und Nächster Kurvenpunkt gelten nur für Kurven.

### Rückgängig

`Strg`/`⌘`+`Z` macht die letzte Änderung rückgängig, `Strg`/`⌘`+`Umschalt`+`Z` stellt sie wieder her. Während ein Werkzeug läuft, geht Rückgängig im Werkzeug einen Schritt zurück. Kopieren, Ausschneiden und Einfügen liegen auf `Strg`/`⌘`+`C`, `X` und `V`.

### Ebenen, Farben und Materialien

Jedes Objekt liegt auf einer Ebene oder auf keiner. Ebenen werden mit den Ebenen-Befehlen und im Inspektor hinzugefügt, umbenannt, umsortiert, gelöscht; Farbe und Material einer Ebene legt man dort ebenfalls fest. Der Abschnitt „Ebenen“ im Artefakt-Panel blendet Ebenen aus, sperrt sie oder verschiebt die Auswahl auf eine Ebene. Eine ausgeblendete Ebene blendet ihre Objekte aus, und der Fang überspringt sie; eine gesperrte Ebene sperrt Auswahl und Gizmo für ihre Objekte. Die Farbe eines Objekts ist die erste vorhandene aus: eigene Farbe, eigenes Material, Farbe der Ebene, Material der Ebene, Farbe seines Typs. Sieben Materialvoreinstellungen stehen zur Verfügung. Beim Löschen einer Ebene bleiben ihre Objekte ohne Ebene; Rückgängig stellt die Zuordnung wieder her.

### Bemaßungen und Notizen

Die Werkzeuge der Gruppe Messen fügen lineare, ausgerichtete und Winkelbemaßungen, Radiusbemaßungen und Notizen zum Dokument hinzu. Eine Bemaßung, die an einem Objekt hängt, folgt ihm beim Verschieben, Drehen, Skalieren und Ändern der Größe. Ein Klick wählt eine Bemaßung aus, Ziehen verschiebt Maßlinie oder Notiztext, Entf oder Rücktaste löscht sie. Text und Versatz ändert man im Inspektor. Eine Radiusbemaßung nimmt einen Mittelpunkt und einen Randpunkt oder einen eingegebenen Radius. Eine Winkelbemaßung lässt sich auswählen, aber nicht verschieben.

### Konstruktionsebenen

Grundebene (XY), Frontebene (XZ) und Seitenebene (YZ) sind eingebaut. Ebene aus drei Punkten und Ebene aus einer Fläche fügen benannte Ebenen hinzu; ein Werkzeug, das eine Ebene erzeugt, macht sie aktiv. Die aktive Ebene wechselt man über die Ebenen-Schaltflächen im Fenster, das Artefakt-Panel oder Konstruktionsebene wählen; `mod+alt+p` schaltet zur nächsten Ebene. Eingegebene Koordinaten und das Raster folgen der aktiven Ebene.

**Auf Konstruktionsebene blicken** im Menü Ansicht, in der Befehlspalette oder über `mod+alt+shift+8` richtet die Ansicht senkrecht zur aktiven Ebene aus. Die Kamera steht auf der Seite der positiven Ebenennormalen, die Y-Achse zeigt nach oben.

### Darstellung, Schnitt und Auswahlfilter

Darstellung bietet Schattiert, Schattiert mit Kanten, Drahtgitter und Röntgen. Schnittebene setzt einen Schnitt entlang X, Y oder Z an einer eingegebenen Position, schaltet ihn ein oder aus, wechselt die Schnittseite und schiebt ihn vor oder zurück. Der Auswahlfilter begrenzt die Auswahl auf alles, Objekte, Flächen, Kanten oder Eckpunkte; `mod+alt+shift+p` wechselt durch die Filter.

### Import und Export

CAD-Datei importieren fügt den Inhalt einer Datei dem geöffneten Dokument hinzu. Modell exportieren schreibt das ganze Modell, Auswahl exportieren nur die Auswahl. Der Export zeigt Fortschritt und lässt sich abbrechen. Jeder Export zeigt einen Hinweis auf Verluste, der nennt, was das Format weglässt. Die Tabelle zeigt, was jedes Format erhält und verliert. SVG-Modelle über 16 MiB Base64 werden abgelehnt. PDF ist nicht verfügbar: SVG exportieren und drucken.

| Format | Import | Export | Erhalten | Verloren |
|---|---|---|---|---|
| STEP (`.step`, `.stp`) | ja | exakte Körper, in Metern | Farben als Styled Items, Ebenennamen | Objektnamen |
| IFC (`.ifc`) | ja, IFC 2x3 und IFC4 | IFC4, Dreiecke mit Toleranz 0,1 | ein Produkt je Körper, Name, Ebene, Farbe | exakte Kurven, einzelne Teile eines Körpers |
| glTF (`.gltf`), GLB (`.glb`) | ja, Knotentransformationen angewendet | Dreiecke mit Toleranz 0,1 | ein Material je Farbe, Ebenennamen | Objektnamen |
| OBJ (`.obj`) | ja, ein Objekt je `o`- oder `g`-Teil | Dreiecke mit Toleranz 0,1 | Geometrie | Materialien; Meter angenommen (keine Einheit in der Datei) |
| STL (`.stl`) | ja, ein Objekt | Dreiecke mit Toleranz 0,1 | Geometrie | Farben; Meter angenommen |
| PLY (`.ply`) | ja, ein Objekt | Dreiecke mit Toleranz 0,1 | Geometrie | Eckpunktfarben; Meter angenommen |
| DXF (`.dxf`) | ja, ein Objekt je Ebene | Dreiecke mit Toleranz 0,1 | Geometrie | Ebenenfarben; Meter angenommen |
| DWG (`.dwg`) | ja, ein Objekt je Ebene | Dreiecke mit Toleranz 0,1 | Geometrie | Ebenenfarben; Meter angenommen |
| JSON (`.json`) | ja, Modellraum | exakt, Modellraum | das ganze Dokument | nichts |
| PNG (`.png`) | nein | Bild der Ansicht | das Bild | das Modell |
| SVG (`.svg`) | nein | Strichzeichnung der Ansicht, sichtbare und verdeckte Linien | die Zeichnung | das Modell |

Der STEP-Import liest jeden Körper als ein Objekt und behält Namen, Farben und Ebenen der Datei. Über 512 Teile lädt eine Datei als ein Objekt.

### Beispiele

Die Beispielauswahl öffnet fertige Dokumente. Das Hausbeispiel steht vorn.

### Erweiterungen

Vier Erweiterungen ergänzen das CAD-Plugin. Keine fügt Befehle oder Artefaktarten hinzu.

- **CAD AEC Gebäude**: ein STEP-Importprofil für Gebäudeteile sowie eine Mutation und eine Inferenz für CAD-Dokumente.
- **CAD AEC Gebäudetragwerk**: Tragwerksberechnungen, Transformationen und STEP-Import.
- **CAD AEC Gebäudeenergie**: Energieberechnungen und STEP-Import.
- **CAD Raumform**: Berechnungen für Formstatistik und Eigenschaften.

### Bekannte Grenzen

- Das native Ansichtsfenster (wgpu) kann keine Kanten, Flächen oder Eckpunkte wählen. Es wählt nur ganze Objekte.
- Es gibt keinen PDF-Export.
- Flächen verlängern fehlt.
- Änderungen an verschachtelter Geometrie durch Bewegen im Versionsverlauf (Zeitreise) erreichen andere Nutzer noch nicht.
- Der Import nennt seinen Schritt und lässt sich zwischen den Teilen einer Datei abbrechen, zeigt aber keinen Prozentwert; eine Datei mit nur einem Teil ist ein einziger Schritt.
- Winkelbemaßungen lassen sich nicht verschieben.

## Tools and commands / Werkzeuge und Befehle

Tools are grouped as the Actions panel groups them. Commands are those of the Actions panel and the manifest; a dash means that CAD declares no shortcut of its own.

### Draw / Zeichnen

| Tool | Werkzeug | Shortcut |
|---|---|---|
| Arc | Bogen | `shift+a` |
| Circle | Kreis | `shift+c` |
| Construct Curve | Kurve konstruieren | — |
| Control Point Curve | Kontrollpunktkurve | — |
| Ellipse | Ellipse | — |
| Helix | Schraubenlinie | — |
| Interpolated Curve | Interpolierte Kurve | — |
| Line | Linie | `shift+l` |
| Polyline | Polylinie | `shift+p` |
| Rectangle | Rechteck | — |
| Rectangle by 3 Points | Rechteck aus 3 Punkten | — |
| Rectangle from Centre | Rechteck aus der Mitte | — |
| Regular Polygon | Regelmäßiges Vieleck | — |
| Slot | Langloch | — |
| Construct Surface | Fläche konstruieren | — |
| Extrude Curve | Kurve extrudieren | — |
| Loft | Loft | — |
| Network Surface | Netzfläche | — |
| Planar Surface | Ebene Fläche | — |
| Plane | Ebene | `shift+e` |
| Sweep (1 Rail) | Sweep (1 Schiene) | — |
| Sweep (2 Rails) | Sweep (2 Schienen) | — |
| Box | Quader | `shift+b` |
| Cone | Kegel | — |
| Cylinder | Zylinder | — |
| Pipe | Rohr | — |
| Prism | Prisma | — |
| Pyramid | Pyramide | — |
| Revolve | Rotationskörper | — |
| Sphere | Kugel | — |
| Torus | Torus | — |
| Tube | Hohlzylinder | — |
| Construct Base Plate | Bodenplatte konstruieren | — |
| Construct External Wall | Außenwand konstruieren | — |
| Construct Hull | Hülle konstruieren | — |
| Construct Line Element | Linienelement konstruieren | — |
| Construct One-Way Reinforced Concrete Slab | Einachsig gespannte Stahlbetonplatte konstruieren | — |
| Construct Reinforced Concrete Column | Stahlbetonstütze konstruieren | — |
| Construct Reinforced Concrete External Wall | Stahlbeton-Außenwand konstruieren | — |
| Construct Reinforced Concrete Internal Wall | Stahlbeton-Innenwand konstruieren | — |
| Construct Roof | Dach konstruieren | — |
| Construct Solid Element | Volumenelement konstruieren | — |
| Construct Surface Element | Flächenelement konstruieren | — |
| Construct Windows | Fenster konstruieren | — |
| Place Beam | Träger platzieren | `shift+m` |
| Place Ceiling | Decke platzieren | — |
| Place Column | Stütze platzieren | `shift+o` |
| Place Concrete Wall | Betonwand platzieren | — |
| Place Door | Tür platzieren | — |
| Place Foundation | Fundament platzieren | — |
| Place Mushroom Column | Pilzstütze platzieren | — |
| Place Railing | Geländer platzieren | — |
| Place Roof | Dach platzieren | — |
| Place Slab | Platte platzieren | `shift+s` |
| Place Stair | Treppe platzieren | — |
| Place Wall | Wand platzieren | `shift+w` |
| Place Window | Fenster platzieren | — |

### Edit / Bearbeiten

| Tool | Werkzeug | Shortcut |
|---|---|---|
| Offset Curve | Kurve versetzen | — |
| Trim Surface | Fläche trimmen | — |
| Boolean Difference | Boolesche Differenz | — |
| Boolean Intersection | Boolesche Schnittmenge | — |
| Boolean Union | Boolesche Vereinigung | — |
| Draft | Entformungsschräge | — |
| Offset Solid | Körper versetzen | — |
| Shell | Aushöhlen | — |
| Chamfer | Fase | — |
| Explode | Zerlegen | — |
| Extrude Wire | Drahtkurve extrudieren | — |
| Fillet | Verrundung | — |
| Join | Verbinden | — |
| Offset Surface | Fläche versetzen | — |
| Split | Teilen | — |
| Trim | Stutzen | — |

### Transform / Transformieren

| Tool | Werkzeug | Shortcut |
|---|---|---|
| Copy | Kopieren | — |
| Grid Array | Rasteranordnung | — |
| Linear Array | Lineare Anordnung | — |
| Mirror | Spiegeln | — |
| Move | Verschieben | — |
| Polar Array | Polare Anordnung | — |
| Rotate | Drehen | — |
| Scale in 1D | 1D-Skalierung | — |
| Scale in 3D | 3D-Skalierung | — |

### Measure / Messen

| Tool | Werkzeug | Shortcut |
|---|---|---|
| Aligned Dimension | Ausgerichtete Bemaßung | — |
| Angle | Winkel | — |
| Angle Dimension | Winkelbemaßung | — |
| Area | Fläche | — |
| Distance | Abstand | — |
| Linear Dimension | Lineare Bemaßung | — |
| Note | Notiz | — |
| Radius Dimension | Radiusbemaßung | — |
| Volume | Volumen | — |

### More / Weiteres

| Tool | Werkzeug | Shortcut |
|---|---|---|
| Create Anchor | Anker erstellen | — |
| Plane from Face | Ebene aus einer Fläche | — |
| Plane from Three Points | Ebene aus drei Punkten | — |


#### Commands / Befehle

##### Edit / Bearbeiten

| Command | Befehl | Shortcut |
|---|---|---|
| Duplicate | Duplizieren | — |
| Delete | Löschen | — |
| Copy | Kopieren | — |
| Cut | Ausschneiden | — |
| Paste | Einfügen | — |
| Hide Selected | Auswahl ausblenden | `mod+alt+n` |
| Hide Others | Andere ausblenden | `mod+alt+shift+n` |
| Show All | Alle einblenden | `mod+alt+a` |
| Lock Selected | Auswahl sperren | `mod+alt+z` |
| Unlock Selected | Auswahl entsperren | `mod+alt+shift+g` |
| Unlock All | Alle entsperren | `mod+alt+shift+a` |

##### View / Ansicht

| Command | Befehl | Shortcut |
|---|---|---|
| Top View | Draufsicht | `mod+alt+shift+1` |
| Bottom View | Untersicht | `mod+alt+shift+2` |
| Front View | Vorderansicht | `mod+alt+shift+3` |
| Back View | Rückansicht | `mod+alt+shift+4` |
| Left View | Ansicht von links | `mod+alt+shift+5` |
| Right View | Ansicht von rechts | `mod+alt+shift+6` |
| Isometric View | Isometrie | `mod+alt+shift+7` |
| Look at Construction Plane | Auf Konstruktionsebene blicken | `mod+alt+shift+8` |
| Zoom to All | Alles einpassen | `mod+alt+shift+0` |
| Zoom to Selection | Auswahl einpassen | `mod+alt+shift+9` |
| Shaded | Schattiert | `mod+alt+s` |
| Shaded with Edges | Schattiert mit Kanten | `mod+alt+g` |
| Wireframe | Drahtgitter | `mod+alt+shift+v` |
| X-ray | Röntgen | `mod+alt+x` |
| Isolate | Isolieren | `mod+alt+o` |
| End Isolation | Isolieren beenden | `mod+alt+shift+o` |
| Section on or off | Schnitt ein oder aus | `mod+alt+y` |
| Flip section side | Schnittseite wechseln | `mod+alt+shift+y` |
| Move section forward | Schnitt vorwärts schieben | `mod+alt+shift+x` |
| Move section back | Schnitt zurück schieben | `mod+alt+shift+z` |
| Pick Filter (next filter) | Auswahlfilter (nächster Filter) | `mod+alt+shift+p` |
| Set Construction Plane (next plane) | Konstruktionsebene wählen (nächste Ebene) | `mod+alt+p` |
| Object Snap | Objektfang | — |
| Grid Step | Rasterweite | — |
| Sun | Sonne | — |

##### More / Weiteres

| Command | Befehl | Shortcut |
|---|---|---|
| Import CAD File | CAD-Datei importieren | — |
| Export Model | Modell exportieren | — |
| Export Selected | Auswahl exportieren | — |
