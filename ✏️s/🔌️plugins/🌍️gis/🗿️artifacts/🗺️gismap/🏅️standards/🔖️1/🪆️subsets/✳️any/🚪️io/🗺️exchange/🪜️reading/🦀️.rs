//! 🪜️ Reads one picked map file in bounded steps: unpacking archives, scanning for records, then taking their features
//! up batch by batch through the readers of the formats, so that progress shows and a cancel takes effect in between.
use super::archive::Unpacking;
use super::shape::Shape;
use super::spans::{Scan, Span};
use super::{csv_in, gpx_in, json_in, kml_in, shapefile, shp_in, topojson_in, unsupported_system, wkt_in};
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::{bounded_source, import_error};
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::geojson::{GeoJsonMapImport, RenamedIds};
use crate::GisMapSnapshot;
use semio_framework_diagnostic::TextError;
use semio_framework_surface::terrain::geodetic_projection::CoordinateSystem;
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::geojson::schema::GeoJsonFeature;
use serde_json::Value;
use std::collections::VecDeque;

/// 📦️ The bytes one step unpacks.
const UNPACK_BYTES: usize = 128 * 1024;
/// 🔎️ The bytes one step scans.
const SCAN_BYTES: usize = 256 * 1024;
/// 🍰️ The record bytes one step parses.
const BATCH_BYTES: usize = 48 * 1024;
/// 🧮️ The records one step takes from a shapefile or a parsed topology.
const BATCH_RECORDS: usize = 250;

/// 🚦️ What the next step works on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Unpacking,
    Scanning,
    Features,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Json,
    Gpx,
    Kml,
    Csv,
    Wkt,
}

impl Kind {
    fn label(self) -> &'static str {
        match self {
            Self::Json => "gismap←geojson",
            Self::Gpx => "gismap←gpx",
            Self::Kml => "gismap←kml",
            Self::Csv => "gismap←csv",
            Self::Wkt => "gismap←wkt",
        }
    }
}

struct Text {
    kind: Kind,
    bytes: Vec<u8>,
    scan: Scan,
    at: usize,
    scanned: bool,
    spans: Vec<Span>,
    next: usize,
    reference: Option<String>,
}

struct Layer {
    shp: Vec<u8>,
    dbf: Option<Vec<u8>>,
    prj: Option<Vec<u8>>,
    cpg: Option<Vec<u8>>,
    opened: Option<(Option<CoordinateSystem>, Option<shapefile::Table>)>,
    at: usize,
    records: usize,
}

enum Part {
    Unpack { kmz: bool, unpacking: Box<Unpacking> },
    Text(Box<Text>),
    Layer(Box<Layer>),
    Topology(Vec<u8>),
    Ready { label: &'static str, features: Vec<GeoJsonFeature>, next: usize },
}

/// 📖️ One file on its way to map features.
pub struct Reading {
    file: Vec<u8>,
    parts: VecDeque<Part>,
    import: GeoJsonMapImport,
    checked: [usize; 3],
    without_geometry: usize,
}

fn text(kind: Kind, mut bytes: Vec<u8>) -> Result<Part, TextError> {
    bounded_source(kind.label(), &bytes)?;
    if bytes.starts_with(b"\xef\xbb\xbf") {
        bytes.drain(..3);
    }
    let scan = match kind {
        Kind::Json => Scan::Json(Default::default()),
        Kind::Gpx => Scan::xml("gpx", &["wpt", "rte", "trk"], true),
        Kind::Kml => Scan::xml("kml", &["Placemark"], false),
        Kind::Csv => Scan::Csv(Default::default()),
        Kind::Wkt => Scan::Wkt(Default::default()),
    };
    Ok(Part::Text(Box::new(Text { kind, bytes, scan, at: 0, scanned: false, spans: Vec::new(), next: 0, reference: None })))
}

fn layer(shp: Vec<u8>, dbf: Option<Vec<u8>>, prj: Option<Vec<u8>>, cpg: Option<Vec<u8>>) -> Part {
    Part::Layer(Box::new(Layer { shp, dbf, prj, cpg, opened: None, at: 0, records: 0 }))
}

fn hidden(name: &str) -> bool {
    name.starts_with("__MACOSX/") || name.rsplit('/').next().is_some_and(|base| base.starts_with("._"))
}

fn ending<'a>(name: &'a str) -> Option<(&'a str, String)> {
    name.rsplit_once('.').map(|(stem, ending)| (stem, ending.to_ascii_lowercase()))
}

