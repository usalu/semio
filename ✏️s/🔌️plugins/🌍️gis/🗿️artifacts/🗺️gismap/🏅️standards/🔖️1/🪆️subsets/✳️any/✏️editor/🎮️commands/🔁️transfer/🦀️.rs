//! 🔁️ Exchanges map features with GeoJSON, TopoJSON, GPX, KML, KMZ, CSV, WKT and Shapefile files through the Semio shell.
//! Every picked or dropped file arrives as a base64 data URL.

use crate::editor::gis2d::commands::features::{create_operation, GIS_MAP_FEATURE_COLLECTIONS};
use crate::editor::gis2d::geometry::vertices;
use crate::editor::gis2d::terminology::gis2d_labels;
use crate::editor::gis2d::GIS2D_PLAY_APP_ID;
use crate::standards::v1::subsets::any::io::exchange::reading::{Reading, Stage};
use crate::standards::v1::subsets::any::io::exchange::{csv_out, gpx_out, kml_out, kmz_out, shp_out, wkt_out};
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::geojson as geojson_out;
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::dwg::v_ac1024::any as dwg_out;
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::png::v1_2::any as png_out;
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::svg::v1_1::any as svg_out;
use crate::standards::v1::subsets::any::schema::mutations::GisMapMutation;
use crate::{GisMapSnapshot, MapFeature};
use semio_framework_diagnostic::TextError;
use semio_framework_value::DslValue;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ActionArgDef, ArtifactView, ConfigView, Effect, Emit, Fault, FaultCode, FaultOrigin, MediaClass, MediaForm, MediaType, NoConfig, NoConfigMutation, RequestId};
use semio_plugin::kernel::{ClipboardError, ClipboardFragment};
use semio_ui_locale::LocalizedLabel;
use std::collections::HashSet;

pub const IMPORT_ACTION: &str = "importMapFile";
pub const FILE_ACTION: &str = "importMapFileContent";
pub const EXPORT_ACTION: &str = "exportMapFile";
/// 📏️ The largest file one import reads.
pub const MAX_FILE_BYTES: u32 = 8 * 1024 * 1024;
/// 🔗️ The longest data URL of a file of [`MAX_FILE_BYTES`].
pub const MAX_PAYLOAD_BYTES: usize = MAX_FILE_BYTES as usize / 3 * 4 + 256;
/// 🧮️ The most features one import adds as a single undoable step: two history rows each, well inside the store's gesture
/// bound, and as many as a map stays quick to undo and reopen with.
pub const MAX_IMPORT_FEATURES: usize = 5_000;
/// 🧱️ The most feature payload bytes one import publishes in its one edit.
pub const MAX_IMPORT_DATA_BYTES: usize = 4 * store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES;
/// 🧩️ The most payload bytes of one feature, so that its operation still fits one synchronization message.
pub const MAX_FEATURE_DATA_BYTES: usize = 240 * 1024;
/// 📦️ The largest file one export downloads.
pub const MAX_EXPORT_BYTES: usize = 16 * store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES;
/// 📡️ The command wire bound of one complete file and its envelope.
pub const MAX_WIRE_BYTES: usize = MAX_PAYLOAD_BYTES + 4_096;

/// 🗃️ One exchange format: argument value, file extensions (the first names exports), media type and writer; [`Reading`] reads each.
pub struct Format {
    pub id: &'static str,
    pub label: &'static str,
    pub extensions: &'static [&'static str],
    pub mime: &'static str,
    binary: bool,
    write: Option<fn(&GisMapSnapshot) -> Result<Vec<u8>, TextError>>,
}

pub static FORMATS: [Format; 8] = [
    Format { id: "geojson", label: "GeoJSON", extensions: &["geojson", "json"], mime: "application/geo+json", binary: false, write: Some(geojson_out::serialize_bytes) },
    Format { id: "topojson", label: "TopoJSON", extensions: &["topojson"], mime: "application/topo+json", binary: false, write: None },
    Format { id: "gpx", label: "GPX 1.1", extensions: &["gpx"], mime: "application/gpx+xml", binary: false, write: Some(gpx_out::serialize_bytes) },
    Format { id: "kml", label: "KML 2.2", extensions: &["kml"], mime: "application/vnd.google-earth.kml+xml", binary: false, write: Some(kml_out::serialize_bytes) },
    Format { id: "kmz", label: "KMZ", extensions: &["kmz"], mime: "application/vnd.google-earth.kmz", binary: true, write: Some(kmz_out::serialize_bytes) },
    Format { id: "csv", label: "CSV", extensions: &["csv"], mime: "text/csv", binary: false, write: Some(csv_out::serialize_bytes) },
    Format { id: "wkt", label: "WKT", extensions: &["wkt"], mime: "text/plain", binary: false, write: Some(wkt_out::serialize_bytes) },
    Format { id: "shp", label: "Shapefile (ZIP)", extensions: &["zip", "shp"], mime: "application/zip", binary: true, write: Some(shp_out::serialize_bytes) },
];

/// 🖼️ One picture or drawing format the map is written to and never read from.
pub struct Picture {
    pub id: &'static str,
    pub label: &'static str,
    pub mime: &'static str,
    binary: bool,
    write: fn(&GisMapSnapshot) -> Result<Vec<u8>, TextError>,
}

