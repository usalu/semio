//! 🗂️ Per-artifact tree specs: which collections of an artifact's own snapshot form its top-level groups (paragraphs, sheets, slides, nodes, entries, frames, rows, layers, topics …), named in English and German, and how XML part trees read — lazily, over the details provider.

use super::*;

type Seg = SnapshotDetailPathSegment;

/// 📚️ Where a group's items live in the snapshot.
#[derive(Clone, Copy, Debug)]
pub enum TreeSource {
    /// 🧱️ A collection at a fixed field path; `chunk` groups its items into ranges of that many.
    Fields { path: &'static [&'static str], chunk: usize },
    /// 🌲️ The children of the element reached from a plain XML root field path by local names.
    XmlRoot { root: &'static [&'static str], descend: &'static [&'static str] },
    /// 📄️ The children of the element reached from one named XML part.
    XmlPart { part: &'static str, descend: &'static [&'static str] },
    /// 🧾️ The members or items of a tagged JSON value (`{kind: object|array|string|number|bool|null, …}`) at a fixed field path.
    Tagged { root: &'static [&'static str] },
    /// 📑️ Every XML part with this path prefix and suffix is an item; its children are the element reached by `descend`.
    XmlPartItems { prefix: &'static str, suffix: &'static str, descend: &'static [&'static str] },
}

/// 🏷️ One top-level group of an artifact tree.
#[derive(Clone, Copy, Debug)]
pub struct TreeGroup {
    pub source: TreeSource,
    pub en: &'static str,
    pub de: &'static str,
    pub icon: &'static str,
    pub item_en: &'static str,
    pub item_de: &'static str,
    /// 🔤️ Fields of an item whose scalar values name it.
    pub label_fields: &'static [&'static str],
}

/// 🏷️ How one XML element name reads: its noun, its icon, whether its text previews and which descendant element's `name` attribute identifies it.
#[derive(Clone, Copy, Debug)]
pub struct TreeXmlName {
    pub local: &'static str,
    pub en: &'static str,
    pub de: &'static str,
    pub icon: &'static str,
    pub preview: bool,
    pub identity_tag: &'static str,
}

/// 🗂️ The whole tree spec of one artifact kind.
#[derive(Clone, Copy, Debug)]
pub struct ArtifactTreeSpec {
    pub kind: &'static str,
    pub title_en: &'static str,
    pub title_de: &'static str,
    pub groups: &'static [TreeGroup],
    pub names: &'static [TreeXmlName],
}

const fn fields(path: &'static [&'static str], en: &'static str, de: &'static str, icon: &'static str, item_en: &'static str, item_de: &'static str, label_fields: &'static [&'static str]) -> TreeGroup {
    TreeGroup { source: TreeSource::Fields { path, chunk: 0 }, en, de, icon, item_en, item_de, label_fields }
}

const fn chunked(path: &'static [&'static str], chunk: usize, en: &'static str, de: &'static str, icon: &'static str, item_en: &'static str, item_de: &'static str, label_fields: &'static [&'static str]) -> TreeGroup {
    TreeGroup { source: TreeSource::Fields { path, chunk }, en, de, icon, item_en, item_de, label_fields }
}

const fn name(local: &'static str, en: &'static str, de: &'static str, icon: &'static str, preview: bool, identity_tag: &'static str) -> TreeXmlName {
    TreeXmlName { local, en, de, icon, preview, identity_tag }
}

const NONE: &[&str] = &[];
const NAMED: &[&str] = &["name"];
/// 🏷️ Names an item of an externally tagged enum by its variant key.
const VARIANT: &[&str] = &["@variant"];

const DOCX_NAMES: &[TreeXmlName] = &[
    name("p", "Paragraph", "Absatz", "align-left", true, ""),
    name("tbl", "Table", "Tabelle", "table-2", false, ""),
    name("tr", "Table row", "Tabellenzeile", "list", false, ""),
    name("tc", "Table cell", "Tabellenzelle", "square", true, ""),
    name("r", "Run", "Textlauf", "type", true, ""),
    name("hyperlink", "Hyperlink", "Hyperlink", "link", true, ""),
    name("bookmarkStart", "Bookmark", "Textmarke", "tags", false, ""),
    name("sectPr", "Section properties", "Abschnittseigenschaften", "settings-2", false, ""),
    name("sdt", "Content control", "Inhaltssteuerelement", "forms", true, ""),
    name("drawing", "Drawing", "Zeichnung", "image", false, ""),
    name("t", "Text", "Text", "type", true, ""),
];
const XLSX_NAMES: &[TreeXmlName] = &[
    name("row", "Row", "Zeile", "list", false, ""),
    name("c", "Cell", "Zelle", "square", false, ""),
    name("v", "Value", "Wert", "hash", true, ""),
    name("f", "Formula", "Formel", "sigma", true, ""),
    name("is", "Inline text", "Eingebetteter Text", "type", true, ""),
];
const PPTX_NAMES: &[TreeXmlName] = &[
    name("sp", "Shape", "Form", "shapes", true, "cNvPr"),
    name("pic", "Picture", "Bild", "image", false, "cNvPr"),
    name("graphicFrame", "Graphic frame", "Grafikrahmen", "layout", false, "cNvPr"),
    name("grpSp", "Group", "Gruppe", "folder", false, "cNvPr"),
    name("cxnSp", "Connector", "Verbinder", "link", false, "cNvPr"),
    name("txBody", "Text body", "Textkörper", "align-left", true, ""),
    name("p", "Paragraph", "Absatz", "align-left", true, ""),
    name("r", "Run", "Textlauf", "type", true, ""),
];
const SVG_NAMES: &[TreeXmlName] = &[
    name("g", "Group", "Gruppe", "folder", false, ""),
    name("path", "Path", "Pfad", "pen-tool", false, ""),
    name("rect", "Rectangle", "Rechteck", "square", false, ""),
    name("circle", "Circle", "Kreis", "circle", false, ""),
    name("text", "Text", "Text", "type", true, ""),
    name("defs", "Definitions", "Definitionen", "library", false, ""),
    name("image", "Image", "Bild", "image", false, ""),
];

