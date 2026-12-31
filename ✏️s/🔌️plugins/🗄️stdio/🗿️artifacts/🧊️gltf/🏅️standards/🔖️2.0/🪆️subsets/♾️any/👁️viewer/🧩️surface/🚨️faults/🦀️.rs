//! 🚨️ Every refusal a person can see: one fault code per cause with its English and German notice.

use semio_plugin::{Fault, FaultCode, FaultOrigin};
use semio_ui_locale::LocalizedLabel;
use std::sync::LazyLock;

/// 📇️ Fault code, the key a command refuses with, English and German notice.
const REFUSALS: &[(&str, &str, &str, &str)] = &[
    ("gltf.command.a-rrggbb-colour-is-required", "a #rrggbb colour is required", "The colour is not in the form #rrggbb. Enter six hexadecimal digits after #.", "Die Farbe hat nicht die Form #rrggbb. Geben Sie nach # sechs Hexadezimalziffern ein."),
    ("gltf.command.a-camera-pose-is-required", "a camera pose is required", "The camera position is missing. Move the view and try again.", "Die Kameralage fehlt. Bewegen Sie die Ansicht und versuchen Sie es erneut."),
    ("gltf.command.a-code-is-required", "a code is required", "The code is missing. Enter it in the inspector and try again.", "Der Code fehlt. Geben Sie den Wert im Inspektor ein und versuchen Sie es erneut."),
    ("gltf.command.a-field-is-required", "a field is required", "No field is named. Enter it in the inspector and try again.", "Es ist kein Feld angegeben. Geben Sie den Wert im Inspektor ein und versuchen Sie es erneut."),
    ("gltf.command.the-files-of-this-pick-are-incomplete", "the files of this pick are incomplete", "{file} arrived without the files chosen before it. Choose all files again.", "{file} kam ohne die davor gewählten Dateien an. Wählen Sie alle Dateien erneut."),
    ("gltf.command.a-file-is-required", "a file is required", "{file} arrived without content. Choose the file again.", "{file} kam ohne Inhalt an. Wählen Sie die Datei erneut."),
    ("gltf.command.a-material-id-is-required", "a material id is required", "No material is chosen. Select a material and try again.", "Es ist kein Material gewählt. Wählen Sie ein Material und versuchen Sie es erneut."),
    ("gltf.command.a-material-is-required", "a material is required", "No material is chosen. Select a material and try again.", "Es ist kein Material gewählt. Wählen Sie ein Material und versuchen Sie es erneut."),
    ("gltf.command.a-node-id-is-required", "a node id is required", "No node is chosen. Select a node in the outliner and try again.", "Es ist kein Knoten gewählt. Wählen Sie einen Knoten in der Gliederung und versuchen Sie es erneut."),
    ("gltf.command.a-node-index-past-u32", "a node index past u32", "The node number is too large. Select the entry again in the outliner.", "Die Knotennummer ist zu groß. Wählen Sie das Element in der Gliederung erneut aus."),
    ("gltf.command.a-number-is-required", "a number is required", "The value is not a number. Enter a number such as 1.5.", "Der Wert ist keine Zahl. Geben Sie eine Zahl wie 1,5 ein."),
    ("gltf.command.a-number-of-zero-or-more-is-required", "a number of zero or more is required", "The value is negative or not a number. Enter a number of zero or more.", "Der Wert ist negativ oder keine Zahl. Geben Sie eine Zahl ab null ein."),
    ("gltf.command.a-picture-is-required", "a picture is required", "No picture arrived. Choose a PNG, JPEG or WebP picture.", "Es kam kein Bild an. Wählen Sie ein PNG-, JPEG- oder WebP-Bild."),
    ("gltf.command.a-positive-number-is-required", "a positive number is required", "The value is not a positive number. Enter a number above zero.", "Der Wert ist keine positive Zahl. Geben Sie eine Zahl über null ein."),
    ("gltf.command.a-row-is-required", "a row is required", "No row is chosen. Choose a row and try again.", "Es ist keine Zeile gewählt. Wählen Sie eine Zeile und versuchen Sie es erneut."),
    ("gltf.command.a-target-is-required", "a target is required", "The target is missing. Choose a target and try again.", "Das Ziel fehlt. Wählen Sie ein Ziel und versuchen Sie es erneut."),
    ("gltf.command.an-id-is-required", "an id is required", "Nothing is selected. Select exactly one entry and try again.", "Es ist nichts ausgewählt. Wählen Sie genau ein Element und versuchen Sie es erneut."),
    ("gltf.command.the-animation-does-not-exist", "the animation does not exist", "The animation no longer exists. Select the entry again in the outliner.", "Die Animation existiert nicht mehr. Wählen Sie das Element in der Gliederung erneut aus."),
    ("gltf.command.the-camera-does-not-exist", "the camera does not exist", "The camera no longer exists. Select the entry again in the outliner.", "Die Kamera existiert nicht mehr. Wählen Sie das Element in der Gliederung erneut aus."),
    ("gltf.command.the-channel-does-not-exist", "the channel does not exist", "The channel no longer exists. Select the entry again in the outliner.", "Der Kanal existiert nicht mehr. Wählen Sie das Element in der Gliederung erneut aus."),
    ("gltf.command.a-data-file-is-missing", "a data file is missing", "{file} needs {resource}, which was not chosen. Open the .gltf together with all of its data files.", "{file} braucht {resource}, das nicht ausgewählt wurde. Öffnen Sie die .gltf zusammen mit allen ihren Datendateien."),
    ("gltf.command.the-binary-data-is-missing", "the binary data is missing", "{file} contains no binary data for its buffer. Export it again as glTF 2.0.", "{file} enthält keine Binärdaten für seinen Puffer. Exportieren Sie die Datei erneut als glTF 2.0."),
    ("gltf.command.the-file-is-not-valid-base64", "the file is not valid base64", "{file} arrived damaged and cannot be read. Choose the file again.", "{file} kam beschädigt an und ist nicht lesbar. Wählen Sie die Datei erneut."),
    ("gltf.command.the-files-are-too-large", "the files are too large", "{file} brings the chosen files above 256 MiB. Choose fewer or smaller files.", "Mit {file} überschreiten die gewählten Dateien 256 MiB. Wählen Sie weniger oder kleinere Dateien."),
    ("gltf.command.the-file-cannot-be-written", "the file cannot be written", "{file} cannot be written: {reason} Correct the errors in the findings panel and save again.", "{file} kann nicht geschrieben werden: {reason} Beheben Sie die Fehler im Befundbereich und speichern Sie erneut."),
    ("gltf.command.opaque-glb-copy-required", "export of opaque GLB chunks requires a copy", "This model contains GLB data the editor cannot export. Use an Export Copy button above the 3D view and keep the original file.", "Dieses Modell enthält GLB-Daten, die der Editor nicht exportieren kann. Verwenden Sie eine Schaltfläche für den Kopie-Export über der 3D-Ansicht und behalten Sie die Originaldatei."),
    ("gltf.command.the-light-does-not-exist", "the light does not exist", "The light no longer exists. Select the entry again in the outliner.", "Das Licht existiert nicht mehr. Wählen Sie das Element in der Gliederung erneut aus."),
    ("gltf.command.the-node-does-not-exist", "the node does not exist", "The node no longer exists. Select a node in the outliner and try again.", "Der Knoten existiert nicht mehr. Wählen Sie einen Knoten in der Gliederung und versuchen Sie es erneut."),
    ("gltf.command.the-number-names-no-entry", "the number names no entry", "No entry has this number. Enter the number of an entry in the outliner.", "Zu dieser Nummer gibt es keinen Eintrag. Geben Sie die Nummer eines Eintrags aus der Gliederung ein."),
    ("gltf.command.the-number-names-no-texture", "the number names no texture", "No texture has this number. Enter the number of a texture in the outliner.", "Zu dieser Nummer gibt es keine Textur. Geben Sie die Nummer einer Textur aus der Gliederung ein."),
    ("gltf.command.the-sampler-does-not-exist", "the sampler does not exist", "The sampler no longer exists. Select the entry again in the outliner.", "Der Sampler existiert nicht mehr. Wählen Sie das Element in der Gliederung erneut aus."),
    ("gltf.command.the-texture-does-not-exist", "the texture does not exist", "The texture no longer exists. Select the entry again in the outliner.", "Die Textur existiert nicht mehr. Wählen Sie das Element in der Gliederung erneut aus."),
    ("gltf.command.this-entity-cannot-be-renamed-yet", "this entity cannot be renamed yet", "This entry cannot be renamed. Select a node, mesh or scene.", "Dieses Element kann nicht umbenannt werden. Wählen Sie einen Knoten, ein Netz oder eine Szene."),
    ("gltf.command.this-entity-has-no-editable-fields", "this entity has no editable fields", "This entry has no editable fields. Select another entry.", "Dieses Element hat keine änderbaren Felder. Wählen Sie ein anderes Element."),
    ("gltf.command.unknown-alpha-mode", "unknown alpha mode", "The alpha mode is unknown. Choose one of the offered values.", "Der Alphamodus ist unbekannt. Wählen Sie einen der angebotenen Werte."),
    ("gltf.command.unknown-animation-field", "unknown animation field", "The animation field is unknown. Choose one of the offered values.", "Das Animationsfeld ist unbekannt. Wählen Sie einen der angebotenen Werte."),
    ("gltf.command.unknown-asset-field", "unknown asset field", "The file information field is unknown. Choose one of the offered values.", "Das Dateifeld ist unbekannt. Wählen Sie einen der angebotenen Werte."),
    ("gltf.command.unknown-axis", "unknown axis", "The axis is unknown. Choose x, y or z.", "Die Achse ist unbekannt. Wählen Sie x, y oder z."),
    ("gltf.command.unknown-camera-field", "unknown camera field", "The camera field is unknown. Choose one of the offered values.", "Das Kamerafeld ist unbekannt. Wählen Sie einen der angebotenen Werte."),
    ("gltf.command.unknown-command", "unknown command", "This command is not available here. Reload the editor and try again.", "Dieser Befehl ist hier nicht verfügbar. Laden Sie den Editor neu und versuchen Sie es erneut."),
    ("gltf.command.unknown-interpolation", "unknown interpolation", "The interpolation is unknown. Choose one of the offered values.", "Die Interpolation ist unbekannt. Wählen Sie einen der angebotenen Werte."),
    ("gltf.command.unknown-light-field", "unknown light field", "The light field is unknown. Choose one of the offered values.", "Das Lichtfeld ist unbekannt. Wählen Sie einen der angebotenen Werte."),
    ("gltf.command.unknown-light-kind", "unknown light kind", "The light kind is unknown. Choose one of the offered values.", "Die Lichtart ist unbekannt. Wählen Sie einen der angebotenen Werte."),
    ("gltf.command.unknown-material-field", "unknown material field", "The material field is unknown. Choose one of the offered values.", "Das Materialfeld ist unbekannt. Wählen Sie einen der angebotenen Werte."),
    ("gltf.command.unknown-sampler-field", "unknown sampler field", "The sampler field is unknown. Choose one of the offered values.", "Das Samplerfeld ist unbekannt. Wählen Sie einen der angebotenen Werte."),
    ("gltf.command.unknown-shape", "unknown shape", "The shape is unknown. Choose one of the offered values.", "Die Form ist unbekannt. Wählen Sie einen der angebotenen Werte."),
    ("gltf.command.unknown-texture-field", "unknown texture field", "The texture field is unknown. Choose one of the offered values.", "Das Texturfeld ist unbekannt. Wählen Sie einen der angebotenen Werte."),
    ("gltf.command.unknown-texture-slot", "unknown texture slot", "The texture slot is unknown. Choose one of the offered values.", "Das Texturfach ist unbekannt. Wählen Sie einen der angebotenen Werte."),
    ("gltf.command.unknown-transform-field", "unknown transform field", "The transform field is unknown. Choose one of the offered values.", "Das Transformationsfeld ist unbekannt. Wählen Sie einen der angebotenen Werte."),
    ("gltf.command.unknown-view-option-value", "unknown view option value", "The view option value is unknown. Choose one of the offered values.", "Der Wert der Ansichtsoption ist unbekannt. Wählen Sie einen der angebotenen Werte."),
    ("gltf.command.unknown-view-option", "unknown view option", "The view option is unknown. Choose one of the offered values.", "Die Ansichtsoption ist unbekannt. Wählen Sie einen der angebotenen Werte."),
    ("gltf.composite.missing", "gltf.composite.missing", "The addressed entry no longer exists. Select the entry again in the outliner.", "Der angesprochene Eintrag existiert nicht mehr. Wählen Sie das Element in der Gliederung erneut aus."),
    ("gltf.composite.invalid-hierarchy", "gltf.composite.invalid-hierarchy", "The node hierarchy of this document is broken. Open the findings panel and repair the named node.", "Die Knotenhierarchie dieses Dokuments ist fehlerhaft. Öffnen Sie den Befundbereich und reparieren Sie den genannten Knoten."),
    ("gltf.composite.buffer-unavailable", "gltf.composite.buffer-unavailable", "The data files of this document are not loaded, so nothing can be added. Open the .gltf together with its .bin files.", "Die Datendateien dieses Dokuments sind nicht geladen, daher kann nichts hinzugefügt werden. Öffnen Sie die .gltf zusammen mit ihren .bin-Dateien."),
    ("gltf.composite.data-size", "gltf.composite.data-size", "The data is empty or too large to embed. Use fewer keyframes or a smaller file.", "Die Daten sind leer oder zu groß zum Einbetten. Verwenden Sie weniger Schlüsselbilder oder eine kleinere Datei."),
    ("gltf.composite.invalid-source", "gltf.composite.invalid-source", "The added content has broken references. Repair it or open it on its own.", "Der hinzugefügte Inhalt enthält fehlerhafte Verweise. Reparieren Sie ihn oder öffnen Sie ihn einzeln."),
    ("gltf.composite.animation-pointer", "gltf.composite.animation-pointer", "Animation pointers address entries by number, so this change is not possible. Remove the animation that uses a pointer first.", "Animationszeiger sprechen Einträge über ihre Nummer an, daher ist diese Änderung nicht möglich. Entfernen Sie zuerst die Animation mit dem Zeiger."),
    ("gltf.composite.image-format", "gltf.composite.image-format", "The picture is not a PNG, JPEG or WebP. Convert it and choose it again.", "Das Bild ist kein PNG, JPEG oder WebP. Wandeln Sie es um und wählen Sie es erneut."),
    ("gltf.composite.animated-shear", "gltf.composite.animated-shear", "Keeping the place in space would shear this animated node. Scale the new parent uniformly first.", "Um die Lage zu erhalten, müsste dieser animierte Knoten geschert werden. Skalieren Sie den neuen Elternknoten zuerst gleichmäßig."),
    ("gltf.composite.invalid-size", "gltf.composite.invalid-size", "A size is zero or negative. Enter sizes above zero.", "Ein Maß ist null oder negativ. Geben Sie Maße über null ein."),
    ("gltf.composite.invalid-light", "gltf.composite.invalid-light", "The light values are out of range. Enter values of zero or more.", "Die Lichtwerte liegen außerhalb des gültigen Bereichs. Geben Sie Werte ab null ein."),
    ("gltf.composite.invalid-camera", "gltf.composite.invalid-camera", "The camera values are out of range. Enter a near plane above zero and a far plane beyond it.", "Die Kamerawerte liegen außerhalb des gültigen Bereichs. Geben Sie eine nahe Ebene über null und eine fernere dahinter ein."),
    ("gltf.composite.singular-parent", "gltf.composite.singular-parent", "A parent has a scale of zero, so the place in space cannot be kept. Give the parent a scale above zero.", "Ein Elternknoten hat die Skalierung null, daher kann die Lage nicht erhalten bleiben. Geben Sie dem Elternknoten eine Skalierung über null."),
    ("gltf.composite.cycle", "gltf.composite.cycle", "A node cannot move below itself. Drop it on another node or a scene.", "Ein Knoten kann nicht unter sich selbst verschoben werden. Legen Sie ihn auf einem anderen Knoten oder einer Szene ab."),
    ("gltf.composite.invalid-transform", "gltf.composite.invalid-transform", "This transform is not valid for the node. Enter finite values with a scale other than zero.", "Diese Transformation ist für den Knoten ungültig. Geben Sie endliche Werte mit einer Skalierung ungleich null ein."),
    ("gltf.finding.unreadable-primitive", "unreadable-primitive", "The positions or indices cannot be read, so the primitive is not shown. Export the model again.", "Positionen oder Indizes sind nicht lesbar, daher wird das Primitiv nicht angezeigt. Exportieren Sie das Modell erneut."),
    ("gltf.finding.too-many-instances", "too-many-instances", "The scene places too many primitives; the rest is not shown. Reduce the number of instances.", "Die Szene platziert zu viele Primitive; der Rest wird nicht angezeigt. Verringern Sie die Zahl der Instanzen."),
    ("gltf.package.unsafe-path", "package-unsafe-path", "{file} points outside the chosen files. Keep all files in one folder and open them again.", "{file} verweist aus den gewählten Dateien hinaus. Legen Sie alle Dateien in einen Ordner und öffnen Sie sie erneut."),
    ("gltf.package.too-large", "package-too-large", "{file} holds too much data to open. Reduce textures or geometry and export it again.", "{file} enthält zu viele Daten zum Öffnen. Verkleinern Sie Texturen oder Geometrie und exportieren Sie erneut."),
    ("gltf.package.duplicate-path", "package-duplicate-path", "{file} occurs more than once in the chosen files. Keep one of them and open again.", "{file} kommt in den gewählten Dateien mehrfach vor. Behalten Sie eine davon und öffnen Sie erneut."),
    ("gltf.package.invalid-archive", "package-invalid-archive", "The archive {file} cannot be read. Pack it again as a .zip and open it.", "Das Archiv {file} ist nicht lesbar. Packen Sie es erneut als .zip und öffnen Sie es."),
    ("gltf.package.without-document", "package-without-document", "{file}: there is no .glb or .gltf document among the chosen files. Choose the model file together with its companions.", "{file}: Unter den gewählten Dateien ist kein .glb- oder .gltf-Dokument. Wählen Sie die Modelldatei zusammen mit ihren Begleitdateien."),
    ("gltf.finding.missing-reference", "missing-reference", "The node refers to something that does not exist. Open the findings panel and repair the named entry.", "Der Knoten verweist auf etwas, das nicht existiert. Öffnen Sie den Befundbereich und reparieren Sie den genannten Eintrag."),
    ("gltf.finding.invalid-transform", "invalid-transform", "The transform is not finite. Enter finite position, rotation and scale.", "Die Transformation ist nicht endlich. Geben Sie endliche Werte für Position, Drehung und Skalierung ein."),
    ("gltf.finding.singular-parent", "singular-parent", "A parent transform cannot be inverted (zero scale). Give the parent a scale above zero.", "Eine Elterntransformation ist nicht umkehrbar (Skalierung null). Geben Sie dem Elternknoten eine Skalierung über null."),
    ("gltf.finding.invalid-skin", "invalid-skin", "The skin refers to joints that do not exist or has too many; its meshes are shown undeformed. Export the model again.", "Die Haut verweist auf fehlende oder zu viele Gelenke; ihre Netze werden unverformt angezeigt. Exportieren Sie das Modell erneut."),
    ("gltf.finding.invalid-inverse-bind-matrices", "invalid-inverse-bind-matrices", "The inverse bind matrices cannot be read; the skin uses identity matrices. Export the model again.", "Die inversen Bindungsmatrizen sind nicht lesbar; die Haut nutzt Einheitsmatrizen. Exportieren Sie das Modell erneut."),
    ("gltf.finding.invalid-animation-channel", "invalid-animation-channel", "The animation channel is inconsistent and is not played. Export the model again or delete the animation.", "Der Animationskanal ist inkonsistent und wird nicht abgespielt. Exportieren Sie das Modell erneut oder löschen Sie die Animation."),
    ("gltf.finding.texture-unavailable", "texture-unavailable", "A texture has no readable image and is not shown. Choose a picture for it.", "Eine Textur hat kein lesbares Bild und wird nicht angezeigt. Wählen Sie ein Bild dafür."),
    ("gltf.edit.row-missing", "edit row does not exist", "The row no longer exists. Select the entry again in the outliner.", "Die Zeile existiert nicht mehr. Wählen Sie das Element in der Gliederung erneut aus."),
    ("gltf.edit.required-field", "edit field is required", "This field cannot be removed. Change its value instead.", "Dieses Feld kann nicht entfernt werden. Ändern Sie stattdessen seinen Wert."),
    ("gltf.edit.reference-list", "edit reference list changes members", "A list of references keeps its entries here. Add or remove single entries instead.", "Eine Verweisliste behält hier ihre Einträge. Fügen Sie einzelne Einträge hinzu oder entfernen Sie sie."),
    ("gltf.edit.matrix-and-transform", "edit node holds matrix and transform", "A node holds either a matrix or position, rotation and scale. Remove one of the two forms first.", "Ein Knoten hat entweder eine Matrix oder Position, Drehung und Skalierung. Entfernen Sie zuerst eine der beiden Formen."),
    ("gltf.edit.buffer-record", "edit buffer record", "A buffer cannot be added as text. Import the file that holds its data.", "Ein Puffer kann nicht als Text hinzugefügt werden. Importieren Sie die Datei mit seinen Daten."),
    ("gltf.edit.pointer", "edit pointer names nothing", "This path names nothing in the document. Correct the path.", "Dieser Pfad benennt nichts im Dokument. Berichtigen Sie den Pfad."),
    ("gltf.edit.value", "edit value does not fit", "The value does not fit this field. Enter a value of the field's type.", "Der Wert passt nicht zu diesem Feld. Geben Sie einen Wert vom Typ des Felds ein."),
    ("gltf.command.the-value-is-out-of-range", "the value is out of range", "The value is out of range. Enter a value within the limits of the field.", "Der Wert liegt außerhalb des gültigen Bereichs. Geben Sie einen Wert innerhalb der Grenzen des Felds ein."),
    ("gltf.command.the-far-plane-lies-beyond-the-near-plane", "the far plane lies beyond the near plane", "The far plane is not beyond the near plane. Enter a far value above the near value.", "Die ferne Ebene liegt nicht hinter der nahen Ebene. Geben Sie einen Fernwert über dem Nahwert ein."),
    ("gltf.command.the-inner-cone-lies-inside-the-outer-cone", "the inner cone lies inside the outer cone", "The inner cone is not inside the outer cone. Enter an inner angle below the outer angle.", "Der innere Kegel liegt nicht innerhalb des äußeren. Geben Sie einen Innenwinkel unter dem Außenwinkel ein."),
    ("gltf.command.another-channel-already-animates-that-property-of-the-node", "another channel already animates that property of the node", "Another channel already animates that property of the node. Change that channel or choose another node.", "Ein anderer Kanal animiert diese Eigenschaft des Knotens bereits. Ändern Sie jenen Kanal oder wählen Sie einen anderen Knoten."),
    ("gltf.command.a-picture-side-lies-between-1-and-8192-pixels", "a picture side lies between 1 and 8192 pixels", "The picture side is outside 1 to 8192 pixels. Enter a width in this range.", "Die Bildseite liegt nicht zwischen 1 und 8192 Pixeln. Geben Sie eine Breite in diesem Bereich ein."),
    ("gltf.finding.invalid-document", "invalid-document", "{file} cannot be opened. {reason} Export it again as glTF 2.0 (.glb or .gltf) and open it once more.", "{file} kann nicht geöffnet werden. {reason} Exportieren Sie das Modell erneut als glTF 2.0 (.glb oder .gltf) und öffnen Sie es noch einmal."),
    ("gltf.command.not-a-whole-number", "a whole number of zero or more is required", "The value is not a whole number of zero or more. Enter a number such as 0, 1 or 2.", "Der Wert ist keine ganze Zahl ab null. Geben Sie eine Zahl wie 0, 1 oder 2 ein."),
    ("gltf.command.no-mesh-selected", "select a mesh to assign the material to", "No mesh is selected for the material. Select a node with a mesh and try again.", "Für das Material ist kein Netz gewählt. Wählen Sie einen Knoten mit Netz und versuchen Sie es erneut."),
    ("gltf.command.unknown-variant-field", "unknown variant field", "The variant field is unknown. Choose one of the offered values.", "Das Variantenfeld ist unbekannt. Wählen Sie einen der angebotenen Werte."),
    ("gltf.composite.invalid-animation-samples", "gltf.composite.invalid-animation-samples", "The animation data cannot be read. Open the findings panel and repair the named animation.", "Die Animationsdaten sind nicht lesbar. Öffnen Sie den Befundbereich und reparieren Sie die genannte Animation."),
    ("gltf.composite.invalid-keyframe-rotation", "gltf.composite.invalid-keyframe-rotation", "The keyframe rotation is not a valid rotation. Enter four numbers that are not all zero.", "Die Drehung des Schlüsselbilds ist ungültig. Geben Sie vier Zahlen ein, die nicht alle null sind."),
    ("gltf.composite.invalid-keyframe-time", "gltf.composite.invalid-keyframe-time", "The keyframe time does not fit between its neighbours. Enter a time of zero or more that keeps the order.", "Die Zeit des Schlüsselbilds passt nicht zwischen die Nachbarn. Geben Sie eine Zeit ab null ein, die die Reihenfolge wahrt."),
    ("gltf.composite.invalid-keyframe", "gltf.composite.invalid-keyframe", "The keyframe value is not valid. Enter finite numbers.", "Der Wert des Schlüsselbilds ist ungültig. Geben Sie endliche Zahlen ein."),
    ("gltf.composite.minimum-keyframes", "gltf.composite.minimum-keyframes", "The animation needs its remaining keyframes. Delete the whole animation instead.", "Die Animation braucht ihre verbleibenden Schlüsselbilder. Löschen Sie stattdessen die ganze Animation."),
    ("gltf.composite.missing-keyframe", "gltf.composite.missing-keyframe", "The keyframe no longer exists. Select the entry again in the outliner.", "Das Schlüsselbild existiert nicht mehr. Wählen Sie das Element in der Gliederung erneut aus."),
    ("gltf.composite.no-keyframe-time", "gltf.composite.no-keyframe-time", "There is no free time for another keyframe here. Move the neighbouring keyframes apart.", "Hier ist keine freie Zeit für ein weiteres Schlüsselbild. Schieben Sie die benachbarten Schlüsselbilder auseinander."),
    ("gltf.command.a-component-is-required", "a component is required", "No value component is named. Enter it in the inspector and try again.", "Es ist keine Wertkomponente angegeben. Geben Sie den Wert im Inspektor ein und versuchen Sie es erneut."),
    ("gltf.command.a-finite-number-is-required", "a finite number is required", "The value is not a finite number. Enter a number such as 1.5.", "Der Wert ist keine endliche Zahl. Geben Sie eine Zahl wie 1,5 ein."),
    ("gltf.command.a-keyframe-is-required", "a keyframe is required", "No keyframe is chosen. Choose a keyframe and try again.", "Es ist kein Schlüsselbild gewählt. Wählen Sie ein Schlüsselbild und versuchen Sie es erneut."),
    ("gltf.command.a-name-is-required", "a name is required", "The name is empty. Enter a name.", "Der Name ist leer. Geben Sie einen Namen ein."),
    ("gltf.command.a-scene-is-required", "a scene is required", "No scene is chosen. Select a scene in the outliner.", "Es ist keine Szene gewählt. Wählen Sie eine Szene in der Gliederung."),
    ("gltf.command.convert-the-target-node-s-matrix-to-trs-before-animating-it", "convert the target node's matrix to TRS before animating it", "The node is stored as a matrix, which cannot be animated. Set its position, rotation or scale in the inspector first.", "Der Knoten ist als Matrix gespeichert und kann nicht animiert werden. Setzen Sie zuerst Position, Drehung oder Skalierung im Inspektor."),
    ("gltf.command.enter-a-node-name-or-number", "enter a node name or number", "No node is named. Enter a node name or number.", "Es ist kein Knoten angegeben. Geben Sie einen Knotennamen oder eine Nummer ein."),
    ("gltf.command.select-an-animation", "select an animation", "No animation is chosen. Select an animation in the outliner.", "Es ist keine Animation gewählt. Wählen Sie eine Animation in der Gliederung."),
    ("gltf.command.select-exactly-one-animation", "select exactly one animation", "This needs exactly one animation. Select one animation in the outliner.", "Dafür wird genau eine Animation benötigt. Wählen Sie eine Animation in der Gliederung."),
    ("gltf.command.select-exactly-one-node", "select exactly one node", "This needs exactly one node. Select one node in the outliner.", "Dafür wird genau ein Knoten benötigt. Wählen Sie einen Knoten in der Gliederung."),
    ("gltf.command.the-animation-cannot-be-deleted", "the animation cannot be deleted", "The animation cannot be deleted while other data refers to it. Remove the references first.", "Die Animation kann nicht gelöscht werden, solange andere Daten darauf verweisen. Entfernen Sie zuerst die Verweise."),
    ("gltf.command.the-document-has-missing-external-resources", "the document has missing external resources", "{file} belongs to this document but is not loaded. Open the .gltf together with these files, or a .zip of all of them, then save again.", "{file} gehört zum Dokument, ist aber nicht geladen. Öffnen Sie die .gltf zusammen mit diesen Dateien oder als .zip und speichern Sie erneut."),
    ("gltf.command.the-file-belongs-to-an-inactive-pick", "the file belongs to an inactive pick", "{file} belongs to a cancelled selection. Open the files again.", "{file} gehört zu einer abgebrochenen Auswahl. Öffnen Sie die Dateien erneut."),
    ("gltf.command.the-file-count-is-invalid", "the file count is invalid", "{file} arrived with an impossible file count. Open the files again.", "{file} kam mit einer unmöglichen Dateianzahl an. Öffnen Sie die Dateien erneut."),
    ("gltf.command.the-file-is-too-large", "the file is too large", "{file} is larger than 64 MiB. Reduce textures or compress the geometry, then open it again.", "{file} ist größer als 64 MiB. Verkleinern Sie Texturen oder komprimieren Sie die Geometrie und öffnen Sie erneut."),
    ("gltf.command.the-file-was-already-received", "the file was already received", "{file} arrived twice. Open the files again.", "{file} kam doppelt an. Öffnen Sie die Dateien erneut."),
    ("gltf.command.the-morph-animation-has-invalid-samples", "the morph animation has invalid samples", "The morph animation data cannot be read. Open the findings panel and repair the named animation.", "Die Daten der Morph-Animation sind nicht lesbar. Öffnen Sie den Befundbereich und reparieren Sie die genannte Animation."),
    ("gltf.command.the-name-is-already-in-use", "the name is already in use", "The name is already in use. Enter another name.", "Der Name ist bereits vergeben. Geben Sie einen anderen Namen ein."),
    ("gltf.command.the-node-name-is-ambiguous", "the node name is ambiguous", "Several nodes have this name. Enter the node number instead.", "Mehrere Knoten haben diesen Namen. Geben Sie stattdessen die Knotennummer ein."),
    ("gltf.command.the-picture-cannot-be-read", "the picture cannot be read", "The picture cannot be read. Choose a PNG, JPEG or WebP picture.", "Das Bild ist nicht lesbar. Wählen Sie ein PNG-, JPEG- oder WebP-Bild."),
    ("gltf.command.the-target-mesh-has-a-different-number-of-morph-targets", "the target mesh has a different number of morph targets", "The mesh has a different number of morph targets. Choose a mesh with the same number.", "Das Netz hat eine andere Anzahl an Morph-Zielen. Wählen Sie ein Netz mit gleicher Anzahl."),
    ("gltf.command.the-target-node-has-no-morph-targets", "the target node has no morph targets", "The node has no morph targets. Select a node whose mesh has morph targets.", "Der Knoten hat keine Morph-Ziele. Wählen Sie einen Knoten, dessen Netz Morph-Ziele hat."),
    ("gltf.command.the-file-cannot-be-added", "the file cannot be added", "{file} cannot be added. {reason} Repair the file, or open it on its own.", "{file} kann nicht hinzugefügt werden. {reason} Reparieren Sie die Datei oder öffnen Sie sie einzeln."),
    ("gltf.command.the-picture-target-changed-during-import", "the picture target changed during import", "The model changed after the picture picker was opened. Choose the picture again.", "Das Modell wurde nach dem Öffnen der Bildauswahl geändert. Wählen Sie das Bild erneut aus."),
    ("gltf.command.the-picture-cannot-be-used", "the picture cannot be used", "{file} cannot be used as a picture. {reason} Choose a PNG, JPEG or WebP picture.", "{file} kann nicht als Bild verwendet werden. {reason} Wählen Sie ein PNG-, JPEG- oder WebP-Bild."),
    ("gltf.command.a-pick-sequence-is-required", "a pick sequence is required", "The file selection was not announced. Open the files again.", "Die Dateiauswahl wurde nicht angekündigt. Öffnen Sie die Dateien erneut."),
    ("gltf.command.the-pick-could-not-begin", "the pick could not begin", "A newer file selection is already running. Wait for it, or open the files again.", "Eine neuere Dateiauswahl läuft bereits. Warten Sie darauf oder öffnen Sie die Dateien erneut."),
    ("gltf.command.the-pick-could-not-finish", "the pick could not finish", "The file selection did not arrive completely. Open the files again.", "Die Dateiauswahl kam nicht vollständig an. Öffnen Sie die Dateien erneut."),
    ("gltf.command.the-pick-could-not-abort", "the pick could not abort", "This file selection is no longer running. Nothing needs to be done.", "Diese Dateiauswahl läuft nicht mehr. Es ist nichts zu tun."),
    ("gltf.command.the-clipboard-content-is-from-another-session", "the clipboard content is from another session", "The copied nodes are no longer available. Copy them again.", "Die kopierten Knoten sind nicht mehr verfügbar. Kopieren Sie sie erneut."),
    ("gltf.command.a-node-to-isolate-is-required", "a node to isolate is required", "No node is selected to isolate. Select a node in the outliner and try again.", "Zum Isolieren ist kein Knoten gewählt. Wählen Sie einen Knoten in der Gliederung und versuchen Sie es erneut."),
    ("gltf.command.the-source-changes-do-not-fit-the-document", "the source changes do not fit the document", "The changes do not fit the document any more. Copy your text, discard the draft and apply them again.", "Die Änderungen passen nicht mehr zum Dokument. Kopieren Sie Ihren Text, verwerfen Sie den Entwurf und wenden Sie sie erneut an."),
    ("gltf.command.refused", "refused", "The command was refused. Check the selection and the entered values.", "Der Befehl wurde abgelehnt. Prüfen Sie die Auswahl und die eingegebenen Werte."),
];