pub static PICTURES: [Picture; 4] = [
    Picture { id: "svg", label: "SVG 1.1", mime: "image/svg+xml", binary: false, write: svg_out::serialize_bytes },
    Picture { id: "png", label: "PNG", mime: "image/png", binary: true, write: png_out::serialize_bytes },
    Picture { id: "pdf", label: "PDF 1.4", mime: "application/pdf", binary: true, write: pdf_bytes },
    Picture { id: "dwg", label: "DWG (AC1024)", mime: "image/vnd.dwg", binary: true, write: dwg_out::serialize_bytes },
];

fn pdf_bytes(document: &GisMapSnapshot) -> Result<Vec<u8>, TextError> {
    semio_s_artifact_stdio_semio_drawing_pdf_export::encode_drawing_pdf(&svg_out::page_drawing(document), "1.4").map_err(|error| TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("gismap→pdf: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1)))
}

/// 🎯️ One export choice: a format of [`FORMATS`] or of [`PICTURES`].
#[derive(Clone, Copy)]
pub struct Target {
    pub id: &'static str,
    pub extension: &'static str,
    pub label: &'static str,
    pub mime: &'static str,
    pub binary: bool,
    write: fn(&GisMapSnapshot) -> Result<Vec<u8>, TextError>,
}

/// 🗂️ Every export choice, exchange formats first.
pub fn targets() -> impl Iterator<Item = Target> {
    let exchange = FORMATS.iter().filter_map(|format| format.write.map(|write| Target { id: format.id, extension: format.extensions[0], label: format.label, mime: format.mime, binary: format.binary, write }));
    exchange.chain(PICTURES.iter().map(|picture| Target { id: picture.id, extension: picture.id, label: picture.label, mime: picture.mime, binary: picture.binary, write: picture.write }))
}

fn target(id: &str) -> Result<Target, Fault> {
    targets().find(|target| target.id == id).ok_or_else(|| refused("gis.map.export.invalid", &[("detail", format!("format \"{id}\""))]))
}

fn accepted_extensions() -> Vec<String> {
    FORMATS.iter().flat_map(|format| format.extensions.iter().map(|extension| format!(".{extension}"))).collect()
}

/// 🛬️ The file drop port of the file import: every extension of [`FORMATS`], read as a data URL.
pub fn file_drop_arguments() -> Vec<ActionArgDef> {
    ActionArgDef::file_drop(&accepted_extensions().iter().map(String::as_str).collect::<Vec<_>>(), MAX_FILE_BYTES)
}

/// 🚫️ The refusals of a file exchange: code, English and German text.
const REFUSALS: [(&str, &str, &str); 21] = [
    ("gis.map.import.file", "Choose one complete map file of 8 MB or smaller.", "Wähle eine vollständige Kartendatei mit höchstens 8 MB."),
    ("gis.map.import.format", "Choose a GeoJSON, TopoJSON, GPX, KML, KMZ, CSV, WKT, zipped Shapefile or .shp file: {detail}", "Wähle eine GeoJSON-, TopoJSON-, GPX-, KML-, KMZ-, CSV-, WKT-, gezippte Shapefile- oder .shp-Datei: {detail}"),
    ("gis.map.import.invalid", "The file cannot be read; it is damaged or not in the format its name says. Technical detail: {detail}", "Die Datei kann nicht gelesen werden; sie ist beschädigt oder hat nicht das Format ihres Namens. Technische Angabe: {detail}"),
    ("gis.map.import.number", "The file cannot be imported: \"{value}\"{at} is not a number.", "Die Datei kann nicht importiert werden: „{value}“{at} ist keine Zahl."),
    ("gis.map.import.coordinate", "The file cannot be imported: \"{value}\"{at} is not a coordinate of longitude, latitude and optional height.", "Die Datei kann nicht importiert werden: „{value}“{at} ist keine Koordinate aus Länge, Breite und optionaler Höhe."),
    ("gis.map.import.shape", "The file cannot be imported: \"{value}\"{at} is not a WKT geometry.", "Die Datei kann nicht importiert werden: „{value}“{at} ist keine WKT-Geometrie."),
    ("gis.map.import.columns", "The file cannot be imported: a CSV file needs a header row with latitude and longitude columns or a wkt column.", "Die Datei kann nicht importiert werden: Eine CSV-Datei braucht eine Kopfzeile mit Spalten für Breite (latitude) und Länge (longitude) oder eine Spalte wkt."),
    ("gis.map.import.root", "The file cannot be imported: it is not a {value} file.", "Die Datei kann nicht importiert werden: Sie ist keine {value}-Datei."),
    ("gis.map.import.depth", "The file cannot be imported: its elements nest deeper than {limit} levels.", "Die Datei kann nicht importiert werden: Ihre Elemente sind tiefer als {limit} Ebenen verschachtelt."),
    ("gis.map.import.geometry", "The file cannot be imported: feature \"{feature}\" has a \"{entry}\" that no map can draw.", "Die Datei kann nicht importiert werden: Das Objekt „{feature}“ hat einen Eintrag „{entry}“, den keine Karte zeichnen kann."),
    ("gis.map.import.empty", "The file holds no map features: {detail}", "Die Datei enthält keine Kartenobjekte: {detail}"),
    ("gis.map.import.features", "The file holds {count} features; one import takes at most {limit}. Split the file.", "Die Datei enthält {count} Objekte; ein Import nimmt höchstens {limit} auf. Teile die Datei auf."),
    ("gis.map.import.size", "The features of the file take {size}; one import takes at most {limit}. Split the file.", "Die Objekte der Datei belegen {size}; ein Import nimmt höchstens {limit} auf. Teile die Datei auf."),
    ("gis.map.import.crs", "The file cannot be imported: the coordinate system \"{system}\" cannot be converted. Supported are WGS84, Web Mercator (EPSG:3857), UTM on WGS84 or ETRS89 and Swiss LV95 or LV03. Convert the file to WGS84 first.", "Die Datei kann nicht importiert werden: Das Koordinatensystem „{system}“ kann nicht umgerechnet werden. Unterstützt werden WGS84, Web Mercator (EPSG:3857), UTM auf WGS84 oder ETRS89 und die Schweizer LV95 oder LV03. Rechne die Datei zuerst nach WGS84 um."),
    ("gis.map.import.unprojected", "The file cannot be imported: it names no coordinate system and its coordinates are not degrees. Zip the Shapefile together with its .prj file, or convert to WGS84.", "Die Datei kann nicht importiert werden: Sie nennt kein Koordinatensystem und ihre Koordinaten sind keine Grade. Packe das Shapefile zusammen mit seiner .prj-Datei in ein ZIP oder rechne nach WGS84 um."),
    ("gis.map.import.content", "The archive holds no {value} file.", "Das Archiv enthält keine {value}-Datei."),
    ("gis.map.import.archive", "The archive cannot be opened; it is damaged, encrypted or unpacks to too much. Technical detail: {detail}", "Das Archiv kann nicht geöffnet werden; es ist beschädigt, verschlüsselt oder entpackt zu groß. Technische Angabe: {detail}"),
    ("gis.map.import.encoding", "The attribute table uses the text encoding {value}; only UTF-8 and Windows-1252 are read.", "Die Attributtabelle verwendet die Zeichenkodierung {value}; gelesen werden nur UTF-8 und Windows-1252."),
    ("gis.map.import.feature", "Feature \"{feature}\" takes {size}; one feature takes at most {limit}. Simplify its geometry.", "Das Objekt „{feature}“ belegt {size}; ein Objekt darf höchstens {limit} belegen. Vereinfache seine Geometrie."),
    ("gis.map.export.invalid", "The map cannot be exported: {detail}", "Die Karte kann nicht exportiert werden: {detail}"),
    ("gis.map.export.size", "The map file would take {size}; one export holds at most {limit}. Delete features or export a part.", "Die Kartendatei würde {size} belegen; ein Export fasst höchstens {limit}. Lösche Objekte oder exportiere einen Teil."),
];

/// 🚫️ A refused file exchange under its code, its English text filled from the language-neutral `params`.
fn refused(code: &str, params: &[(&str, String)]) -> Fault {
    let template = REFUSALS.iter().find(|(entry, _, _)| *entry == code).map_or(code, |(_, english, _)| *english);
    let message = params.iter().fold(template.to_string(), |message, (name, value)| message.replace(&format!("{{{name}}}"), value));
    params.iter().fold(Fault::new(FaultOrigin::App, FaultCode::new(code), message), |fault, (name, value)| fault.with_param(*name, value.clone()))
}

/// 📏️ A byte size in KB, or in MB when it is a whole number of them.
fn readable_size(bytes: usize) -> String {
    const MEGABYTE: usize = 1024 * 1024;
    if bytes % MEGABYTE == 0 { format!("{} MB", bytes / MEGABYTE) } else { format!("{} KB", bytes.div_ceil(1024)) }
}

/// 🌐️ The bilingual refusal of one reader message; what no notice words is carried as technical detail.
fn unreadable(message: &str) -> Fault {
    let between = |open: &str, close: &str| message.split_once(open).and_then(|(_, rest)| rest.split_once(close)).map(|(value, _)| value.to_string());
    let quoted = || message.find('"').zip(message.rfind('"')).filter(|(from, to)| from < to).map(|(from, to)| message[from + 1..to].to_string()).unwrap_or_default();
    let at = between("row ", ":").map_or_else(String::new, |row| format!(" (CSV #{row})"));
    let placed = |code: &str| refused(code, &[("value", quoted()), ("at", at.clone())]);
    if let Some((_, system)) = message.split_once("the coordinate system \"").filter(|_| message.ends_with("\" is not supported")) {
        refused("gis.map.import.crs", &[("system", system.trim_end_matches("\" is not supported").to_string())])
    } else if message.ends_with("the file names no coordinate system") {
        refused("gis.map.import.unprojected", &[])
    } else if let Some(value) = between("the archive holds no ", " file") {
        refused("gis.map.import.content", &[("value", value)])
    } else if message.contains(": the archive ") {
        refused("gis.map.import.archive", &[("detail", message.to_string())])
    } else if let Some(value) = between("the text encoding ", " is not supported") {
        refused("gis.map.import.encoding", &[("value", value)])
    } else if message.ends_with("is not a number") {
        placed("gis.map.import.number")
    } else if message.ends_with("is not lon,lat[,alt]") || message.ends_with("is not lon lat [alt]") {
        placed("gis.map.import.coordinate")
    } else if message.ends_with("is not a WKT geometry") {
        placed("gis.map.import.shape")
    } else if message.ends_with("the file has no header row") || message.ends_with("nor a wkt column") {
        refused("gis.map.import.columns", &[])
    } else if let Some(root) = between("the root element is not <", ">") {
        refused("gis.map.import.root", &[("value", root.to_uppercase())])
    } else if let Some((_, limit)) = message.split_once("elements nest deeper than ") {
        refused("gis.map.import.depth", &[("limit", limit.to_string())])
    } else if let (Some(feature), Some(entry)) = (between("feature \"", "\": Geometry entry"), between("Geometry entry \"", "\"")) {
        refused("gis.map.import.geometry", &[("feature", feature), ("entry", entry)])
    } else {
        refused("gis.map.import.invalid", &[("detail", message.to_string())])
    }
}

/// 🔔️ The bilingual file exchange faults.
pub fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
    static NOTICES: std::sync::LazyLock<Vec<(&'static str, LocalizedLabel)>> = std::sync::LazyLock::new(|| REFUSALS.iter().map(|(code, english, german)| (*code, LocalizedLabel::native(*english, *german))).collect());
    NOTICES.as_slice()
}

fn renamed(feature: MapFeature, id: String) -> MapFeature {
    let data = match feature.data {
        DslValue::Object(entries) => DslValue::Object(entries.into_iter().map(|(key, value)| if key == "id" { (key, DslValue::String(id.clone())) } else { (key, value) }).collect()),
        other => other,
    };
    MapFeature { id, data }
}

/// 🍕️ The data URL characters one step decodes.
const DECODE_CHARACTERS: usize = 256 * 1024;
/// 🍰️ The features one step measures or turns into operations.
const BUILD_FEATURES: usize = 250;

/// 🚧️ Where one import stands.
enum Phase {
    Decode { payload: String, at: usize, file: Vec<u8> },
    Read(Box<Reading>),
    Build(Box<Build>),
}

struct Build {
    features: [std::vec::IntoIter<MapFeature>; 3],
    family: usize,
    offset: usize,
    bytes: usize,
    taken: HashSet<String>,
    renamed_in_file: HashSet<(usize, String)>,
    renamed: usize,
    operations: Vec<GisMapMutation>,
}

/// 📥️ One import in bounded steps: the data URL decoded, the file read, one `create-<noun>` per feature built.
pub struct ImportRun {
    name: String,
    format: &'static str,
    captions: Option<String>,
    skipped: usize,
    phase: Phase,
}

fn format_of(name: &str) -> Result<&'static Format, Fault> {
    let extension = name.rsplit_once('.').map(|(_, extension)| extension.to_ascii_lowercase()).unwrap_or_default();
    FORMATS.iter().find(|format| format.extensions.contains(&extension.as_str())).ok_or_else(|| refused("gis.map.import.format", &[("detail", name.to_string())]))
}

impl ImportRun {
    /// 📨️ Starts on a picked file as the data URL it arrived as.
    pub fn new(name: &str, payload: &str) -> Result<Self, Fault> {
        let format = format_of(name)?.id;
        let body = payload.strip_prefix("data:").and_then(|url| url.split_once(',')).filter(|(head, _)| head.ends_with(";base64")).map(|(_, body)| body.to_string());
        let payload = body.filter(|body| body.is_ascii()).ok_or_else(|| refused("gis.map.import.file", &[]))?;
        Ok(Self { name: name.to_string(), format, captions: Some(String::new()), skipped: 0, phase: Phase::Decode { payload, at: 0, file: Vec::new() } })
    }

    /// 📄️ Starts on the bytes of a file.
    pub fn of_bytes(name: &str, file: Vec<u8>) -> Result<Self, Fault> {
        let format = format_of(name)?.id;
        let mut reading = Reading::new(format, file).map_err(|error| unreadable(&error.message))?;
        reading.caption("");
        Ok(Self { name: name.to_string(), format, captions: Some(String::new()), skipped: 0, phase: Phase::Read(Box::new(reading)) })
    }

    /// 🌐️ Captions in the language of `view`, read from the `name:<language>` attribute.
    pub fn localized(mut self, view: Option<&semio_plugin::ViewModel>) -> Self {
        let language = view.map_or("", |view| if LocalizedLabel::native("en", "de").resolve(view.terminology, view.locale) == "de" { "de" } else { "en" });
        self.captions = self.captions.map(|_| language.to_string());
        if let (Some(language), Phase::Read(reading)) = (&self.captions, &mut self.phase) {
            reading.caption(language);
        }
        self
    }

    /// 🪞️ Takes the features as they are, for pasting what was copied from a map.
    fn verbatim(mut self) -> Self {
        self.captions = None;
        if let Phase::Read(reading) = &mut self.phase {
            reading.verbatim();
        }
        self
    }

    /// 🗣️ What the next step does, as the progress text in both languages.
    pub fn preview(&self) -> &'static [u8] {
        match &self.phase {
            Phase::Decode { .. } => "{\"en\":\"Receiving the file\",\"de\":\"Datei wird übernommen\"}".as_bytes(),
            Phase::Read(reading) => match reading.stage() {
                Stage::Unpacking => "{\"en\":\"Unpacking the archive\",\"de\":\"Archiv wird entpackt\"}".as_bytes(),
                Stage::Scanning => "{\"en\":\"Scanning the file\",\"de\":\"Datei wird durchsucht\"}".as_bytes(),
                Stage::Features => "{\"en\":\"Reading features\",\"de\":\"Objekte werden gelesen\"}".as_bytes(),
            },
            Phase::Build(_) => "{\"en\":\"Preparing the import\",\"de\":\"Import wird vorbereitet\"}".as_bytes(),
        }
    }

    /// ▶️ One bounded step; the operations and the count of changed ids once done, or why the file is refused.
    pub fn step(&mut self, document: &GisMapSnapshot) -> Result<Option<(Vec<GisMapMutation>, usize)>, Fault> {
        match &mut self.phase {
            Phase::Decode { payload, at, file } => {
                let end = (*at + DECODE_CHARACTERS).min(payload.len());
                let slice = &payload[*at..end];
                if end < payload.len() && slice.ends_with('=') {
                    return Err(refused("gis.map.import.file", &[]));
                }
                file.extend(base64_codec::base64_standard_decode(slice).map_err(|_| refused("gis.map.import.file", &[]))?);
                *at = end;
                if end == payload.len() {
                    let mut reading = Reading::new(self.format, std::mem::take(file)).map_err(|error| unreadable(&error.message))?;
                    if let Some(language) = &self.captions {
                        reading.caption(language);
                    }
                    self.phase = Phase::Read(Box::new(reading));
                }
                Ok(None)
            }
            Phase::Read(reading) => {
                let Some((incoming, renamed_in_file)) = reading.step().map_err(|error| unreadable(&error.message))? else { return Ok(None) };
                self.skipped = reading.without_geometry();
                let added = [incoming.positions, incoming.routes, incoming.regions];
                let total: usize = added.iter().map(Vec::len).sum();
                if total == 0 {
                    return Err(refused("gis.map.import.empty", &[("detail", self.name.clone())]));
                }
                if total > MAX_IMPORT_FEATURES {
                    return Err(refused("gis.map.import.features", &[("count", total.to_string()), ("limit", MAX_IMPORT_FEATURES.to_string())]));
                }
                let taken = [&document.positions, &document.routes, &document.regions].iter().flat_map(|features| features.iter().map(|feature| feature.id.clone())).collect();
                self.phase = Phase::Build(Box::new(Build { features: added.map(Vec::into_iter), family: 0, offset: 0, bytes: 0, taken, renamed_in_file, renamed: 0, operations: Vec::with_capacity(total) }));
                Ok(None)
            }
            Phase::Build(build) => {
                let existing = [&document.positions, &document.routes, &document.regions];
                let mut built = 0;
                while built < BUILD_FEATURES && build.family < 3 {
                    let Some(feature) = build.features[build.family].next() else {
                        (build.family, build.offset) = (build.family + 1, 0);
                        continue;
                    };
                    let size = semio_framework_pack_json::to_json_string(&feature.data).len();
                    if size > MAX_FEATURE_DATA_BYTES {
                        return Err(refused("gis.map.import.feature", &[("feature", feature.id.clone()), ("size", readable_size(size)), ("limit", readable_size(MAX_FEATURE_DATA_BYTES))]));
                    }
                    build.bytes += size;
                    let mut id = feature.id.clone();
                    let mut suffix = 0;
                    while !build.taken.insert(id.clone()) {
                        suffix += 1;
                        id = format!("{}#{suffix}", feature.id);
                    }
                    if self.format != "gpx" && (suffix > 0 || build.renamed_in_file.contains(&(build.family, feature.id.clone()))) {
                        build.renamed += 1;
                    }
                    let (collection, ..) = GIS_MAP_FEATURE_COLLECTIONS[build.family];
                    build.operations.extend(create_operation(collection, existing[build.family].len() + build.offset, renamed(feature, id)));
                    build.offset += 1;
                    built += 1;
                }
                if build.family < 3 {
                    return Ok(None);
                }
                if build.bytes > MAX_IMPORT_DATA_BYTES {
                    return Err(refused("gis.map.import.size", &[("size", readable_size(build.bytes)), ("limit", readable_size(MAX_IMPORT_DATA_BYTES))]));
                }
                Ok(Some((std::mem::take(&mut build.operations), build.renamed)))
            }
        }
    }

    /// 🕳️ How many features of the file have no geometry and so no place on the map.
    pub fn skipped(&self) -> usize {
        self.skipped
    }

    /// ⏩️ Every step at once, for pasting and replayed commands.
    fn finish(&mut self, document: &GisMapSnapshot) -> Result<(Vec<GisMapMutation>, usize), Fault> {
        loop {
            if let Some(done) = self.step(document)? {
                return Ok(done);
            }
        }
    }
}

