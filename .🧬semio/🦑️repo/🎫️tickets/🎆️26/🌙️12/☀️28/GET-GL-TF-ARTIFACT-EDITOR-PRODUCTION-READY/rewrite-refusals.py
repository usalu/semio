"""Rewrites the glTF refusal table: every notice says what is wrong and what to do, in English and German."""
import re, sys

PATH = sys.argv[1]
AGAIN_EN, AGAIN_DE = "Open the files again.", "Öffnen Sie die Dateien erneut."

def pair(en, de, todo_en, todo_de):
    return (f"{en} {todo_en}", f"{de} {todo_de}")

SELECT_NODE = ("Select a node in the outliner and try again.", "Wählen Sie einen Knoten in der Gliederung und versuchen Sie es erneut.")
ENTER = ("Enter it in the inspector and try again.", "Geben Sie den Wert im Inspektor ein und versuchen Sie es erneut.")
CHOOSE = ("Choose one of the offered values.", "Wählen Sie einen der angebotenen Werte.")
REFRESH = ("Select the entry again in the outliner.", "Wählen Sie das Element in der Gliederung erneut aus.")

NOTICES = {
    "a #rrggbb colour is required": pair("The colour is not in the form #rrggbb.", "Die Farbe hat nicht die Form #rrggbb.", "Enter six hexadecimal digits after #.", "Geben Sie nach # sechs Hexadezimalziffern ein."),
    "a camera pose is required": pair("The camera position is missing.", "Die Kameralage fehlt.", "Move the view and try again.", "Bewegen Sie die Ansicht und versuchen Sie es erneut."),
    "a code is required": pair("The code is missing.", "Der Code fehlt.", *ENTER),
    "a field is required": pair("No field is named.", "Es ist kein Feld angegeben.", *ENTER),
    "a file is required": pair("{file} arrived without content.", "{file} kam ohne Inhalt an.", "Choose the file again.", "Wählen Sie die Datei erneut."),
    "a material id is required": pair("No material is chosen.", "Es ist kein Material gewählt.", "Select a material and try again.", "Wählen Sie ein Material und versuchen Sie es erneut."),
    "a material is required": pair("No material is chosen.", "Es ist kein Material gewählt.", "Select a material and try again.", "Wählen Sie ein Material und versuchen Sie es erneut."),
    "a node id is required": pair("No node is chosen.", "Es ist kein Knoten gewählt.", *SELECT_NODE),
    "a node index past u32": pair("The node number is too large.", "Die Knotennummer ist zu groß.", *REFRESH),
    "a number is required": pair("The value is not a number.", "Der Wert ist keine Zahl.", "Enter a number such as 1.5.", "Geben Sie eine Zahl wie 1,5 ein."),
    "a number of zero or more is required": pair("The value is negative or not a number.", "Der Wert ist negativ oder keine Zahl.", "Enter a number of zero or more.", "Geben Sie eine Zahl ab null ein."),
    "a picture is required": pair("No picture arrived.", "Es kam kein Bild an.", "Choose a PNG, JPEG or WebP picture.", "Wählen Sie ein PNG-, JPEG- oder WebP-Bild."),
    "a positive number is required": pair("The value is not a positive number.", "Der Wert ist keine positive Zahl.", "Enter a number above zero.", "Geben Sie eine Zahl über null ein."),
    "a row is required": pair("No row is chosen.", "Es ist keine Zeile gewählt.", "Choose a row and try again.", "Wählen Sie eine Zeile und versuchen Sie es erneut."),
    "a target is required": pair("The target is missing.", "Das Ziel fehlt.", "Choose a target and try again.", "Wählen Sie ein Ziel und versuchen Sie es erneut."),
    "an id is required": pair("Nothing is selected.", "Es ist nichts ausgewählt.", "Select exactly one entry and try again.", "Wählen Sie genau ein Element und versuchen Sie es erneut."),
    "the animation does not exist": pair("The animation no longer exists.", "Die Animation existiert nicht mehr.", *REFRESH),
    "the camera does not exist": pair("The camera no longer exists.", "Die Kamera existiert nicht mehr.", *REFRESH),
    "the channel does not exist": pair("The channel no longer exists.", "Der Kanal existiert nicht mehr.", *REFRESH),
    "the file is not valid base64": pair("{file} arrived damaged and cannot be read.", "{file} kam beschädigt an und ist nicht lesbar.", "Choose the file again.", "Wählen Sie die Datei erneut."),
    "the files are too large": pair("{file} brings the chosen files above 256 MiB.", "Mit {file} überschreiten die gewählten Dateien 256 MiB.", "Choose fewer or smaller files.", "Wählen Sie weniger oder kleinere Dateien."),
    "the file cannot be written": pair("{file} cannot be written: {reason}", "{file} kann nicht geschrieben werden: {reason}", "Correct the errors in the findings panel and save again.", "Beheben Sie die Fehler im Befundbereich und speichern Sie erneut."),
    "the light does not exist": pair("The light no longer exists.", "Das Licht existiert nicht mehr.", *REFRESH),
    "the node does not exist": pair("The node no longer exists.", "Der Knoten existiert nicht mehr.", *SELECT_NODE),
    "the number names no entry": pair("No entry has this number.", "Zu dieser Nummer gibt es keinen Eintrag.", "Enter the number of an entry in the outliner.", "Geben Sie die Nummer eines Eintrags aus der Gliederung ein."),
    "the number names no texture": pair("No texture has this number.", "Zu dieser Nummer gibt es keine Textur.", "Enter the number of a texture in the outliner.", "Geben Sie die Nummer einer Textur aus der Gliederung ein."),
    "the sampler does not exist": pair("The sampler no longer exists.", "Der Sampler existiert nicht mehr.", *REFRESH),
    "the texture does not exist": pair("The texture no longer exists.", "Die Textur existiert nicht mehr.", *REFRESH),
    "this entity cannot be renamed yet": pair("This entry cannot be renamed.", "Dieses Element kann nicht umbenannt werden.", "Select a node, mesh or scene.", "Wählen Sie einen Knoten, ein Netz oder eine Szene."),
    "this entity has no editable fields": pair("This entry has no editable fields.", "Dieses Element hat keine änderbaren Felder.", "Select another entry.", "Wählen Sie ein anderes Element."),
    "unknown alpha mode": pair("The alpha mode is unknown.", "Der Alphamodus ist unbekannt.", *CHOOSE),
    "unknown animation field": pair("The animation field is unknown.", "Das Animationsfeld ist unbekannt.", *CHOOSE),
    "unknown asset field": pair("The file information field is unknown.", "Das Dateifeld ist unbekannt.", *CHOOSE),
    "unknown axis": pair("The axis is unknown.", "Die Achse ist unbekannt.", "Choose x, y or z.", "Wählen Sie x, y oder z."),
    "unknown camera field": pair("The camera field is unknown.", "Das Kamerafeld ist unbekannt.", *CHOOSE),
    "unknown command": pair("This command is not available here.", "Dieser Befehl ist hier nicht verfügbar.", "Reload the editor and try again.", "Laden Sie den Editor neu und versuchen Sie es erneut."),
    "unknown interpolation": pair("The interpolation is unknown.", "Die Interpolation ist unbekannt.", *CHOOSE),
    "unknown light field": pair("The light field is unknown.", "Das Lichtfeld ist unbekannt.", *CHOOSE),
    "unknown light kind": pair("The light kind is unknown.", "Die Lichtart ist unbekannt.", *CHOOSE),
    "unknown material field": pair("The material field is unknown.", "Das Materialfeld ist unbekannt.", *CHOOSE),
    "unknown sampler field": pair("The sampler field is unknown.", "Das Samplerfeld ist unbekannt.", *CHOOSE),
    "unknown shape": pair("The shape is unknown.", "Die Form ist unbekannt.", *CHOOSE),
    "unknown texture field": pair("The texture field is unknown.", "Das Texturfeld ist unbekannt.", *CHOOSE),
    "unknown texture slot": pair("The texture slot is unknown.", "Das Texturfach ist unbekannt.", *CHOOSE),
    "unknown transform field": pair("The transform field is unknown.", "Das Transformationsfeld ist unbekannt.", *CHOOSE),
    "unknown variant field": pair("The variant field is unknown.", "Das Variantenfeld ist unbekannt.", *CHOOSE),
    "unknown view option value": pair("The view option value is unknown.", "Der Wert der Ansichtsoption ist unbekannt.", *CHOOSE),
    "unknown view option": pair("The view option is unknown.", "Die Ansichtsoption ist unbekannt.", *CHOOSE),
    "gltf.composite.missing": pair("The addressed entry no longer exists.", "Der angesprochene Eintrag existiert nicht mehr.", *REFRESH),
    "gltf.composite.invalid-hierarchy": pair("The node hierarchy of this document is broken.", "Die Knotenhierarchie dieses Dokuments ist fehlerhaft.", "Open the findings panel and repair the named node.", "Öffnen Sie den Befundbereich und reparieren Sie den genannten Knoten."),
    "gltf.composite.buffer-unavailable": pair("The data files of this document are not loaded, so nothing can be added.", "Die Datendateien dieses Dokuments sind nicht geladen, daher kann nichts hinzugefügt werden.", "Open the .gltf together with its .bin files.", "Öffnen Sie die .gltf zusammen mit ihren .bin-Dateien."),
    "gltf.composite.data-size": pair("The data is empty or too large to embed.", "Die Daten sind leer oder zu groß zum Einbetten.", "Use fewer keyframes or a smaller file.", "Verwenden Sie weniger Schlüsselbilder oder eine kleinere Datei."),
    "gltf.composite.invalid-source": pair("The added content has broken references.", "Der hinzugefügte Inhalt enthält fehlerhafte Verweise.", "Repair it or open it on its own.", "Reparieren Sie ihn oder öffnen Sie ihn einzeln."),
    "gltf.composite.animation-pointer": pair("Animation pointers address entries by number, so this change is not possible.", "Animationszeiger sprechen Einträge über ihre Nummer an, daher ist diese Änderung nicht möglich.", "Remove the animation that uses a pointer first.", "Entfernen Sie zuerst die Animation mit dem Zeiger."),
    "gltf.composite.image-format": pair("The picture is not a PNG, JPEG or WebP.", "Das Bild ist kein PNG, JPEG oder WebP.", "Convert it and choose it again.", "Wandeln Sie es um und wählen Sie es erneut."),
    "gltf.composite.animated-shear": pair("Keeping the place in space would shear this animated node.", "Um die Lage zu erhalten, müsste dieser animierte Knoten geschert werden.", "Scale the new parent uniformly first.", "Skalieren Sie den neuen Elternknoten zuerst gleichmäßig."),
    "gltf.composite.invalid-size": pair("A size is zero or negative.", "Ein Maß ist null oder negativ.", "Enter sizes above zero.", "Geben Sie Maße über null ein."),
    "gltf.composite.invalid-light": pair("The light values are out of range.", "Die Lichtwerte liegen außerhalb des gültigen Bereichs.", "Enter values of zero or more.", "Geben Sie Werte ab null ein."),
    "gltf.composite.invalid-camera": pair("The camera values are out of range.", "Die Kamerawerte liegen außerhalb des gültigen Bereichs.", "Enter a near plane above zero and a far plane beyond it.", "Geben Sie eine nahe Ebene über null und eine fernere dahinter ein."),
    "gltf.composite.singular-parent": pair("A parent has a scale of zero, so the place in space cannot be kept.", "Ein Elternknoten hat die Skalierung null, daher kann die Lage nicht erhalten bleiben.", "Give the parent a scale above zero.", "Geben Sie dem Elternknoten eine Skalierung über null."),
    "gltf.composite.cycle": pair("A node cannot move below itself.", "Ein Knoten kann nicht unter sich selbst verschoben werden.", "Drop it on another node or a scene.", "Legen Sie ihn auf einem anderen Knoten oder einer Szene ab."),
    "gltf.composite.invalid-transform": pair("This transform is not valid for the node.", "Diese Transformation ist für den Knoten ungültig.", "Enter finite values with a scale other than zero.", "Geben Sie endliche Werte mit einer Skalierung ungleich null ein."),
    "gltf.composite.invalid-animation-samples": pair("The animation data cannot be read.", "Die Animationsdaten sind nicht lesbar.", "Open the findings panel and repair the named animation.", "Öffnen Sie den Befundbereich und reparieren Sie die genannte Animation."),
    "gltf.composite.invalid-keyframe-rotation": pair("The keyframe rotation is not a valid rotation.", "Die Drehung des Schlüsselbilds ist ungültig.", "Enter four numbers that are not all zero.", "Geben Sie vier Zahlen ein, die nicht alle null sind."),
    "gltf.composite.invalid-keyframe-time": pair("The keyframe time does not fit between its neighbours.", "Die Zeit des Schlüsselbilds passt nicht zwischen die Nachbarn.", "Enter a time of zero or more that keeps the order.", "Geben Sie eine Zeit ab null ein, die die Reihenfolge wahrt."),
    "gltf.composite.invalid-keyframe": pair("The keyframe value is not valid.", "Der Wert des Schlüsselbilds ist ungültig.", "Enter finite numbers.", "Geben Sie endliche Zahlen ein."),
    "gltf.composite.minimum-keyframes": pair("The animation needs its remaining keyframes.", "Die Animation braucht ihre verbleibenden Schlüsselbilder.", "Delete the whole animation instead.", "Löschen Sie stattdessen die ganze Animation."),
    "gltf.composite.missing-keyframe": pair("The keyframe no longer exists.", "Das Schlüsselbild existiert nicht mehr.", *REFRESH),
    "gltf.composite.no-keyframe-time": pair("There is no free time for another keyframe here.", "Hier ist keine freie Zeit für ein weiteres Schlüsselbild.", "Move the neighbouring keyframes apart.", "Schieben Sie die benachbarten Schlüsselbilder auseinander."),
    "unreadable-primitive": pair("The positions or indices cannot be read, so the primitive is not shown.", "Positionen oder Indizes sind nicht lesbar, daher wird das Primitiv nicht angezeigt.", "Export the model again.", "Exportieren Sie das Modell erneut."),
    "too-many-instances": pair("The scene places too many primitives; the rest is not shown.", "Die Szene platziert zu viele Primitive; der Rest wird nicht angezeigt.", "Reduce the number of instances.", "Verringern Sie die Zahl der Instanzen."),
    "package-unsafe-path": pair("{file} points outside the chosen files.", "{file} verweist aus den gewählten Dateien hinaus.", "Keep all files in one folder and open them again.", "Legen Sie alle Dateien in einen Ordner und öffnen Sie sie erneut."),
    "package-too-large": pair("{file} holds too much data to open.", "{file} enthält zu viele Daten zum Öffnen.", "Reduce textures or geometry and export it again.", "Verkleinern Sie Texturen oder Geometrie und exportieren Sie erneut."),
    "package-duplicate-path": pair("{file} occurs more than once in the chosen files.", "{file} kommt in den gewählten Dateien mehrfach vor.", "Keep one of them and open again.", "Behalten Sie eine davon und öffnen Sie erneut."),
    "package-invalid-archive": pair("The archive {file} cannot be read.", "Das Archiv {file} ist nicht lesbar.", "Pack it again as a .zip and open it.", "Packen Sie es erneut als .zip und öffnen Sie es."),
    "package-without-document": pair("{file}: there is no .glb or .gltf document among the chosen files.", "{file}: Unter den gewählten Dateien ist kein .glb- oder .gltf-Dokument.", "Choose the model file together with its companions.", "Wählen Sie die Modelldatei zusammen mit ihren Begleitdateien."),
    "missing-reference": pair("The node refers to something that does not exist.", "Der Knoten verweist auf etwas, das nicht existiert.", "Open the findings panel and repair the named entry.", "Öffnen Sie den Befundbereich und reparieren Sie den genannten Eintrag."),
    "invalid-transform": pair("The transform is not finite.", "Die Transformation ist nicht endlich.", "Enter finite position, rotation and scale.", "Geben Sie endliche Werte für Position, Drehung und Skalierung ein."),
    "singular-parent": pair("A parent transform cannot be inverted (zero scale).", "Eine Elterntransformation ist nicht umkehrbar (Skalierung null).", "Give the parent a scale above zero.", "Geben Sie dem Elternknoten eine Skalierung über null."),
    "invalid-skin": pair("The skin refers to joints that do not exist or has too many; its meshes are shown undeformed.", "Die Haut verweist auf fehlende oder zu viele Gelenke; ihre Netze werden unverformt angezeigt.", "Export the model again.", "Exportieren Sie das Modell erneut."),
    "invalid-inverse-bind-matrices": pair("The inverse bind matrices cannot be read; the skin uses identity matrices.", "Die inversen Bindungsmatrizen sind nicht lesbar; die Haut nutzt Einheitsmatrizen.", "Export the model again.", "Exportieren Sie das Modell erneut."),
    "invalid-animation-channel": pair("The animation channel is inconsistent and is not played.", "Der Animationskanal ist inkonsistent und wird nicht abgespielt.", "Export the model again or delete the animation.", "Exportieren Sie das Modell erneut oder löschen Sie die Animation."),
    "texture-unavailable": pair("A texture has no readable image and is not shown.", "Eine Textur hat kein lesbares Bild und wird nicht angezeigt.", "Choose a picture for it.", "Wählen Sie ein Bild dafür."),
    "edit row does not exist": pair("The row no longer exists.", "Die Zeile existiert nicht mehr.", *REFRESH),
    "edit field is required": pair("This field cannot be removed.", "Dieses Feld kann nicht entfernt werden.", "Change its value instead.", "Ändern Sie stattdessen seinen Wert."),
    "edit reference list changes members": pair("A list of references keeps its entries here.", "Eine Verweisliste behält hier ihre Einträge.", "Add or remove single entries instead.", "Fügen Sie einzelne Einträge hinzu oder entfernen Sie sie."),
    "edit node holds matrix and transform": pair("A node holds either a matrix or position, rotation and scale.", "Ein Knoten hat entweder eine Matrix oder Position, Drehung und Skalierung.", "Remove one of the two forms first.", "Entfernen Sie zuerst eine der beiden Formen."),
    "edit buffer record": pair("A buffer cannot be added as text.", "Ein Puffer kann nicht als Text hinzugefügt werden.", "Import the file that holds its data.", "Importieren Sie die Datei mit seinen Daten."),
    "edit pointer names nothing": pair("This path names nothing in the document.", "Dieser Pfad benennt nichts im Dokument.", "Correct the path.", "Berichtigen Sie den Pfad."),
    "edit value does not fit": pair("The value does not fit this field.", "Der Wert passt nicht zu diesem Feld.", "Enter a value of the field's type.", "Geben Sie einen Wert vom Typ des Felds ein."),
    "the value is out of range": pair("The value is out of range.", "Der Wert liegt außerhalb des gültigen Bereichs.", "Enter a value within the limits of the field.", "Geben Sie einen Wert innerhalb der Grenzen des Felds ein."),
    "the far plane lies beyond the near plane": pair("The far plane is not beyond the near plane.", "Die ferne Ebene liegt nicht hinter der nahen Ebene.", "Enter a far value above the near value.", "Geben Sie einen Fernwert über dem Nahwert ein."),
    "the inner cone lies inside the outer cone": pair("The inner cone is not inside the outer cone.", "Der innere Kegel liegt nicht innerhalb des äußeren.", "Enter an inner angle below the outer angle.", "Geben Sie einen Innenwinkel unter dem Außenwinkel ein."),
    "another channel already animates that property of the node": pair("Another channel already animates that property of the node.", "Ein anderer Kanal animiert diese Eigenschaft des Knotens bereits.", "Change that channel or choose another node.", "Ändern Sie jenen Kanal oder wählen Sie einen anderen Knoten."),
    "a picture side lies between 1 and 8192 pixels": pair("The picture side is outside 1 to 8192 pixels.", "Die Bildseite liegt nicht zwischen 1 und 8192 Pixeln.", "Enter a width in this range.", "Geben Sie eine Breite in diesem Bereich ein."),
    "invalid-document": ("{file} cannot be opened. {reason} Export it again as glTF 2.0 (.glb or .gltf) and open it once more.", "{file} kann nicht geöffnet werden. {reason} Exportieren Sie das Modell erneut als glTF 2.0 (.glb oder .gltf) und öffnen Sie es noch einmal."),
    "a whole number of zero or more is required": pair("The value is not a whole number of zero or more.", "Der Wert ist keine ganze Zahl ab null.", "Enter a number such as 0, 1 or 2.", "Geben Sie eine Zahl wie 0, 1 oder 2 ein."),
    "select a mesh to assign the material to": pair("No mesh is selected for the material.", "Für das Material ist kein Netz gewählt.", "Select a node with a mesh and try again.", "Wählen Sie einen Knoten mit Netz und versuchen Sie es erneut."),
    "refused": pair("The command was refused.", "Der Befehl wurde abgelehnt.", "Check the selection and the entered values.", "Prüfen Sie die Auswahl und die eingegebenen Werte."),
    "a component is required": pair("No value component is named.", "Es ist keine Wertkomponente angegeben.", *ENTER),
    "a finite number is required": pair("The value is not a finite number.", "Der Wert ist keine endliche Zahl.", "Enter a number such as 1.5.", "Geben Sie eine Zahl wie 1,5 ein."),
    "a keyframe is required": pair("No keyframe is chosen.", "Es ist kein Schlüsselbild gewählt.", "Choose a keyframe and try again.", "Wählen Sie ein Schlüsselbild und versuchen Sie es erneut."),
    "a name is required": pair("The name is empty.", "Der Name ist leer.", "Enter a name.", "Geben Sie einen Namen ein."),
    "a scene is required": pair("No scene is chosen.", "Es ist keine Szene gewählt.", "Select a scene in the outliner.", "Wählen Sie eine Szene in der Gliederung."),
    "convert the target node's matrix to TRS before animating it": pair("The node is stored as a matrix, which cannot be animated.", "Der Knoten ist als Matrix gespeichert und kann nicht animiert werden.", "Set its position, rotation or scale in the inspector first.", "Setzen Sie zuerst Position, Drehung oder Skalierung im Inspektor."),
    "enter a node name or number": pair("No node is named.", "Es ist kein Knoten angegeben.", "Enter a node name or number.", "Geben Sie einen Knotennamen oder eine Nummer ein."),
    "select an animation": pair("No animation is chosen.", "Es ist keine Animation gewählt.", "Select an animation in the outliner.", "Wählen Sie eine Animation in der Gliederung."),
    "select exactly one animation": pair("This needs exactly one animation.", "Dafür wird genau eine Animation benötigt.", "Select one animation in the outliner.", "Wählen Sie eine Animation in der Gliederung."),
    "select exactly one node": pair("This needs exactly one node.", "Dafür wird genau ein Knoten benötigt.", "Select one node in the outliner.", "Wählen Sie einen Knoten in der Gliederung."),
    "the animation cannot be deleted": pair("The animation cannot be deleted while other data refers to it.", "Die Animation kann nicht gelöscht werden, solange andere Daten darauf verweisen.", "Remove the references first.", "Entfernen Sie zuerst die Verweise."),
    "the document has missing external resources": pair("{file} belongs to this document but is not loaded.", "{file} gehört zum Dokument, ist aber nicht geladen.", "Open the .gltf together with these files, or a .zip of all of them, then save again.", "Öffnen Sie die .gltf zusammen mit diesen Dateien oder als .zip und speichern Sie erneut."),
    "the file belongs to an inactive pick": pair("{file} belongs to a cancelled selection.", "{file} gehört zu einer abgebrochenen Auswahl.", AGAIN_EN, AGAIN_DE),
    "the file count is invalid": pair("{file} arrived with an impossible file count.", "{file} kam mit einer unmöglichen Dateianzahl an.", AGAIN_EN, AGAIN_DE),
    "the file is too large": pair("{file} is larger than 64 MiB.", "{file} ist größer als 64 MiB.", "Reduce textures or compress the geometry, then open it again.", "Verkleinern Sie Texturen oder komprimieren Sie die Geometrie und öffnen Sie erneut."),
    "the file was already received": pair("{file} arrived twice.", "{file} kam doppelt an.", AGAIN_EN, AGAIN_DE),
    "the files of this pick are incomplete": pair("{file} arrived without the files chosen before it.", "{file} kam ohne die davor gewählten Dateien an.", "Choose all files again.", "Wählen Sie alle Dateien erneut."),
    "the morph animation has invalid samples": pair("The morph animation data cannot be read.", "Die Daten der Morph-Animation sind nicht lesbar.", "Open the findings panel and repair the named animation.", "Öffnen Sie den Befundbereich und reparieren Sie die genannte Animation."),
    "the name is already in use": pair("The name is already in use.", "Der Name ist bereits vergeben.", "Enter another name.", "Geben Sie einen anderen Namen ein."),
    "the node name is ambiguous": pair("Several nodes have this name.", "Mehrere Knoten haben diesen Namen.", "Enter the node number instead.", "Geben Sie stattdessen die Knotennummer ein."),
    "the picture cannot be read": pair("The picture cannot be read.", "Das Bild ist nicht lesbar.", "Choose a PNG, JPEG or WebP picture.", "Wählen Sie ein PNG-, JPEG- oder WebP-Bild."),
    "the target mesh has a different number of morph targets": pair("The mesh has a different number of morph targets.", "Das Netz hat eine andere Anzahl an Morph-Zielen.", "Choose a mesh with the same number.", "Wählen Sie ein Netz mit gleicher Anzahl."),
    "the target node has no morph targets": pair("The node has no morph targets.", "Der Knoten hat keine Morph-Ziele.", "Select a node whose mesh has morph targets.", "Wählen Sie einen Knoten, dessen Netz Morph-Ziele hat."),
    "the file cannot be added": ("{file} cannot be added. {reason} Repair the file, or open it on its own.", "{file} kann nicht hinzugefügt werden. {reason} Reparieren Sie die Datei oder öffnen Sie sie einzeln."),
    "the picture cannot be used": ("{file} cannot be used as a picture. {reason} Choose a PNG, JPEG or WebP picture.", "{file} kann nicht als Bild verwendet werden. {reason} Wählen Sie ein PNG-, JPEG- oder WebP-Bild."),
    "a pick sequence is required": pair("The file selection was not announced.", "Die Dateiauswahl wurde nicht angekündigt.", AGAIN_EN, AGAIN_DE),
    "the pick could not begin": pair("A newer file selection is already running.", "Eine neuere Dateiauswahl läuft bereits.", "Wait for it, or open the files again.", "Warten Sie darauf oder öffnen Sie die Dateien erneut."),
    "the pick could not finish": pair("The file selection did not arrive completely.", "Die Dateiauswahl kam nicht vollständig an.", AGAIN_EN, AGAIN_DE),
    "the pick could not abort": pair("This file selection is no longer running.", "Diese Dateiauswahl läuft nicht mehr.", "Nothing needs to be done.", "Es ist nichts zu tun."),
    "the selection is too large for the clipboard": pair("The selection is too large for the clipboard.", "Die Auswahl ist zu groß für die Zwischenablage.", "Use Duplicate (mod+d) here, or save the file and import it there.", "Nutzen Sie hier Duplizieren (mod+d) oder speichern Sie die Datei und importieren Sie sie dort."),
    "the clipboard content is from another session": pair("The copied nodes are no longer available.", "Die kopierten Knoten sind nicht mehr verfügbar.", "Copy them again.", "Kopieren Sie sie erneut."),
    "a node to isolate is required": pair("No node is selected to isolate.", "Zum Isolieren ist kein Knoten gewählt.", *SELECT_NODE),
}