/// 🧩️ The parts an unpacked archive holds: the KML of a KMZ, or every layer of a zipped Shapefile.
fn unpacked(kmz: bool, mut entries: Vec<(String, Vec<u8>)>) -> Result<Vec<Part>, TextError> {
    if kmz {
        let at = entries.iter().position(|(name, _)| name.eq_ignore_ascii_case("doc.kml")).unwrap_or(0);
        if entries.is_empty() {
            return Err(import_error("gismap←kmz", "the archive holds no .kml file"));
        }
        return text(Kind::Kml, entries.swap_remove(at).1).map(|part| vec![part]);
    }
    let stems: Vec<String> = entries.iter().filter_map(|(name, _)| ending(name).filter(|(_, ending)| ending == "shp").map(|(stem, _)| stem.to_ascii_lowercase())).collect();
    if stems.is_empty() {
        return Err(import_error(shp_in::LABEL, "the archive holds no .shp file"));
    }
    let mut take = |stem: &str, wanted: &str| {
        let at = entries.iter().position(|(name, _)| ending(name).is_some_and(|(found, ending)| found.eq_ignore_ascii_case(stem) && ending == wanted))?;
        Some(entries.swap_remove(at).1)
    };
    Ok(stems.iter().map(|stem| layer(take(stem, "shp").unwrap_or_default(), take(stem, "dbf"), take(stem, "prj"), take(stem, "cpg"))).collect())
}

impl Text {
    /// 🧾️ The document of the records `from..to`, in the frame their format needs.
    fn batch(&self, from: usize, to: usize) -> Result<String, TextError> {
        let slice = |range: std::ops::Range<usize>| std::str::from_utf8(&self.bytes[range]).map_err(|error| import_error(self.kind.label(), error));
        let records = self.spans[from..to].iter().map(|span| slice(span.range.clone())).collect::<Result<Vec<_>, _>>()?;
        Ok(match self.kind {
            Kind::Json => format!("{{\"type\":\"FeatureCollection\"{},\"features\":[{}]}}", self.reference.as_deref().unwrap_or_default(), records.join(",")),
            Kind::Gpx => format!("<gpx>{}</gpx>", records.concat()),
            Kind::Kml => format!("<kml>{}</kml>", records.concat()),
            Kind::Csv => std::iter::once(slice(self.spans[0].range.clone())?).chain(records).collect::<Vec<_>>().join("\r\n"),
            Kind::Wkt => records.join("\n"),
        })
    }

    /// 🏁️ Settles a finished scan: `Some` when the file is one document that cannot be split.
    fn settle(&mut self) -> Result<Option<Part>, TextError> {
        match &self.scan {
            Scan::Json(json) => {
                let whole = |bytes: &[u8]| -> Result<Part, TextError> {
                    let text = std::str::from_utf8(bytes).map_err(|error| import_error(Kind::Json.label(), error))?;
                    let topology = text.contains("\"Topology\"") && serde_json::from_str::<Value>(text).is_ok_and(|document| document.get("type").and_then(Value::as_str) == Some("Topology"));
                    Ok(if topology { Part::Topology(bytes.to_vec()) } else { Part::Ready { label: Kind::Json.label(), features: json_in::features(text)?, next: 0 } })
                };
                let Some(array) = json.array.clone() else { return whole(&self.bytes).map(Some) };
                let skeleton = [&self.bytes[..array.start], &self.bytes[array.end..]].concat();
                let document: Value = serde_json::from_slice(&skeleton).map_err(|error| import_error(Kind::Json.label(), error))?;
                if document.get("type").and_then(Value::as_str) != Some("FeatureCollection") {
                    return whole(&self.bytes).map(Some);
                }
                self.reference = document.get("crs").map(|crs| format!(",\"crs\":{crs}"));
                if let Some(reference) = &self.reference {
                    json_in::features(&format!("{{\"type\":\"FeatureCollection\"{reference},\"features\":[]}}"))?;
                }
            }
            Scan::Csv(_) => {
                let header = self.spans.first().map(|span| &self.bytes[span.range.clone()]);
                let header = header.ok_or_else(|| import_error(Kind::Csv.label(), "the file has no header row"))?;
                csv_in::features(std::str::from_utf8(header).map_err(|error| import_error(Kind::Csv.label(), error))?, 0)?;
                self.next = 1;
            }
            _ => {}
        }
        Ok(None)
    }
}