/// 📥️ One `create-<noun>` per file feature, appended under ids no map feature holds, or why the file is refused.
pub fn import_operations(document: &GisMapSnapshot, name: &str, source: impl AsRef<[u8]>) -> Result<Vec<GisMapMutation>, Fault> {
    counted_import_operations(document, name, source).map(|(operations, _)| operations)
}

/// 🔢️ [`import_operations`] and how many features of the file got another id because theirs was already in use.
pub fn counted_import_operations(document: &GisMapSnapshot, name: &str, source: impl AsRef<[u8]>) -> Result<(Vec<GisMapMutation>, usize), Fault> {
    ImportRun::of_bytes(name, source.as_ref().to_vec())?.finish(document)
}

/// 🧭️ The `"<west>,<south>,<east>,<north>"` area of the features `operations` create.
fn created_area(operations: &[GisMapMutation]) -> Option<String> {
    let places = operations.iter().flat_map(|operation| match operation {
        GisMapMutation::CreatePosition(created) => vertices("positions", &created.item.data),
        GisMapMutation::CreateRoute(created) => vertices("routes", &created.item.data),
        GisMapMutation::CreateRegion(created) => vertices("regions", &created.item.data),
        _ => Vec::new(),
    });
    let area = places.fold(None, |area: Option<[f64; 4]>, [lon, lat]| Some(area.map_or([lon, lat, lon, lat], |[west, south, east, north]| [west.min(lon), south.min(lat), east.max(lon), north.max(lat)])))?;
    Some(area.map(|edge| edge.to_string()).join(","))
}

