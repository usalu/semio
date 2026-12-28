//! 🚨️ Every refusal a person can see: one fault code per cause with its English and German notice.

use semio_plugin::{Fault, FaultCode, FaultOrigin};
use semio_ui_locale::LocalizedLabel;
use std::sync::LazyLock;

/// 📇️ Fault code, the key a command refuses with, English and German notice.
const REFUSALS: &[(&str, &str, &str, &str)] = &[
    ("gltf.command.a-rrggbb-colour-is-required", "a #rrggbb colour is required", "A #rrggbb colour is required.", "Eine Farbe im Format #rrggbb ist erforderlich."),
    ("gltf.command.a-camera-pose-is-required", "a camera pose is required", "A camera pose is required.", "Eine Kameralage ist erforderlich."),
    ("gltf.command.a-code-is-required", "a code is required", "A code is required.", "Ein Code ist erforderlich."),
    ("gltf.command.a-field-is-required", "a field is required", "A field is required.", "Ein Feld ist erforderlich."),
    ("gltf.command.the-files-of-this-pick-are-incomplete", "the files of this pick are incomplete", "The files of this pick are incomplete.", "Die Auswahl ist unvollständig."),
    ("gltf.command.a-file-is-required", "a file is required", "A file is required.", "Eine Datei ist erforderlich."),
    ("gltf.command.a-material-id-is-required", "a material id is required", "A material id is required.", "Ein Material ist erforderlich."),
    ("gltf.command.a-material-is-required", "a material is required", "A material is required.", "Wählen Sie ein Material."),
    ("gltf.command.a-node-id-is-required", "a node id is required", "A node id is required.", "Ein Knoten ist erforderlich."),
    ("gltf.command.a-node-index-past-u32", "a node index past u32", "A node index past u32.", "Die Knotennummer ist zu groß."),
    ("gltf.command.a-number-is-required", "a number is required", "A number is required.", "Eine Zahl ist erforderlich."),
    ("gltf.command.a-number-of-zero-or-more-is-required", "a number of zero or more is required", "A number of zero or more is required.", "Eine Zahl ab null ist erforderlich."),
    ("gltf.command.a-picture-is-required", "a picture is required", "A picture is required.", "Ein Bild ist erforderlich."),
    ("gltf.command.a-positive-number-is-required", "a positive number is required", "A positive number is required.", "Eine positive Zahl ist erforderlich."),
    ("gltf.command.a-row-is-required", "a row is required", "A row is required.", "Eine Zeile ist erforderlich."),
    ("gltf.command.a-target-is-required", "a target is required", "A target is required.", "Ein Ziel ist erforderlich."),
    ("gltf.command.an-id-is-required", "an id is required", "An id is required.", "Eine Auswahl ist erforderlich."),
    ("gltf.command.the-animation-does-not-exist", "the animation does not exist", "The animation does not exist.", "Die Animation existiert nicht."),
    ("gltf.command.the-camera-does-not-exist", "the camera does not exist", "The camera does not exist.", "Die Kamera existiert nicht."),
    ("gltf.command.the-channel-does-not-exist", "the channel does not exist", "The channel does not exist.", "Der Kanal existiert nicht."),
    ("gltf.command.the-file-is-not-valid-base64", "the file is not valid base64", "The file is not valid base64.", "Die Datei ist nicht lesbar."),
    ("gltf.command.the-files-are-too-large", "the files are too large", "The files are too large.", "Die Dateien sind zu groß."),
    ("gltf.command.the-file-cannot-be-written", "the file cannot be written", "The file cannot be written.", "Die Datei kann nicht geschrieben werden."),
    ("gltf.command.the-light-does-not-exist", "the light does not exist", "The light does not exist.", "Das Licht existiert nicht."),
    ("gltf.command.the-node-does-not-exist", "the node does not exist", "The node does not exist.", "Der Knoten existiert nicht."),
    ("gltf.command.the-number-names-no-entry", "the number names no entry", "The number names no entry.", "Zu dieser Nummer gibt es keinen Eintrag."),
    ("gltf.command.the-number-names-no-texture", "the number names no texture", "The number names no texture.", "Zu dieser Nummer gibt es keine Textur."),
    ("gltf.command.the-sampler-does-not-exist", "the sampler does not exist", "The sampler does not exist.", "Der Sampler existiert nicht."),
    ("gltf.command.the-texture-does-not-exist", "the texture does not exist", "The texture does not exist.", "Die Textur existiert nicht."),
    ("gltf.command.this-entity-cannot-be-renamed-yet", "this entity cannot be renamed yet", "This entity cannot be renamed yet.", "Dieses Element kann noch nicht umbenannt werden."),
    ("gltf.command.this-entity-has-no-editable-fields", "this entity has no editable fields", "This entity has no editable fields.", "Dieses Element hat keine änderbaren Felder."),
    ("gltf.command.unknown-alpha-mode", "unknown alpha mode", "Unknown alpha mode.", "Unbekannter Alphamodus."),
    ("gltf.command.unknown-animation-field", "unknown animation field", "Unknown animation field.", "Unbekanntes Animationsfeld."),
    ("gltf.command.unknown-asset-field", "unknown asset field", "Unknown asset field.", "Unbekanntes Dateifeld."),
    ("gltf.command.unknown-axis", "unknown axis", "Unknown axis.", "Unbekannte Achse."),
    ("gltf.command.unknown-camera-field", "unknown camera field", "Unknown camera field.", "Unbekanntes Kamerafeld."),
    ("gltf.command.unknown-command", "unknown command", "Unknown command.", "Unbekannter Befehl."),
    ("gltf.command.unknown-interpolation", "unknown interpolation", "Unknown interpolation.", "Unbekannte Interpolation."),
    ("gltf.command.unknown-light-field", "unknown light field", "Unknown light field.", "Unbekanntes Lichtfeld."),
    ("gltf.command.unknown-light-kind", "unknown light kind", "Unknown light kind.", "Unbekannte Lichtart."),
    ("gltf.command.unknown-material-field", "unknown material field", "Unknown material field.", "Unbekanntes Materialfeld."),
    ("gltf.command.unknown-sampler-field", "unknown sampler field", "Unknown sampler field.", "Unbekanntes Samplerfeld."),
    ("gltf.command.unknown-shape", "unknown shape", "Unknown shape.", "Unbekannte Form."),
    ("gltf.command.unknown-texture-field", "unknown texture field", "Unknown texture field.", "Unbekanntes Texturfeld."),
    ("gltf.command.unknown-texture-slot", "unknown texture slot", "Unknown texture slot.", "Unbekanntes Texturfach."),
    ("gltf.command.unknown-transform-field", "unknown transform field", "Unknown transform field.", "Unbekanntes Transformationsfeld."),
    ("gltf.command.unknown-view-option-value", "unknown view option value", "Unknown view option value.", "Unbekannter Wert der Ansichtsoption."),
    ("gltf.command.unknown-view-option", "unknown view option", "Unknown view option.", "Unbekannte Ansichtsoption."),
    ("gltf.composite.missing", "gltf.composite.missing", "The addressed entry does not exist.", "Der angesprochene Eintrag existiert nicht."),
    ("gltf.composite.invalid-hierarchy", "gltf.composite.invalid-hierarchy", "The node hierarchy of the file is broken.", "Die Knotenhierarchie der Datei ist fehlerhaft."),
    ("gltf.composite.buffer-unavailable", "gltf.composite.buffer-unavailable", "The data of the file is not loaded, so nothing can be added.", "Die Daten der Datei sind nicht geladen, daher kann nichts hinzugefügt werden."),
    ("gltf.composite.data-size", "gltf.composite.data-size", "The data is empty or too large to embed.", "Die Daten sind leer oder zu groß zum Einbetten."),
    ("gltf.composite.invalid-source", "gltf.composite.invalid-source", "The added file has broken references.", "Die hinzugefügte Datei enthält fehlerhafte Verweise."),
    ("gltf.composite.animation-pointer", "gltf.composite.animation-pointer", "Files with animation pointers cannot be added to a scene.", "Dateien mit Animationszeigern können nicht zu einer Szene hinzugefügt werden."),
    ("gltf.composite.image-format", "gltf.composite.image-format", "Only PNG, JPEG and WebP pictures can be used.", "Es können nur PNG-, JPEG- und WebP-Bilder verwendet werden."),
    ("gltf.composite.animated-shear", "gltf.composite.animated-shear", "Keeping the place in space would shear this animated node.", "Um die Lage zu erhalten, müsste dieser animierte Knoten geschert werden."),
    ("gltf.composite.invalid-size", "gltf.composite.invalid-size", "Sizes must be positive numbers.", "Maße müssen positive Zahlen sein."),
    ("gltf.composite.invalid-light", "gltf.composite.invalid-light", "The light values are out of range.", "Die Lichtwerte liegen außerhalb des gültigen Bereichs."),
    ("gltf.composite.invalid-camera", "gltf.composite.invalid-camera", "The camera values are out of range.", "Die Kamerawerte liegen außerhalb des gültigen Bereichs."),
    ("gltf.composite.singular-parent", "gltf.composite.singular-parent", "A parent has a scale of zero, so the place in space cannot be kept.", "Ein Elternknoten hat die Skalierung null, daher kann die Lage nicht erhalten bleiben."),
    ("gltf.composite.cycle", "gltf.composite.cycle", "A node cannot move below itself.", "Ein Knoten kann nicht unter sich selbst verschoben werden."),
    ("gltf.composite.invalid-transform", "gltf.composite.invalid-transform", "This transform is not valid for the node.", "Diese Transformation ist für den Knoten ungültig."),
    ("gltf.finding.unreadable-primitive", "unreadable-primitive", "The positions or indices cannot be read; the primitive is not shown.", "Positionen oder Indizes sind nicht lesbar; das Primitiv wird nicht angezeigt."),
    ("gltf.finding.too-many-instances", "too-many-instances", "The scene places too many primitives; the rest is not shown.", "Die Szene platziert zu viele Primitive; der Rest wird nicht angezeigt."),
    ("gltf.package.unsafe-path", "package-unsafe-path", "The package contains a path that leaves it.", "Das Paket enthält einen Pfad, der aus ihm hinausführt."),
    ("gltf.package.too-large", "package-too-large", "The package holds too much data.", "Das Paket enthält zu viele Daten."),
    ("gltf.package.duplicate-path", "package-duplicate-path", "Two package files resolve to the same path.", "Zwei Dateien im Paket haben denselben Pfad."),
    ("gltf.package.invalid-archive", "package-invalid-archive", "The archive cannot be read.", "Das Archiv ist nicht lesbar."),
    ("gltf.package.without-document", "package-without-document", "The files contain no .glb or .gltf document.", "Die Dateien enthalten kein .glb- oder .gltf-Dokument."),
    ("gltf.finding.missing-reference", "missing-reference", "The node does not exist.", "Der Knoten existiert nicht."),
    ("gltf.finding.invalid-transform", "invalid-transform", "The transform is not finite.", "Die Transformation ist nicht endlich."),
    ("gltf.finding.singular-parent", "singular-parent", "A parent transform cannot be inverted (zero scale).", "Eine Elterntransformation ist nicht umkehrbar (Skalierung null)."),
    ("gltf.finding.invalid-skin", "invalid-skin", "The skin refers to joints that do not exist or has too many; its meshes are shown undeformed.", "Die Haut verweist auf fehlende oder zu viele Gelenke; ihre Netze werden unverformt angezeigt."),
    ("gltf.finding.invalid-inverse-bind-matrices", "invalid-inverse-bind-matrices", "The inverse bind matrices cannot be read; the skin uses identity matrices.", "Die inversen Bindungsmatrizen sind nicht lesbar; die Haut nutzt Einheitsmatrizen."),
    ("gltf.finding.invalid-animation-channel", "invalid-animation-channel", "The animation channel is inconsistent and is not played.", "Der Animationskanal ist inkonsistent und wird nicht abgespielt."),
    ("gltf.finding.texture-unavailable", "texture-unavailable", "A texture has no readable image and is not shown.", "Eine Textur hat kein lesbares Bild und wird nicht angezeigt."),
    ("gltf.edit.row-missing", "edit row does not exist", "The row does not exist.", "Die Zeile existiert nicht."),
    ("gltf.edit.required-field", "edit field is required", "This field cannot be removed.", "Dieses Feld kann nicht entfernt werden."),
    ("gltf.edit.reference-list", "edit reference list changes members", "A list of references keeps its entries here; add or remove single entries instead.", "Eine Verweisliste behält hier ihre Einträge; fügen Sie einzelne Einträge hinzu oder entfernen Sie sie."),
    ("gltf.edit.matrix-and-transform", "edit node holds matrix and transform", "A node holds either a matrix or position, rotation and scale.", "Ein Knoten hat entweder eine Matrix oder Position, Drehung und Skalierung."),
    ("gltf.edit.buffer-record", "edit buffer record", "A buffer cannot be added as text; its data comes with a file.", "Ein Puffer kann nicht als Text hinzugefügt werden; seine Daten kommen mit einer Datei."),
    ("gltf.edit.pointer", "edit pointer names nothing", "This path names nothing in the file.", "Dieser Pfad benennt nichts in der Datei."),
    ("gltf.edit.value", "edit value does not fit", "The value does not fit this field.", "Der Wert passt nicht zu diesem Feld."),
    ("gltf.command.the-value-is-out-of-range", "the value is out of range", "The value is out of range.", "Der Wert liegt außerhalb des gültigen Bereichs."),
    ("gltf.command.the-far-plane-lies-beyond-the-near-plane", "the far plane lies beyond the near plane", "The far plane lies beyond the near plane.", "Die ferne Ebene liegt hinter der nahen Ebene."),
    ("gltf.command.the-inner-cone-lies-inside-the-outer-cone", "the inner cone lies inside the outer cone", "The inner cone lies inside the outer cone.", "Der innere Kegel liegt innerhalb des äußeren Kegels."),
    ("gltf.command.another-channel-already-animates-that-property-of-the-node", "another channel already animates that property of the node", "Another channel already animates that property of the node.", "Ein anderer Kanal animiert diese Eigenschaft des Knotens bereits."),
    ("gltf.command.a-picture-side-lies-between-1-and-8192-pixels", "a picture side lies between 1 and 8192 pixels", "A picture side lies between 1 and 8192 pixels.", "Eine Bildseite liegt zwischen 1 und 8192 Pixeln."),
    ("gltf.finding.invalid-document", "invalid-document", "The file cannot be read as glTF.", "Die Datei ist nicht als glTF lesbar."),
    ("gltf.command.not-a-whole-number", "a whole number of zero or more is required", "A whole number of zero or more is required.", "Eine ganze Zahl ab null ist erforderlich."),
    ("gltf.command.no-mesh-selected", "select a mesh to assign the material to", "Select a mesh to assign the material to.", "Wählen Sie ein Netz, dem das Material zugewiesen werden soll."),
    ("gltf.command.refused", "refused", "The command was refused.", "Der Befehl wurde abgelehnt."),
];

/// 🚫️ The fault of `key`, a refusal key or the code of a composite action or finding.
pub fn refuse(key: &str) -> Fault {
    let (code, _, english, _) = REFUSALS.iter().find(|row| row.1 == key).or_else(|| REFUSALS.last()).copied().unwrap_or(("gltf.command.refused", "refused", "The command was refused.", "Der Befehl wurde abgelehnt."));
    Fault::new(FaultOrigin::App, FaultCode::new(code), english)
}

/// 📣️ The notices the shell shows for these codes.
pub fn notices() -> &'static [(&'static str, LocalizedLabel)] {
    static NOTICES: LazyLock<Vec<(&'static str, LocalizedLabel)>> = LazyLock::new(|| REFUSALS.iter().map(|(code, _, english, german)| (*code, LocalizedLabel::native(english, german))).collect());
    NOTICES.as_slice()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