impl Reading {
    /// 📨️ Starts on a file of the exchange format `format`.
    pub fn new(format: &str, file: Vec<u8>) -> Result<Self, TextError> {
        let archived = |file: &[u8], kmz: bool, label: &str| {
            let wanted = |name: &str| !hidden(name) && ending(name).is_some_and(|(_, ending)| if kmz { ending == "kml" } else { matches!(ending.as_str(), "shp" | "dbf" | "prj" | "cpg") });
            Unpacking::open(label, file, wanted).map(|unpacking| Part::Unpack { kmz, unpacking: Box::new(unpacking) })
        };
        let (file, part) = match format {
            "kmz" => {
                let part = archived(&file, true, "gismap←kmz")?;
                (file, part)
            }
            "shp" if file.starts_with(b"PK") => {
                let part = archived(&file, false, shp_in::LABEL)?;
                (file, part)
            }
            "shp" => (Vec::new(), layer(bounded_source(shp_in::LABEL, &file).map(<[u8]>::to_vec)?, None, None, None)),
            "topojson" => (Vec::new(), Part::Topology(file)),
            "geojson" => (Vec::new(), text(Kind::Json, file)?),
            "gpx" => (Vec::new(), text(Kind::Gpx, file)?),
            "kml" => (Vec::new(), text(Kind::Kml, file)?),
            "csv" => (Vec::new(), text(Kind::Csv, file)?),
            "wkt" => (Vec::new(), text(Kind::Wkt, file)?),
            other => return Err(import_error("gismap", format!("no reader for \"{other}\""))),
        };
        Ok(Self { file, parts: VecDeque::from([part]), import: GeoJsonMapImport::default(), checked: [0; 3], without_geometry: 0 })
    }

    /// 🏷️ Captions the features with their names, `language` being that of the person importing.
    pub fn caption(&mut self, language: &str) {
        self.import.caption(language);
    }

    /// 🪞️ Takes the features up as copied from a map.
    pub fn verbatim(&mut self) {
        self.import.verbatim();
    }

    /// 🕳️ The records dropped because they have no geometry, complete once [`Reading::step`] has answered.
    pub fn without_geometry(&self) -> usize {
        self.without_geometry + self.import.without_geometry()
    }

    /// 🚦️ What the next step works on.
    pub fn stage(&self) -> Stage {
        match self.parts.front() {
            Some(Part::Unpack { .. }) => Stage::Unpacking,
            Some(Part::Text(text)) if !text.scanned => Stage::Scanning,
            _ => Stage::Features,
        }
    }

    /// ➕️ Takes features up and refuses any the map cannot draw.
    fn take_up(&mut self, label: &str, features: &[GeoJsonFeature]) -> Result<(), TextError> {
        self.import.push(features);
        let document = self.import.document();
        for ((collection, list), checked) in [("positions", &document.positions), ("routes", &document.routes), ("regions", &document.regions)].into_iter().zip(&mut self.checked) {
            for feature in &list[*checked..] {
                if let Some(fault) = crate::schema::feature::geometry_fault(collection, &feature.data) {
                    return Err(import_error(label, format!("feature \"{}\": {fault}", feature.id)));
                }
            }
            *checked = list.len();
        }
        Ok(())
    }