/// 📥️ The import of one picked file as one publication, run at once.
pub fn import_emit(document: &GisMapSnapshot, file: &import_map_file_content::ImportMapFileContent, view: Option<&semio_plugin::ViewModel>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
    let mut run = ImportRun::new(&file.name, &file.payload)?.localized(view);
    let done = run.finish(document)?;
    Ok(published(done, run.skipped(), view))
}

/// 📬️ The publication of a finished import, telling the user how many ids had to change and how many features were left out. It is followed by a fit of the
/// importing window to the new features, a view change only.
pub fn published((operations, renamed): (Vec<GisMapMutation>, usize), skipped: usize, view: Option<&semio_plugin::ViewModel>) -> Emit<GisMapMutation, NoConfigMutation> {
    let area = created_area(&operations);
    let mut emit = Emit::mutations(operations);
    emit.effects.extend(area.map(|area| Effect::DispatchAction { req: RequestId(0x47495346), action: "fitSelection".into(), args: Some(DslValue::object([("area".into(), DslValue::String(area))])), delay_ms: 0 }));
    if let Some(labels) = view.map(gis2d_labels) {
        let told: Vec<String> = [(labels.imported_renamed.as_str(), renamed), (labels.imported_without_geometry.as_str(), skipped)].into_iter().filter(|(_, count)| *count > 0).map(|(text, count)| text.replace("{count}", &count.to_string())).collect();
        if !told.is_empty() {
            emit.effects.push(Effect::Notify { message: told.join(" · ") });
        }
    }
    emit
}

