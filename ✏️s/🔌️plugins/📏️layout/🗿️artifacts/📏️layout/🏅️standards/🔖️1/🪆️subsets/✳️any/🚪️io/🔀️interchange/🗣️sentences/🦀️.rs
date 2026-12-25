//! 🗣️ The English and German sentences of every Layout interchange code; a diagnostic becomes a shared [`Notice`].
use super::InterchangeDiagnostic;
use semio_framework_diagnostic::notice::Notice;

const SENTENCES: &[(&str, &str, &str)] = &[
    ("layout.export.card-geometry-only", "a card is written as its outlines without colors or pictures", "eine Karte wird als Umrisse ohne Farben und Bilder geschrieben"),
    ("layout.export.card-outlines", "a card is written as flat outlines", "eine Karte wird als flache Umrisse geschrieben"),
    ("layout.export.card-picture", "a card is written as a picture", "eine Karte wird als Bild geschrieben"),
    ("layout.export.groups-labelled", "frame groups are kept as page labels that other applications do not show as groups", "Rahmengruppen bleiben als Seitenbezeichnung erhalten, die andere Programme nicht als Gruppen anzeigen"),
    ("layout.export.image-dropped", "a linked image is left out of this format", "ein verknüpftes Bild fehlt in diesem Format"),
    ("layout.export.image-placeholder", "a linked image cannot be embedded and is written as a placeholder", "ein verknüpftes Bild kann nicht eingebettet werden und wird als Platzhalter geschrieben"),
    ("layout.export.layers-flattened", "the layers of a page are merged into one layer", "die Ebenen einer Seite werden zu einer Ebene zusammengeführt"),
    ("layout.export.trace", "this format holds a drawing of the pages; frames and styles are not kept", "dieses Format enthält eine Zeichnung der Seiten; Rahmen und Formate bleiben nicht erhalten"),
    ("layout.idml.geometry", "the geometry of an item is approximated", "die Geometrie eines Elements wird angenähert"),
    ("layout.idml.groups-dropped", "the frame groups of a page could not be read", "die Rahmengruppen einer Seite konnten nicht gelesen werden"),
    ("layout.idml.groups-pruned", "frames that were not imported are removed from their groups", "nicht importierte Rahmen wurden aus ihren Gruppen entfernt"),
    ("layout.idml.subset", "only the supported part of IDML is carried", "nur der unterstützte Teil von IDML wird übernommen"),
    ("layout.idml.unsupported-item", "an unsupported page item is left out", "ein nicht unterstütztes Seitenelement wird weggelassen"),
    ("layout.import.drawing-reference", "a JSON file only names its drawings; their content is not part of it", "eine JSON-Datei nennt ihre Zeichnungen nur; deren Inhalt ist nicht enthalten"),
    ("layout.import.dxf-attributes", "DXF colors and line widths are not read; lines are drawn thin and black", "DXF-Farben und -Linienbreiten werden nicht gelesen; Linien werden dünn und schwarz gezeichnet"),
    ("layout.import.image-format", "an image that is not PNG is left out", "ein Bild, das kein PNG ist, wird weggelassen"),
    ("layout.import.paint-simplified", "gradients, dashes, line ends, joins, fill rules and clips are simplified", "Verläufe, Strichmuster, Linienenden, Verbindungen, Füllregeln und Beschnitte werden vereinfacht"),
    ("layout.import.text-size", "a text without a readable size is set at 12 points", "ein Text ohne lesbare Größe wird in 12 Punkt gesetzt"),
    ("layout.pdf.basic-font", "the text is written with a basic PDF font", "der Text wird mit einer PDF-Grundschrift geschrieben"),
    ("layout.pdf.compositing", "blending and transparency groups are not kept", "Mischmodi und Transparenzgruppen bleiben nicht erhalten"),
    ("layout.pdf.editable-projection", "the PDF is read as editable frames; its original structure is not kept", "die PDF wird als bearbeitbare Rahmen gelesen; ihr ursprünglicher Aufbau bleibt nicht erhalten"),
    ("layout.pdf.empty", "the PDF holds nothing that can be edited", "die PDF enthält nichts Bearbeitbares"),
    ("layout.pdf.form-xobject", "a reused PDF form object is left out", "ein wiederverwendetes PDF-Formularobjekt wird weggelassen"),
    ("layout.pdf.image", "a PDF image is left out or approximated", "ein PDF-Bild wird weggelassen oder angenähert"),
    ("layout.pdf.path-order", "drawn paths lie below the frames of their page", "gezeichnete Pfade liegen unter den Rahmen ihrer Seite"),
    ("layout.pdf.rectangle", "a rectangle is approximated", "ein Rechteck wird angenähert"),
    ("layout.pdf.rotated-graphics", "rotated graphics are approximated", "gedrehte Grafiken werden angenähert"),
    ("layout.pdf.text-matrix", "a sheared or scaled text is placed approximately", "ein verzerrter oder skalierter Text wird ungefähr platziert"),
    ("layout.pdf.unmapped-glyph", "a character without a Unicode mapping is lost", "ein Zeichen ohne Unicode-Zuordnung geht verloren"),
    ("layout.step.annotation", "a STEP annotation is not read completely", "eine STEP-Anmerkung wird nicht vollständig gelesen"),
    ("layout.step.draughting", "STEP holds the page geometry and text annotations, not frames or styles", "STEP enthält die Seitengeometrie und Textanmerkungen, keine Rahmen oder Formate"),
    ("layout.step.edge-projection", "a STEP edge is not read", "eine STEP-Kante wird nicht gelesen"),
    ("layout.step.geometry", "a STEP solid is not read", "ein STEP-Körper wird nicht gelesen"),
    ("layout.step.source-schema", "the STEP schema is not checked for conformance", "das STEP-Schema wird nicht auf Konformität geprüft"),
    ("layout.step.xy-projection", "the STEP file is read as its flat XY projection", "die STEP-Datei wird als ebene XY-Projektion gelesen"),
];

/// 🔎️ The sentences of `code`, or the code itself where none are written.
pub fn sentences(code: &str) -> (&str, &str) {
    SENTENCES.iter().find(|(candidate, _, _)| *candidate == code).map_or((code, code), |(_, en, de)| (en, de))
}

/// 📣️ The shared notice of one diagnostic, naming the link or frame it concerns.
pub fn notice(diagnostic: &InterchangeDiagnostic) -> Notice {
    let (en, de) = sentences(&diagnostic.code);
    let params: Vec<(&str, String)> = diagnostic.subject.iter().map(|subject| ("subject", subject.clone())).collect();
    let name = |text: &str| diagnostic.subject.as_ref().map_or_else(|| text.to_string(), |subject| format!("{text} ({subject})"));
    Notice::new(&diagnostic.code, &params, name(en), name(de))
}