const SPECS: &[ArtifactTreeSpec] = &[
    ArtifactTreeSpec {
        kind: "docx",
        title_en: "Document",
        title_de: "Dokument",
        groups: &[TreeGroup { source: TreeSource::XmlPart { part: "word/document.xml", descend: &["body"] }, en: "Content", de: "Inhalt", icon: "file-text", item_en: "Block", item_de: "Block", label_fields: NONE }],
        names: DOCX_NAMES,
    },
    ArtifactTreeSpec {
        kind: "xlsx",
        title_en: "Workbook",
        title_de: "Arbeitsmappe",
        groups: &[TreeGroup { source: TreeSource::XmlPartItems { prefix: "xl/worksheets/", suffix: ".xml", descend: &["sheetData"] }, en: "Sheets", de: "Tabellenblätter", icon: "file-spreadsheet", item_en: "Sheet", item_de: "Blatt", label_fields: NONE }],
        names: XLSX_NAMES,
    },
    ArtifactTreeSpec {
        kind: "pptx",
        title_en: "Presentation",
        title_de: "Präsentation",
        groups: &[TreeGroup { source: TreeSource::XmlPartItems { prefix: "ppt/slides/", suffix: ".xml", descend: &["cSld", "spTree"] }, en: "Slides", de: "Folien", icon: "layout", item_en: "Slide", item_de: "Folie", label_fields: NONE }],
        names: PPTX_NAMES,
    },
    ArtifactTreeSpec { kind: "svg", title_en: "Drawing", title_de: "Zeichnung", groups: &[TreeGroup { source: TreeSource::XmlRoot { root: &["doc", "root"], descend: &[] }, en: "Elements", de: "Elemente", icon: "file-code", item_en: "Element", item_de: "Element", label_fields: NONE }], names: SVG_NAMES },
    ArtifactTreeSpec { kind: "xml", title_en: "Document", title_de: "Dokument", groups: &[TreeGroup { source: TreeSource::XmlRoot { root: &["doc", "root"], descend: &[] }, en: "Elements", de: "Elemente", icon: "file-code", item_en: "Element", item_de: "Element", label_fields: NONE }], names: &[] },
    ArtifactTreeSpec { kind: "html", title_en: "Page", title_de: "Seite", groups: &[TreeGroup { source: TreeSource::XmlRoot { root: &["root"], descend: &[] }, en: "Elements", de: "Elemente", icon: "file-code", item_en: "Element", item_de: "Element", label_fields: NONE }], names: &[] },
    ArtifactTreeSpec { kind: "zip", title_en: "Archive", title_de: "Archiv", groups: &[fields(&["entries"], "Entries", "Einträge", "file-archive", "Entry", "Eintrag", NAMED)], names: &[] },
    ArtifactTreeSpec { kind: "gif", title_en: "Animation", title_de: "Animation", groups: &[fields(&["frames"], "Frames", "Einzelbilder", "image", "Frame", "Einzelbild", NONE), fields(&["appExtensions"], "Extensions", "Erweiterungen", "plug", "Extension", "Erweiterung", NONE), fields(&["comments"], "Comments", "Kommentare", "message-square", "Comment", "Kommentar", NONE)], names: &[] },
    ArtifactTreeSpec { kind: "csv", title_en: "Table", title_de: "Tabelle", groups: &[chunked(&["records"], 100, "Rows", "Zeilen", "table-2", "Row", "Zeile", NONE)], names: &[] },
    ArtifactTreeSpec { kind: "tsv", title_en: "Table", title_de: "Tabelle", groups: &[chunked(&["records"], 100, "Rows", "Zeilen", "table-2", "Row", "Zeile", NONE)], names: &[] },
    ArtifactTreeSpec { kind: "txt", title_en: "Text", title_de: "Text", groups: &[chunked(&["lines"], 200, "Lines", "Zeilen", "align-left", "Line", "Zeile", NONE)], names: &[] },
    ArtifactTreeSpec { kind: "md", title_en: "Document", title_de: "Dokument", groups: &[fields(&["blocks"], "Blocks", "Blöcke", "file-text", "Block", "Block", &["kind", "level"])], names: &[] },
    ArtifactTreeSpec {
        kind: "gltf",
        title_en: "Scene",
        title_de: "Szene",
        groups: &[
            fields(&["document", "scenes"], "Scenes", "Szenen", "layers", "Scene", "Szene", NAMED),
            fields(&["document", "nodes"], "Nodes", "Knoten", "box", "Node", "Knoten", NAMED),
            fields(&["document", "meshes"], "Meshes", "Netze", "shapes", "Mesh", "Netz", NAMED),
            fields(&["document", "materials"], "Materials", "Materialien", "paint-bucket", "Material", "Material", NAMED),
            fields(&["document", "textures"], "Textures", "Texturen", "image", "Texture", "Textur", NAMED),
        ],
        names: &[],
    },
    ArtifactTreeSpec { kind: "obj", title_en: "Model", title_de: "Modell", groups: &[fields(&["objects"], "Objects", "Objekte", "box", "Object", "Objekt", NAMED), fields(&["groups"], "Groups", "Gruppen", "folder", "Group", "Gruppe", NAMED), fields(&["usemtl"], "Materials", "Materialien", "paint-bucket", "Range", "Bereich", &["material"])], names: &[] },
    ArtifactTreeSpec { kind: "stl", title_en: "Model", title_de: "Modell", groups: &[chunked(&["triangles"], 500, "Triangles", "Dreiecke", "triangle", "Triangle", "Dreieck", NONE)], names: &[] },
    ArtifactTreeSpec { kind: "ply", title_en: "Model", title_de: "Modell", groups: &[fields(&["elements"], "Elements", "Elemente", "shapes", "Element", "Element", NAMED)], names: &[] },
    ArtifactTreeSpec { kind: "dxf", title_en: "Drawing", title_de: "Zeichnung", groups: &[fields(&["tables", "layers"], "Layers", "Layer", "layers", "Layer", "Layer", NAMED), fields(&["blocks"], "Blocks", "Blöcke", "box", "Block", "Block", NAMED), chunked(&["entities"], 100, "Entities", "Objekte", "shapes", "Entity", "Objekt", VARIANT)], names: &[] },
    ArtifactTreeSpec { kind: "dwg", title_en: "Drawing", title_de: "Zeichnung", groups: &[fields(&["drawing", "layers"], "Layers", "Layer", "layers", "Layer", "Layer", NAMED), chunked(&["drawing", "objects"], 100, "Objects", "Objekte", "shapes", "Object", "Objekt", &["className", "handle"])], names: &[] },
    ArtifactTreeSpec { kind: "bcf", title_en: "Issues", title_de: "Themen", groups: &[fields(&["topics"], "Topics", "Themen", "message-square", "Topic", "Thema", &["title"])], names: &[] },
    ArtifactTreeSpec {
        kind: "pdf",
        title_en: "Document",
        title_de: "Dokument",
        groups: &[
            fields(&["pages"], "Pages", "Seiten", "file-text", "Page", "Seite", NONE),
            fields(&["outlines"], "Outline", "Gliederung", "list-tree", "Entry", "Eintrag", &["title"]),
            fields(&["fonts"], "Fonts", "Schriften", "type", "Font", "Schrift", &["id", "kind"]),
            fields(&["images"], "Images", "Bilder", "image", "Image", "Bild", &["id"]),
        ],
        names: &[],
    },
    ArtifactTreeSpec { kind: "las", title_en: "Point cloud", title_de: "Punktwolke", groups: &[fields(&["vlrs"], "Records", "Datensätze", "list", "Record", "Datensatz", &["userId", "recordId"]), chunked(&["points"], 1000, "Points", "Punkte", "circle-dot", "Point", "Punkt", NONE)], names: &[] },
    ArtifactTreeSpec { kind: "mp3", title_en: "Audio", title_de: "Audio", groups: &[chunked(&["frames"], 500, "Frames", "Frames", "list", "Frame", "Frame", NONE)], names: &[] },
    ArtifactTreeSpec { kind: "mp4", title_en: "Video", title_de: "Video", groups: &[fields(&["tracks"], "Tracks", "Spuren", "file-video", "Track", "Spur", &["trackId"])], names: &[] },
    ArtifactTreeSpec { kind: "avi", title_en: "Video", title_de: "Video", groups: &[fields(&["streams"], "Streams", "Ströme", "file-video", "Stream", "Strom", NONE), fields(&["unknownChunks"], "Other chunks", "Weitere Chunks", "list", "Chunk", "Chunk", &["fourcc"])], names: &[] },
    ArtifactTreeSpec { kind: "wav", title_en: "Audio", title_de: "Audio", groups: &[fields(&["otherChunks"], "Chunks", "Chunks", "list", "Chunk", "Chunk", &["fourcc"])], names: &[] },
    ArtifactTreeSpec { kind: "tiff", title_en: "Image", title_de: "Bild", groups: &[fields(&["ifds"], "Images", "Bilder", "image", "Image", "Bild", NONE)], names: &[] },
    ArtifactTreeSpec { kind: "epw", title_en: "Weather", title_de: "Wetter", groups: &[chunked(&["records"], 24, "Days", "Tage", "calendar-days", "Day", "Tag", NONE)], names: &[] },
    ArtifactTreeSpec { kind: "json", title_en: "Value", title_de: "Wert", groups: &[TreeGroup { source: TreeSource::Tagged { root: &["value"] }, en: "Members", de: "Elemente", icon: "list-tree", item_en: "Item", item_de: "Eintrag", label_fields: NONE }], names: &[] },
    ArtifactTreeSpec { kind: "idml", title_en: "Publication", title_de: "Publikation", groups: &[fields(&["parts"], "Parts", "Teile", "file-code", "Part", "Teil", &["path"])], names: &[] },
    ArtifactTreeSpec { kind: "semio/drawing", title_en: "Drawing", title_de: "Zeichnung", groups: &[fields(&["layers"], "Layers", "Ebenen", "layers", "Layer", "Ebene", NONE), fields(&["styles"], "Styles", "Stile", "palette", "Style", "Stil", NONE)], names: &[] },
    ArtifactTreeSpec { kind: "semio/flow", title_en: "Flow", title_de: "Fluss", groups: &[fields(&["nodes"], "Nodes", "Knoten", "box", "Node", "Knoten", NONE), fields(&["edges"], "Edges", "Kanten", "link", "Edge", "Kante", NONE)], names: &[] },
    ArtifactTreeSpec { kind: "semio/animation", title_en: "Animation", title_de: "Animation", groups: &[fields(&["timelines"], "Timelines", "Zeitleisten", "list", "Timeline", "Zeitleiste", NONE)], names: &[] },
    ArtifactTreeSpec { kind: "semio/video", title_en: "Video", title_de: "Video", groups: &[fields(&["streams"], "Streams", "Ströme", "file-video", "Stream", "Strom", NONE)], names: &[] },
    ArtifactTreeSpec { kind: "semio/model", title_en: "Model", title_de: "Modell", groups: &[fields(&["spatial"], "Spatial structure", "Raumstruktur", "building", "Node", "Knoten", NONE), fields(&["elements"], "Elements", "Elemente", "box", "Element", "Element", NONE), fields(&["relations"], "Relations", "Beziehungen", "link", "Relation", "Beziehung", NONE)], names: &[] },
    ArtifactTreeSpec { kind: "semio/table", title_en: "Table", title_de: "Tabelle", groups: &[fields(&["columns"], "Columns", "Spalten", "columns", "Column", "Spalte", NONE), chunked(&["rows"], 100, "Rows", "Zeilen", "table-2", "Row", "Zeile", NONE)], names: &[] },
    ArtifactTreeSpec { kind: "semio/cad", title_en: "Drawing", title_de: "Zeichnung", groups: &[fields(&["layers"], "Layers", "Layer", "layers", "Layer", "Layer", NONE), fields(&["blocks"], "Blocks", "Blöcke", "box", "Block", "Block", NONE), chunked(&["entities"], 100, "Entities", "Objekte", "shapes", "Entity", "Objekt", NONE)], names: &[] },
    ArtifactTreeSpec { kind: "semio/document", title_en: "Document", title_de: "Dokument", groups: &[fields(&["blocks"], "Blocks", "Blöcke", "file-text", "Block", "Block", NONE), fields(&["styles"], "Styles", "Stile", "palette", "Style", "Stil", NONE), fields(&["images"], "Images", "Bilder", "image", "Image", "Bild", NONE)], names: &[] },
    ArtifactTreeSpec { kind: "semio/presentation", title_en: "Presentation", title_de: "Präsentation", groups: &[fields(&["slides"], "Slides", "Folien", "layout", "Slide", "Folie", NONE), fields(&["layouts"], "Layouts", "Layouts", "layout-grid", "Layout", "Layout", NONE), fields(&["masters"], "Masters", "Master", "library", "Master", "Master", NONE)], names: &[] },
    ArtifactTreeSpec { kind: "semio/audio", title_en: "Audio", title_de: "Audio", groups: &[fields(&["channels"], "Channels", "Kanäle", "list", "Channel", "Kanal", NONE), fields(&["tags"], "Tags", "Metadaten", "tags", "Tag", "Eintrag", NONE)], names: &[] },
    ArtifactTreeSpec { kind: "semio/value", title_en: "Value", title_de: "Wert", groups: &[chunked(&["nodes"], 100, "Nodes", "Knoten", "list-tree", "Node", "Knoten", NONE)], names: &[] },
    ArtifactTreeSpec { kind: "semio/text", title_en: "Text", title_de: "Text", groups: &[chunked(&["runs"], 100, "Runs", "Textläufe", "type", "Run", "Lauf", NONE)], names: &[] },
    ArtifactTreeSpec { kind: "semio/mesh", title_en: "Model", title_de: "Modell", groups: &[fields(&["meshes"], "Meshes", "Netze", "shapes", "Mesh", "Netz", NONE), fields(&["materials"], "Materials", "Materialien", "paint-bucket", "Material", "Material", NONE), fields(&["textures"], "Textures", "Texturen", "image", "Texture", "Textur", NONE)], names: &[] },
    ArtifactTreeSpec { kind: "semio/graph", title_en: "Graph", title_de: "Graph", groups: &[fields(&["nodes"], "Nodes", "Knoten", "box", "Node", "Knoten", NONE), fields(&["edges"], "Edges", "Kanten", "link", "Edge", "Kante", NONE)], names: &[] },
    ArtifactTreeSpec { kind: "semio/image", title_en: "Image", title_de: "Bild", groups: &[fields(&["frames"], "Frames", "Einzelbilder", "image", "Frame", "Einzelbild", NONE), fields(&["metadata"], "Metadata", "Metadaten", "tags", "Entry", "Eintrag", NONE)], names: &[] },
    ArtifactTreeSpec { kind: "semio/brep", title_en: "Solid model", title_de: "Volumenmodell", groups: &[fields(&["solids"], "Solids", "Volumenkörper", "box", "Solid", "Körper", NONE), fields(&["shells"], "Shells", "Schalen", "layers", "Shell", "Schale", NONE), chunked(&["faces"], 100, "Faces", "Flächen", "square", "Face", "Fläche", NONE), chunked(&["edges"], 100, "Edges", "Kanten", "minus", "Edge", "Kante", NONE), chunked(&["vertices"], 100, "Vertices", "Ecken", "circle", "Vertex", "Ecke", NONE)], names: &[] },
    ArtifactTreeSpec { kind: "semio/kit", title_en: "Kit", title_de: "Baukasten", groups: &[fields(&["types"], "Types", "Typen", "component", "Type", "Typ", NONE), fields(&["designs"], "Designs", "Entwürfe", "layout", "Design", "Entwurf", NONE), fields(&["objects"], "Objects", "Objekte", "box", "Object", "Objekt", NONE), fields(&["models"], "Models", "Modelle", "shapes", "Model", "Modell", NONE), fields(&["representations"], "Representations", "Darstellungen", "image", "Representation", "Darstellung", NONE)], names: &[] },
    ArtifactTreeSpec { kind: "step", title_en: "Model", title_de: "Modell", groups: &[chunked(&["entities"], 200, "Entities", "Entitäten", "box", "Entity", "Entität", &["name", "id"])], names: &[] },
];