/// 📤️ The format and complete file text of the map in the format `id`.
pub fn export_file(document: &GisMapSnapshot, id: &str) -> Result<(&'static Format, String), Fault> {
    let format = FORMATS.iter().find(|format| format.id == id && !format.binary).ok_or_else(|| refused("gis.map.export.invalid", &[("detail", format!("format \"{id}\""))]))?;
    let (_, bytes) = export_bytes(document, id)?;
    String::from_utf8(bytes).map(|text| (format, text)).map_err(|error| refused("gis.map.export.invalid", &[("detail", error.to_string())]))
}

/// 📤️ The export choice `id` and the complete file bytes of the map in it.
pub fn export_bytes(document: &GisMapSnapshot, id: &str) -> Result<(Target, Vec<u8>), Fault> {
    let target = target(id)?;
    let bytes = (target.write)(document).map_err(|error| refused("gis.map.export.invalid", &[("detail", error.message)]))?;
    if bytes.len() > MAX_EXPORT_BYTES {
        return Err(refused("gis.map.export.size", &[("size", readable_size(bytes.len())), ("limit", readable_size(MAX_EXPORT_BYTES))]));
    }
    Ok((target, bytes))
}

/// 📋️ The schema of a copied feature fragment: GeoJSON text of the copied features.
const CLIPBOARD_SCHEMA: &str = "gis.map.geojson";