    /// ▶️ One bounded step; the features and the ids that had to change once the whole file is read.
    pub fn step(&mut self) -> Result<Option<(GisMapSnapshot, RenamedIds)>, TextError> {
        let Some(part) = self.parts.pop_front() else {
            self.without_geometry = self.without_geometry();
            return Ok(Some(std::mem::take(&mut self.import).finish()));
        };
        match part {
            Part::Unpack { kmz, mut unpacking } => match unpacking.step(if kmz { "gismap←kmz" } else { shp_in::LABEL }, &self.file, UNPACK_BYTES)? {
                Some(entries) => {
                    self.file = Vec::new();
                    self.parts.extend(unpacked(kmz, entries)?);
                }
                None => self.parts.push_front(Part::Unpack { kmz, unpacking }),
            },
            Part::Text(mut text) if !text.scanned => {
                text.scanned = text.scan.step(&text.bytes, &mut text.at, SCAN_BYTES, &mut text.spans).map_err(|error| import_error(text.kind.label(), error))?;
                let whole = if text.scanned { text.settle()? } else { None };
                self.parts.push_front(whole.unwrap_or(Part::Text(text)));
            }
            Part::Text(mut text) if text.next < text.spans.len() => {
                let (from, srid) = (text.next, text.spans[text.next].srid);
                let mut bytes = 0;
                while text.next < text.spans.len() && bytes < BATCH_BYTES && text.spans[text.next].srid == srid {
                    bytes += text.spans[text.next].range.len() + 1;
                    text.next += 1;
                }
                let document = text.batch(from, text.next)?;
                let features = match text.kind {
                    Kind::Json => json_in::features(&document)?,
                    Kind::Gpx => gpx_in::features(document.as_bytes())?,
                    Kind::Kml => kml_in::features(document.as_bytes())?,
                    Kind::Csv => csv_in::features(&document, from - 1)?,
                    Kind::Wkt => wkt_in::features(&document, srid)?,
                };
                self.take_up(text.kind.label(), &features)?;
                self.parts.push_front(Part::Text(text));
            }
            Part::Text(_) => {}
            Part::Layer(mut layer) => {
                let failed = |error: shapefile::ShapefileError| import_error(shp_in::LABEL, error);
                let Some((system, table)) = &layer.opened else {
                    let system = layer.prj.as_deref().map(|prj| CoordinateSystem::from_definition(&String::from_utf8_lossy(prj)).map_err(|system| unsupported_system(shp_in::LABEL, &system))).transpose()?;
                    layer.at = shapefile::first_record(&layer.shp).map_err(failed)?;
                    let cpg = layer.cpg.as_deref().map(String::from_utf8_lossy);
                    let table = layer.dbf.as_deref().map(|dbf| shapefile::Table::open(dbf, cpg.as_deref())).transpose().map_err(failed)?;
                    layer.opened = Some((system, table));
                    self.parts.push_front(Part::Layer(layer));
                    return Ok(None);
                };
                let mut features = Vec::new();
                for _ in 0..BATCH_RECORDS {
                    if layer.at >= layer.shp.len() {
                        break;
                    }
                    let shape: Option<Shape> = shapefile::next_record(&layer.shp, &mut layer.at).map_err(failed)?;
                    let row = match (table, layer.dbf.as_deref()) {
                        (Some(table), Some(dbf)) if layer.records < table.len() => table.row(dbf, layer.records),
                        (Some(_), _) => return Err(failed(shapefile::ShapefileError::Damaged("attribute table"))),
                        _ => Some(Vec::new()),
                    };
                    layer.records += 1;
                    match (shape, row) {
                        (Some(shape), Some(row)) => features.push(shp_in::feature(shape, row, *system)?),
                        (None, Some(_)) => self.without_geometry += 1,
                        _ => {}
                    }
                }
                let done = layer.at >= layer.shp.len();
                if done && table.as_ref().is_some_and(|table| table.len() != layer.records) {
                    return Err(failed(shapefile::ShapefileError::Damaged("attribute table")));
                }
                self.take_up(shp_in::LABEL, &features)?;
                if !done {
                    self.parts.push_front(Part::Layer(layer));
                }
            }
            Part::Topology(bytes) => {
                let document: Value = serde_json::from_slice(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes)).map_err(|error| import_error("gismap←topojson", error))?;
                self.parts.push_front(Part::Ready { label: "gismap←topojson", features: topojson_in::features(&document)?, next: 0 });
            }
            Part::Ready { label, features, next } => {
                let end = (next + BATCH_RECORDS).min(features.len());
                self.take_up(label, &features[next..end])?;
                if end < features.len() {
                    self.parts.push_front(Part::Ready { label, features, next: end });
                }
            }
        }
        Ok(None)
    }
}