/// 📚️ Every artifact tree spec, in table order.
pub fn artifact_tree_specs() -> &'static [ArtifactTreeSpec] {
    SPECS
}

/// 🗂️ The tree spec for the artifact kind a controller id names (`s.stdio.<kind>@…`), if the kind has one.
pub fn artifact_tree_spec_for(controller_id: &str) -> Option<&'static ArtifactTreeSpec> {
    let rest = controller_id.strip_prefix("s.stdio.")?;
    let kind = rest.split('@').next()?;
    let key = if kind == "semio" { format!("semio/{}", rest.split_once('/')?.1.split('#').next()?) } else { kind.to_string() };
    SPECS.iter().find(|spec| spec.kind == key)
}

fn local(value: &str) -> &str {
    value.rsplit(':').next().unwrap_or(value)
}

const KEY_SCAN: usize = 256;
const DESCRIPTION_CLIP: usize = 48;
const SIBLING_SCAN: usize = 1 << 20;
const CHILD_SCAN: usize = 512;
const PREVIEW_DEPTH: usize = 5;
const PART_SCAN: usize = 4096;

/// 🔗️ An XML element: a plain nested value, or a node of the retained arena, whose tagged variant fields are named in snake_case (the derive only camel-cases a container's own fields, never an enum variant's).
#[derive(Clone, Debug)]
enum XmlRef {
    Plain(Vec<Seg>),
    Arena { document: Vec<Seg>, node: usize },
}