/// 📋️ The media type of copied map features.
pub fn clipboard_media_type() -> MediaType {
    MediaType { class: MediaClass::TwoD, form: MediaForm::Vector }
}

/// 📤️ The features named by `ids` as one GeoJSON clipboard fragment.
pub fn copy_fragment(document: &GisMapSnapshot, ids: &[String]) -> Result<ClipboardFragment, ClipboardError> {
    let picked = |features: &[MapFeature]| features.iter().filter(|feature| ids.contains(&feature.id)).cloned().collect::<Vec<_>>();
    let selected = GisMapSnapshot { positions: picked(&document.positions), routes: picked(&document.routes), regions: picked(&document.regions), ..document.clone() };
    let count = selected.positions.len() + selected.routes.len() + selected.regions.len();
    if count == 0 {
        return Err(ClipboardError::EmptySelection);
    }
    let (format, text) = export_file(&selected, "geojson").map_err(ClipboardError::Refused)?;
    Ok(ClipboardFragment { schema: CLIPBOARD_SCHEMA.into(), media_type: clipboard_media_type(), dsl_text: text, pack_bytes: None, source_app: GIS2D_PLAY_APP_ID.into(), label: format!("{count} {}", format.label) })
}

/// 📥️ The creations pasting a GeoJSON fragment: the features of the fragment under ids no map feature holds.
pub fn paste_operations(document: &GisMapSnapshot, fragment: &ClipboardFragment) -> Result<Vec<GisMapMutation>, ClipboardError> {
    if fragment.media_type != clipboard_media_type() {
        return Err(ClipboardError::IncompatibleMediaType(fragment.media_type.clone()));
    }
    let pasted = ImportRun::of_bytes("clipboard.geojson", fragment.dsl_text.clone().into_bytes()).and_then(|run| run.verbatim().finish(document));
    pasted.map(|(operations, _)| operations).map_err(ClipboardError::Refused)
}