fn entry(key: &str) -> (&'static str, &'static str) {
    REFUSALS.iter().find(|row| row.1 == key).or_else(|| REFUSALS.last()).map_or(("gltf.command.refused", "The command was refused."), |row| (row.0, row.2))
}

/// 🚫️ The fault of `key`, a refusal key or the code of a composite action or finding.
pub fn refuse(key: &str) -> Fault {
    let (code, english) = entry(key);
    Fault::new(FaultOrigin::App, FaultCode::new(code), english)
}

/// 🗂️ The fault of `key` with the `(name, English, German)` values of its notice's `{name}` placeholders.
pub fn refuse_with(key: &str, values: &[(&str, &str, &str)]) -> Fault {
    let (code, english) = entry(key);
    let message = values.iter().fold(english.to_string(), |text, (name, value, _)| text.replace(&format!("{{{name}}}"), value));
    values.iter().fold(Fault::new(FaultOrigin::App, FaultCode::new(code), message), |fault, (name, english, german)| {
        let fault = fault.with_param(*name, clipped(english));
        if english == german { fault } else { fault.with_param(format!("{name}.de"), clipped(german)) }
    })
}

/// ✂️ A value short enough for one notice.
fn clipped(value: &str) -> &str {
    let mut end = value.len().min(PARAMETER_BYTES);
    while !value.is_char_boundary(end) {
        end -= 1;
    }
    &value[..end]
}

const PARAMETER_BYTES: usize = 400;

/// 📣️ The notices the shell shows for these codes.
pub fn notices() -> &'static [(&'static str, LocalizedLabel)] {
    static NOTICES: LazyLock<Vec<(&'static str, LocalizedLabel)>> = LazyLock::new(|| REFUSALS.iter().map(|(code, _, english, german)| (*code, LocalizedLabel::native(english, german))).collect());
    NOTICES.as_slice()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