/// 🧬️ The spec adapter: the artifact's own groups over the generic provider walk, with XML trees read through plain or arena element references.
pub struct SpecArtifactTree<'a, P: SnapshotDetailsProvider + ?Sized> {
    provider: &'a P,
    spec: &'static ArtifactTreeSpec,
    inner: ProviderArtifactTree<'a, P>,
}

impl<'a, P: SnapshotDetailsProvider + ?Sized> SpecArtifactTree<'a, P> {
    pub fn new(provider: &'a P, spec: &'static ArtifactTreeSpec) -> Self {
        Self { provider, spec, inner: ProviderArtifactTree::new(provider).titled(spec.title_en, spec.title_de) }
    }

    fn key_in(&self, at: &[Seg], wanted: &str) -> Option<(usize, String)> {
        if !matches!(self.provider.value(at), Some(SnapshotDetailValue::Object)) {
            return None;
        }
        (0..self.provider.child_count(at).min(KEY_SCAN)).find_map(|index| self.provider.object_key(at, index).filter(|key| key == wanted).map(|key| (index, key)))
    }

    fn field_path(&self, path: &[&str]) -> Option<(Vec<usize>, Vec<Seg>)> {
        let mut at = Vec::new();
        let mut indices = Vec::new();
        for step in path {
            let (index, key) = self.key_in(&at, step)?;
            indices.push(index);
            at.push(Seg::Key(key));
        }
        Some((indices, at))
    }