/// 📦️ A complete file as one download: text as it is, bytes as base64.
fn download_effect(target: &Target, bytes: Vec<u8>) -> Result<Effect, Fault> {
    let (data, encoding) = if target.binary {
        (semio_framework_value::base64_standard_encode(&bytes), Some("base64".into()))
    } else {
        (String::from_utf8(bytes).map_err(|error| refused("gis.map.export.invalid", &[("detail", error.to_string())]))?, None)
    };
    Ok(Effect::DownloadMediaExport { filename: format!("map.{}", target.extension), mime_type: target.mime.into(), data, encoding })
}

pub mod import_map_file {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-map-file")]
    pub struct ImportMapFile {}

    pub fn handle(_: &ImportMapFile, _: &ArtifactView<'_, GisMapSnapshot>, _: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        let accept = accepted_extensions().join(",");
        Ok(Emit::effect(Effect::RequestFileOpen { req: RequestId(0x47495332), accept, read_as: Some("dataUrl".into()), import_action: FILE_ACTION.into(), args: None, multiple: false, max_file_bytes: Some(MAX_FILE_BYTES) }))
    }
}

pub mod import_map_file_content {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-map-file-content")]
    pub struct ImportMapFileContent {
        pub name: String,
        pub payload: String,
    }

    impl ImportMapFileContent {
        /// 📄️ A file of these bytes as the picker hands it over.
        pub fn of(name: &str, content: impl AsRef<[u8]>) -> Self {
            Self { name: name.into(), payload: format!("data:application/octet-stream;base64,{}", semio_framework_value::base64_standard_encode(content.as_ref())) }
        }

        /// 📨️ Moves the file name and data URL out of one complete picker callback.
        pub fn receive(args: &mut Option<DslValue>) -> Result<Self, Fault> {
            let refused = || super::refused("gis.map.import.file", &[]);
            let Some(DslValue::Object(fields)) = args else { return Err(refused()) };
            let mut take = |key: &str| {
                let mut matches = fields.iter_mut().filter(|(name, _)| name == key);
                match (matches.next(), matches.next()) {
                    (Some((_, DslValue::String(value))), None) => Some(std::mem::take(value)),
                    _ => None,
                }
            };
            let (Some(name), Some(payload)) = (take("name"), take("payload")) else { return Err(refused()) };
            if payload.is_empty() || payload.len() > MAX_PAYLOAD_BYTES {
                return Err(refused());
            }
            Ok(Self { name, payload })
        }
    }

    pub fn handle(file: &ImportMapFileContent, doc: &ArtifactView<'_, GisMapSnapshot>, _: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        ImportRun::new(&file.name, &file.payload)?.finish(doc.snapshot).map(|(operations, _)| Emit::mutations(operations))
    }
}

pub mod export_map_file {
    use super::*;
    use crate::editor::gis2d::{Gis2dCommand, Gis2dPlayApp};
    use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
    use semio_framework_value::{retirement::controlled::ControlledRetirement, RetainedCloneProgress, RetirementDemand, ValueError};
    use semio_plugin::app::{ArtifactDownloadOutput, ArtifactOutputChunks, EphemeralEmit};
    use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
    use semio_plugin::EditorApp;

    type App = EditorApp<Gis2dPlayApp>;
    type Step = ArtifactCommandWorkStep<App>;