CODES = {
    "invalid-document": "gltf.finding.invalid-document",
}

def quote(text):
    return '"' + text.replace("\\", "\\\\").replace('"', '\\"') + '"'

source = open(PATH, encoding="utf-8").read()
start = source.index("const REFUSALS")
open_at = source.index("= &[\n", start) + len("= &[\n")
end = source.index("\n];", open_at)
rows = re.findall(r'^    \("((?:[^"\\]|\\.)*)", "((?:[^"\\]|\\.)*)", ', source[open_at:end], re.M)
have = {key for _, key in rows}
for key in NOTICES:
    if key not in have:
        code = CODES.get(key) or (key if key.startswith("gltf.") else "gltf.command." + re.sub(r"[^a-z0-9]+", "-", key.lower()).strip("-"))
        rows.append((code, key))
missing = [key for _, key in rows if key not in NOTICES]
if missing:
    sys.exit(f"no notice for {missing}")
refused = [row for row in rows if row[1] == "refused"]
ordered = [row for row in rows if row[1] != "refused"] + refused
table = "\n".join(f"    ({quote(code)}, {quote(key)}, {quote(NOTICES[key][0])}, {quote(NOTICES[key][1])})," for code, key in ordered)
open(PATH, "w", encoding="utf-8").write(source[:open_at] + table + source[end:])
print(len(ordered), "rows")