    fn text_at(&self, at: &[Seg], names: &[&str]) -> Option<String> {
        let mut at = at.to_vec();
        for name in names {
            let (_, key) = self.key_in(&at, name)?;
            at.push(Seg::Key(key));
        }
        match self.provider.value(&at)? {
            SnapshotDetailValue::String(value) => Some(value),
            SnapshotDetailValue::Number(Number::UInt(value)) => Some(value.to_string()),
            SnapshotDetailValue::Number(Number::Int(value)) => Some(value.to_string()),
            SnapshotDetailValue::Number(Number::Float(value)) => Some(value.to_string()),
            SnapshotDetailValue::Bool(value) => Some(value.to_string()),
            _ => None,
        }
    }

    fn number_at(&self, at: &[Seg]) -> Option<usize> {
        match self.provider.value(at)? {
            SnapshotDetailValue::Number(Number::UInt(value)) => usize::try_from(value).ok(),
            SnapshotDetailValue::Number(Number::Int(value)) => usize::try_from(value).ok(),
            _ => None,
        }
    }

    fn at_key(&self, at: &[Seg], key: &str) -> Vec<Seg> {
        let mut next = at.to_vec();
        next.push(Seg::Key(key.into()));
        next
    }

    fn at_index(at: &[Seg], index: usize) -> Vec<Seg> {
        let mut next = at.to_vec();
        next.push(Seg::Index(index));
        next
    }

    fn visible(&self) -> Vec<usize> {
        (0..self.spec.groups.len()).filter(|index| self.group_exists(&self.spec.groups[*index])).collect()
    }

    fn group_exists(&self, group: &TreeGroup) -> bool {
        match group.source {
            TreeSource::Fields { path, .. } => self.field_path(path).is_some_and(|(_, at)| self.provider.child_count(&at) > 0),
            TreeSource::Tagged { root } => self.field_path(root).is_some_and(|(_, at)| self.tagged_count(&at) > 0),
            TreeSource::XmlRoot { root, descend } => self.field_path(root).and_then(|(_, at)| self.descend(XmlRef::Plain(at), descend)).is_some(),
            TreeSource::XmlPart { part, descend } => self.part_root(part).and_then(|root| self.descend(root, descend)).is_some(),
            TreeSource::XmlPartItems { prefix, suffix, .. } => !self.parts(prefix, suffix).is_empty(),
        }
    }

    fn parts_path(&self) -> Option<Vec<Seg>> {
        self.key_in(&[], "xmlParts").map(|(_, key)| vec![Seg::Key(key)])
    }

    fn parts(&self, prefix: &str, suffix: &str) -> Vec<(usize, String)> {
        let Some(parts) = self.parts_path() else { return Vec::new() };
        let mut found: Vec<(usize, String)> = (0..self.provider.child_count(&parts).min(PART_SCAN))
            .filter_map(|index| {
                let path = self.text_at(&Self::at_index(&parts, index), &["path"])?;
                let trimmed = path.trim_start_matches('/');
                (trimmed.starts_with(prefix) && trimmed.ends_with(suffix)).then(|| (index, trimmed.to_string()))
            })
            .collect();
        found.sort_by_key(|(_, path)| {
            let digits: String = path.chars().filter(char::is_ascii_digit).collect();
            (digits.parse::<u64>().unwrap_or(u64::MAX), path.clone())
        });
        found
    }

    fn part_root(&self, part_path: &str) -> Option<XmlRef> {
        let (index, _) = self.parts(part_path, "").into_iter().find(|(_, path)| path == part_path)?;
        self.document_root(&Self::at_index(&self.parts_path()?, index))
    }