    const STAGE: &str = "gis-map-file-export";
    const PREVIEW: &[u8] = "{\"en\":\"Writing the map file\",\"de\":\"Kartendatei wird geschrieben\"}".as_bytes();

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "export-map-file")]
    pub struct ExportMapFile {
        pub format: String,
    }

    pub fn handle(payload: &ExportMapFile, doc: &ArtifactView<'_, GisMapSnapshot>, _: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        let (target, bytes) = export_bytes(doc.snapshot, &payload.format)?;
        download_effect(&target, bytes).map(Emit::effect)
    }

    #[derive(Default, semio_framework_value::RetireOwned)]
    struct Owners {
        chunks: Option<ArtifactOutputChunks>,
        document: Vec<u8>,
        offset: usize,
        page: Vec<u8>,
        pending_page: Option<Vec<u8>>,
    }

    /// 🧵️ Writes the file once, then hands it to the download queue one page per turn.
    pub struct Work {
        owners: ControlledRetirement<Owners>,
    }

    impl Default for Work {
        fn default() -> Self {
            Self { owners: ControlledRetirement::retain(Owners::default()) }
        }
    }

    fn status(pending: bool) -> Step {
        if pending { Step::Pending { stage: STAGE, preview: PREVIEW } } else { Step::Progress { stage: STAGE, preview: PREVIEW } }
    }

    fn charge(cx: &mut StepContext<'_>, demand: RetirementDemand) -> Result<(), OriginalTurnFailure> {
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, released_bytes: demand.release_bytes })?;
        cx.consume_fuel(1);
        Ok(())
    }

    impl ArtifactCommandWork<App> for Work {
        fn tool_id(&self) -> &'static str {
            EXPORT_ACTION
        }

        fn extent(&self, command: &Gis2dCommand, _: &GisMapSnapshot, _: &protocol::InteractionState, _: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<App>>) -> Option<usize> {
            (command.command_id() == EXPORT_ACTION).then_some(1)
        }

        fn receive_original_output_chunks(&mut self, chunks: &mut Option<ArtifactOutputChunks>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
            let owners = self.owners.original_mut().ok_or_else(|| ValueError::invariant("map file export is closing"))?;
            if owners.chunks.is_some() {
                return Ok(true);
            }
            let demand = RetirementDemand { copy_bytes: size_of::<Option<ArtifactOutputChunks>>() * 2, depth: 1, ..Default::default() };
            if cx.is_cancelled() || cx.should_yield() || !cx.retained_work_can_enter(demand) {
                return Ok(false);
            }
            owners.chunks = Some(chunks.take().ok_or_else(|| ValueError::invariant("map file export lost its output queue"))?);
            charge(cx, demand)?;
            Ok(true)
        }

        fn step(&mut self, input: &ArtifactCommandInputs<'_, App>, cx: &mut StepContext<'_>) -> Result<Step, OriginalTurnFailure> {
            let Gis2dCommand::ExportMapFile(command) = input.command else { return Err(Fault::from("gis-map-file-export-command").into()) };
            let target = target(&command.format)?;
            let (filename, mime_type) = (format!("map.{}", target.extension), target.mime);
            let owners = self.owners.original_mut().ok_or_else(|| ValueError::invariant("map file export is closing"))?;
            if cx.is_cancelled() || cx.should_yield() {
                return Ok(status(true));
            }
            let chunks = owners.chunks.as_ref().ok_or_else(|| ValueError::invariant("map file export requires its supplied queue"))?;
            if owners.pending_page.is_some() {
                return Ok(status(!chunks.push_original(&mut owners.pending_page, None, cx)?));
            }
            if owners.document.is_empty() && owners.offset == 0 {
                let (_, document) = export_bytes(input.snapshot, &command.format)?;
                let demand = RetirementDemand { capacity_bytes: document.capacity(), depth: 1, ..Default::default() };
                if !cx.retained_work_can_enter(demand) {
                    return Ok(status(true));
                }
                owners.document = document;
                charge(cx, demand)?;
                return Ok(status(false));
            }
            if owners.offset < owners.document.len() {
                let bytes = (owners.document.len() - owners.offset).min(ArtifactOutputChunks::CHUNK_BYTES);
                let demand = RetirementDemand { copy_bytes: bytes, capacity_bytes: ArtifactOutputChunks::CHUNK_BYTES, depth: 1, ..Default::default() };
                if !cx.retained_work_can_enter(demand) {
                    return Ok(status(true));
                }
                let mut page = Vec::with_capacity(ArtifactOutputChunks::CHUNK_BYTES);
                page.extend_from_slice(&owners.document[owners.offset..owners.offset + bytes]);
                owners.offset += bytes;
                if !target.binary && owners.document.len() <= ArtifactOutputChunks::CHUNK_BYTES {
                    owners.page = page;
                } else {
                    owners.pending_page = Some(page);
                }
                charge(cx, demand)?;
                return Ok(status(false));
            }
            if !owners.page.is_empty() {
                let demand = RetirementDemand { copy_bytes: size_of::<String>() + size_of::<Step>(), capacity_bytes: filename.len() + mime_type.len(), depth: 1, ..Default::default() };
                if !cx.retained_work_can_enter(demand) {
                    return Ok(status(true));
                }
                let data = String::from_utf8(std::mem::take(&mut owners.page)).map_err(|_| ValueError::invariant("map file writer produced invalid UTF-8"))?;
                charge(cx, demand)?;
                return Ok(Step::Complete(Emit::effect(Effect::DownloadMediaExport { filename, mime_type: mime_type.into(), data, encoding: None })));
            }
            if !chunks.is_sealed() {
                return Ok(status(!chunks.seal_original(cx)?));
            }
            let demand = RetirementDemand { copy_bytes: size_of::<ArtifactDownloadOutput>() + size_of::<Step>(), capacity_bytes: filename.len() + mime_type.len(), depth: 1, ..Default::default() };
            if !cx.retained_work_can_enter(demand) {
                return Ok(status(true));
            }
            let chunks = owners.chunks.take().ok_or_else(|| ValueError::invariant("map file download lost its sealed queue"))?;
            let download = ArtifactDownloadOutput::new(filename, mime_type, None, chunks)?;
            charge(cx, demand)?;
            Ok(Step::CompleteDownload { download, ephemeral: EphemeralEmit::default() })
        }

        fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = self.owners.next_demand(body)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| self.owners.step(body, effect))
        }

        fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.owners.next_demand(0)?.copy_bytes) }
        fn next_close_capacity_byte_demand(&self, size: usize) -> Result<usize, ValueError> { Ok(self.owners.next_demand(size)?.capacity_bytes) }
        fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.owners.next_demand(0)?.release_bytes) }
        fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.owners.next_demand(0)?.depth) }
        fn terminal_is_empty(&self) -> bool { self.owners.terminal_is_empty() }
        fn terminal_frame_release_bytes(&self) -> Option<usize> { self.terminal_is_empty().then_some(size_of::<Self>()) }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