    fn document_root(&self, part: &[Seg]) -> Option<XmlRef> {
        let (_, key) = self.key_in(part, "document")?;
        let document = self.at_key(part, &key);
        if self.key_in(&document, "nodes").is_some() {
            let (_, root_key) = self.key_in(&document, "root")?;
            let node = self.number_at(&self.at_key(&document, &root_key))?;
            return Some(XmlRef::Arena { document, node });
        }
        let (_, root_key) = self.key_in(&document, "root")?;
        let root = self.at_key(&document, &root_key);
        matches!(self.provider.value(&root), Some(SnapshotDetailValue::Object)).then_some(XmlRef::Plain(root))
    }

    fn arena_node(&self, document: &[Seg], node: usize) -> Vec<Seg> {
        Self::at_index(&self.at_key(document, "nodes"), node)
    }

    fn arena_value(&self, document: &[Seg], node: usize) -> Vec<Seg> {
        self.at_key(&self.arena_node(document, node), "value")
    }

    fn xml_string(&self, x: &XmlRef, field: &str) -> Option<String> {
        let at = match x {
            XmlRef::Plain(at) => at.clone(),
            XmlRef::Arena { document, node } => self.arena_value(document, *node),
        };
        match self.provider.value(&self.at_key(&at, field))? {
            SnapshotDetailValue::String(value) => Some(value),
            _ => None,
        }
    }

    fn xml_kind(&self, x: &XmlRef) -> Option<String> {
        self.xml_string(x, "kind")
    }

    fn xml_name(&self, x: &XmlRef) -> Option<String> {
        self.xml_string(x, "name")
    }

    fn xml_attribute(&self, x: &XmlRef, wanted: &str) -> Option<String> {
        match x {
            XmlRef::Plain(at) => {
                let attrs = [self.at_key(at, "attrs"), self.at_key(at, "attributes")].into_iter().find(|path| self.provider.value(path).is_some())?;
                (0..self.provider.child_count(&attrs).min(CHILD_SCAN)).find_map(|index| {
                    let attribute = Self::at_index(&attrs, index);
                    (self.text_at(&attribute, &["name"]).as_deref().map(local) == Some(wanted)).then(|| self.text_at(&attribute, &["value"])).flatten()
                })
            }
            XmlRef::Arena { document, node } => {
                let value = self.arena_value(document, *node);
                let first = self.number_at(&self.at_key(&value, "first_attribute"))?;
                let count = self.number_at(&self.at_key(&value, "attribute_count"))?;
                let attributes = self.at_key(document, "attributes");
                (first..first + count.min(CHILD_SCAN)).find_map(|index| {
                    let attribute = Self::at_index(&attributes, index);
                    (self.text_at(&attribute, &["name"]).as_deref().map(local) == Some(wanted)).then(|| self.text_at(&attribute, &["value"])).flatten()
                })
            }
        }
    }

    fn child_count(&self, x: &XmlRef) -> usize {
        match x {
            XmlRef::Plain(at) => {
                let children = self.at_key(at, "children");
                if matches!(self.provider.value(&children), Some(SnapshotDetailValue::Array)) {
                    self.provider.child_count(&children)
                } else {
                    0
                }
            }
            XmlRef::Arena { document, node } => {
                let Some(mut next) = self.number_at(&self.at_key(&self.arena_value(document, *node), "first_child")) else { return 0 };
                let mut count = 1;
                while count < SIBLING_SCAN {
                    match self.number_at(&self.at_key(&self.arena_node(document, next), "nextSibling")) {
                        Some(sibling) => {
                            next = sibling;
                            count += 1;
                        }
                        None => break,
                    }
                }
                count
            }
        }
    }

    fn child(&self, x: &XmlRef, index: usize) -> Option<XmlRef> {
        match x {
            XmlRef::Plain(at) => {
                let child = Self::at_index(&self.at_key(at, "children"), index);
                self.provider.value(&child)?;
                Some(XmlRef::Plain(child))
            }
            XmlRef::Arena { document, node } => {
                let mut next = self.number_at(&self.at_key(&self.arena_value(document, *node), "first_child"))?;
                for _ in 0..index {
                    next = self.number_at(&self.at_key(&self.arena_node(document, next), "nextSibling"))?;
                }
                Some(XmlRef::Arena { document: document.clone(), node: next })
            }
        }
    }

    fn descend(&self, mut x: XmlRef, names: &[&str]) -> Option<XmlRef> {
        for wanted in names {
            let count = self.child_count(&x).min(CHILD_SCAN);
            x = (0..count).find_map(|index| {
                let child = self.child(&x, index)?;
                (self.xml_name(&child).as_deref().map(local) == Some(wanted)).then_some(child)
            })?;
        }
        Some(x)
    }

    fn preview(&self, x: &XmlRef, visits: &mut usize, depth: usize, out: &mut String) {
        if *visits == 0 || depth > PREVIEW_DEPTH || out.chars().count() > 60 {
            return;
        }
        *visits -= 1;
        if let Some(kind) = self.xml_kind(x) {
            if kind == "text" || kind.eq_ignore_ascii_case("cdata") {
                if let Some(text) = self.xml_string(x, "text") {
                    out.push_str(text.trim());
                    out.push(' ');
                }
                return;
            }
        }
        for index in 0..self.child_count(x).min(8) {
            if let Some(child) = self.child(x, index) {
                self.preview(&child, visits, depth + 1, out);
            }
        }
    }

    fn identity(&self, x: &XmlRef, tag: &str, depth: usize) -> Option<String> {
        if depth > 3 {
            return None;
        }
        for index in 0..self.child_count(x).min(8) {
            let child = self.child(x, index)?;
            if self.xml_name(&child).as_deref().map(local) == Some(tag) {
                return self.xml_attribute(&child, "name");
            }
            if let Some(found) = self.identity(&child, tag, depth + 1) {
                return Some(found);
            }
        }
        None
    }

    fn xml_row(&self, x: &XmlRef, locale: Locale) -> Option<ArtifactTreeRow> {
        let kind = self.xml_kind(x).unwrap_or_default();
        if kind != "element" {
            let label = match kind.as_str() {
                "comment" => artifact_tree_say(locale, "Comment", "Kommentar"),
                _ => artifact_tree_say(locale, "Text", "Text"),
            };
            return Some(ArtifactTreeRow { label: label.into(), description: self.xml_string(x, "text"), icon: "file-text" });
        }
        let raw = self.xml_name(x)?;
        let known = self.spec.names.iter().find(|entry| entry.local == local(&raw));
        let mut label = known.map_or_else(|| local(&raw).to_string(), |entry| artifact_tree_say(locale, entry.en, entry.de).to_string());
        let identity = ["name", "r", "id"].iter().find_map(|attribute| self.xml_attribute(x, attribute)).or_else(|| known.filter(|entry| !entry.identity_tag.is_empty()).and_then(|entry| self.identity(x, entry.identity_tag, 0)));
        if let Some(identity) = identity {
            label = format!("{label} [{identity}]");
        }
        if known.is_some_and(|entry| entry.preview) {
            let mut text = String::new();
            self.preview(x, &mut 40, 0, &mut text);
            if !text.trim().is_empty() {
                label = format!("{label} · {}", text.trim());
            }
        }
        let children = self.child_count(x);
        let description = (children > 0).then(|| format!("{children} {}", artifact_tree_say(locale, if children == 1 { "item" } else { "items" }, if children == 1 { "Eintrag" } else { "Einträge" })));
        Some(ArtifactTreeRow { label, description, icon: known.map_or("file-code", |entry| entry.icon) })
    }

    fn xml_group_base(&self, group: &TreeGroup) -> Option<XmlRef> {
        match group.source {
            TreeSource::XmlRoot { root, descend } => self.descend(XmlRef::Plain(self.field_path(root)?.1), descend),
            TreeSource::XmlPart { part, descend } => self.descend(self.part_root(part)?, descend),
            _ => None,
        }
    }

    fn xml_at(&self, group: &TreeGroup, rest: &[usize]) -> Option<XmlRef> {
        let (mut x, rest) = match group.source {
            TreeSource::XmlPartItems { prefix, suffix, descend } => {
                let (index, _) = self.parts(prefix, suffix).into_iter().nth(*rest.first()?)?;
                let root = self.document_root(&Self::at_index(&self.parts_path()?, index))?;
                (self.descend(root, descend)?, &rest[1..])
            }
            _ => (self.xml_group_base(group)?, rest),
        };
        for index in rest {
            x = self.child(&x, *index)?;
        }
        Some(x)
    }

    fn child_len(&self, at: &[Seg]) -> usize {
        if matches!(self.provider.value(at), Some(SnapshotDetailValue::Array)) {
            self.provider.child_count(at)
        } else {
            0
        }
    }

    fn tagged_count(&self, node: &[Seg]) -> usize {
        match self.text_at(node, &["kind"]).as_deref() {
            Some("object") => self.child_len(&self.at_key(node, "members")),
            Some("array") => self.child_len(&self.at_key(node, "items")),
            _ => 0,
        }
    }

    fn tagged_child(&self, node: &[Seg], index: usize) -> Option<(Vec<Seg>, Option<String>)> {
        match self.text_at(node, &["kind"]).as_deref()? {
            "object" => {
                let member = Self::at_index(&self.at_key(node, "members"), index);
                Some((self.at_key(&member, "value"), Some(self.text_at(&member, &["key"])?)))
            }
            "array" => Some((Self::at_index(&self.at_key(node, "items"), index), None)),
            _ => None,
        }
    }

    fn tagged_at(&self, root: &[&str], rest: &[usize]) -> Option<(Vec<Seg>, Option<String>, usize)> {
        let mut node = self.field_path(root)?.1;
        let (mut key, mut ordinal) = (None, 0);
        for index in rest {
            let (next, member) = self.tagged_child(&node, *index)?;
            (node, key, ordinal) = (next, member, index + 1);
        }
        Some((node, key, ordinal))
    }

    fn tagged_row(&self, node: &[Seg], key: Option<String>, ordinal: usize, locale: Locale) -> ArtifactTreeRow {
        let kind = self.text_at(node, &["kind"]).unwrap_or_default();
        let size = |count: usize, one: &'static str, many: &'static str, one_de: &'static str, many_de: &'static str| format!("{count} {}", artifact_tree_say(locale, if count == 1 { one } else { many }, if count == 1 { one_de } else { many_de }));
        let (description, icon) = match kind.as_str() {
            "object" => (size(self.tagged_count(node), "member", "members", "Element", "Elemente"), "folder"),
            "array" => (size(self.tagged_count(node), "item", "items", "Eintrag", "Einträge"), "list"),
            "string" => (format!("\"{}\"", artifact_tree_clip(&self.text_at(node, &["value"]).unwrap_or_default(), DESCRIPTION_CLIP)), "type"),
            "number" => (self.text_at(node, &["lexeme"]).unwrap_or_default(), "hash"),
            "bool" => (self.text_at(node, &["value"]).unwrap_or_default(), "toggle-left"),
            _ => ("null".to_string(), "circle"),
        };
        ArtifactTreeRow { label: key.unwrap_or_else(|| format!("{} {ordinal}", artifact_tree_say(locale, "Item", "Eintrag"))), description: Some(description), icon }
    }

    fn group_count(&self, group: &TreeGroup) -> usize {
        match group.source {
            TreeSource::Fields { path, chunk } => {
                let total = self.field_path(path).map_or(0, |(_, at)| self.provider.child_count(&at));
                if chunk > 0 {
                    total.div_ceil(chunk)
                } else {
                    total
                }
            }
            TreeSource::XmlPartItems { prefix, suffix, .. } => self.parts(prefix, suffix).len(),
            TreeSource::Tagged { root } => self.field_path(root).map_or(0, |(_, at)| self.tagged_count(&at)),
            _ => self.xml_group_base(group).map_or(0, |x| self.child_count(&x)),
        }
    }

    fn fields_inner(&self, group: &TreeGroup, rest: &[usize]) -> Option<Vec<usize>> {
        let TreeSource::Fields { path, chunk } = group.source else { return None };
        let mut inner = self.field_path(path)?.0;
        if chunk > 0 {
            let (&range, rest) = rest.split_first()?;
            if let Some((&item, deeper)) = rest.split_first() {
                inner.push(range * chunk + item);
                inner.extend_from_slice(deeper);
            }
        } else {
            inner.extend_from_slice(rest);
        }
        Some(inner)
    }

    fn item_label(&self, group: &TreeGroup, row: ArtifactTreeRow, inner: &[usize], ordinal: usize, locale: Locale) -> ArtifactTreeRow {
        let noun = artifact_tree_say(locale, group.item_en, group.item_de);
        let named = (!group.label_fields.is_empty()).then(|| self.inner.resolve(inner)).flatten().and_then(|(at, _)| {
            let parts: Vec<String> = group
                .label_fields
                .iter()
                .filter_map(|field| if *field == "@variant" { self.provider.object_key(&at, 0) } else { self.text_at(&at, &[*field]) })
                .collect();
            (!parts.is_empty()).then(|| parts.join(" "))
        });
        let generic = row.label.starts_with(artifact_tree_say(locale, "Item", "Eintrag"));
        let identity = row.label.split_once(" · ").map(|(_, identity)| identity.to_string());
        let label = match (named, generic, identity) {
            (Some(name), _, _) => format!("{noun} {ordinal} · {name}"),
            (None, true, Some(identity)) => format!("{noun} {ordinal} · {identity}"),
            (None, true, None) => format!("{noun} {ordinal}"),
            (None, false, _) => row.label.clone(),
        };
        ArtifactTreeRow { label, ..row }
    }
}

impl<P: SnapshotDetailsProvider + ?Sized> ArtifactTreeAdapter for SpecArtifactTree<'_, P> {
    fn title(&self, locale: Locale) -> String {
        artifact_tree_say(locale, self.spec.title_en, self.spec.title_de).to_string()
    }

    fn child_count(&self, path: &[usize]) -> usize {
        let visible = self.visible();
        let Some((&group_index, rest)) = path.split_first() else { return visible.len() };
        let Some(group) = visible.get(group_index).map(|index| &self.spec.groups[*index]) else { return 0 };
        if rest.is_empty() {
            return self.group_count(group);
        }
        match group.source {
            TreeSource::Fields { chunk, path: field } => {
                if chunk > 0 && rest.len() == 1 {
                    let total = self.field_path(field).map_or(0, |(_, at)| self.provider.child_count(&at));
                    return total.saturating_sub(rest[0] * chunk).min(chunk);
                }
                self.fields_inner(group, rest).map_or(0, |inner| self.inner.child_count(&inner))
            }
            TreeSource::Tagged { root } => self.tagged_at(root, rest).map_or(0, |(node, _, _)| self.tagged_count(&node)),
            _ => self.xml_at(group, rest).map_or(0, |x| self.child_count(&x)),
        }
    }

    fn row(&self, path: &[usize], locale: Locale) -> Option<ArtifactTreeRow> {
        let visible = self.visible();
        let (&group_index, rest) = path.split_first()?;
        let group = &self.spec.groups[*visible.get(group_index)?];
        if rest.is_empty() {
            let total = match group.source {
                TreeSource::Fields { path: field, .. } => self.field_path(field).map_or(0, |(_, at)| self.provider.child_count(&at)),
                _ => self.group_count(group),
            };
            return Some(ArtifactTreeRow { label: artifact_tree_say(locale, group.en, group.de).to_string(), description: Some(total.to_string()), icon: group.icon });
        }
        match group.source {
            TreeSource::Fields { chunk, path: field } => {
                if chunk > 0 && rest.len() == 1 {
                    let total = self.field_path(field).map_or(0, |(_, at)| self.provider.child_count(&at));
                    let first = rest[0] * chunk;
                    let last = (first + chunk).min(total);
                    return Some(ArtifactTreeRow { label: format!("{} {}–{}", artifact_tree_say(locale, group.item_en, group.item_de), first + 1, last), description: Some(format!("{}", last - first)), icon: "folder" });
                }
                let inner = self.fields_inner(group, rest)?;
                let row = self.inner.row(&inner, locale)?;
                let direct = if chunk > 0 { rest.len() == 2 } else { rest.len() == 1 };
                if direct {
                    let ordinal = if chunk > 0 { rest[0] * chunk + rest[1] + 1 } else { rest[0] + 1 };
                    Some(self.item_label(group, row, &inner, ordinal, locale))
                } else {
                    Some(row)
                }
            }
            TreeSource::XmlPartItems { prefix, suffix, .. } if rest.len() == 1 => {
                let (_, part) = self.parts(prefix, suffix).into_iter().nth(rest[0])?;
                let number: String = part.chars().filter(char::is_ascii_digit).collect();
                let count = self.xml_at(group, rest).map_or(0, |x| self.child_count(&x));
                Some(ArtifactTreeRow { label: format!("{} {}", artifact_tree_say(locale, group.item_en, group.item_de), if number.is_empty() { (rest[0] + 1).to_string() } else { number }), description: Some(format!("{part} · {count}")), icon: group.icon })
            }
            TreeSource::Tagged { root } => {
                let (node, key, ordinal) = self.tagged_at(root, rest)?;
                Some(self.tagged_row(&node, key, ordinal, locale))
            }
            _ => self.xml_row(&self.xml_at(group, rest)?, locale),
        }
    }

    fn default_open(&self, path: &[usize]) -> bool {
        path.len() == 1
    }
}
