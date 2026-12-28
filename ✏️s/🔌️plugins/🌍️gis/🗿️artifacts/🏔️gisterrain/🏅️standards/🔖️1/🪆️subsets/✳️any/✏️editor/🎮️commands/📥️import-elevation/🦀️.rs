//! 📂️ Opens a local elevation file in the terrain editor: Esri ASCII Grid, XYZ text, SRTM tile, GeoTIFF or grey PNG.

use crate::mutations::{GisTerrainMutation, ReplaceElevationSource};
use crate::schema::snapshot::{ElevationSource, GisTerrainSnapshot};
use super::{local_file, media};
use semio_s_artifact_gis_gisterrain_inferences::standards::v1::subsets::any::io::elevation_raster::{self, EXTENSIONS, ImportOptions, SystemChoice};
use semio_s_artifact_gis_gisterrain_inferences::standards::v1::subsets::any::io::exchange::Notice;
use ascii_grid::Error;
/// 📏️ The largest ASCII Grid, XYZ, GeoTIFF or PNG file one import takes.
pub const MAX_FILE_BYTES: u32 = elevation_raster::MAX_FILE_BYTES as u32;
/// 📏️ The largest file of all, a one arc second SRTM tile: what a picker or a drop may hand over.
pub const MAX_PICK_BYTES: u32 = elevation_raster::MAX_HGT_BYTES as u32;
/// 📡️ The largest payload the file command takes.
pub const MAX_PAYLOAD_BYTES: usize = elevation_raster::MAX_PAYLOAD_BYTES;
use semio_framework_value::DslValue;
use semio_plugin::{ActionArgDef, ActionArgOption, ArgSchema, ArtifactView, ConfigView, Effect, Emit, Fault, FaultCode, FaultOrigin, NoConfig, NoConfigMutation, RequestId};
use semio_ui_locale::LocalizedLabel;

pub const REQUEST_ACTION: &str = "importElevationGrid";
pub const FILE_ACTION: &str = "importElevationGridFile";

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "import-elevation-grid")]
pub struct ImportElevationGrid {
    pub system: String,
    pub zone: u32,
    pub lowest: f64,
    pub highest: f64,
}

/// 🎛️ The chosen reference system and PNG heights of an action, the defaults where it states none.
fn choice(args: &DslValue) -> Result<ImportElevationGrid, Fault> {
    let number = |key: &str, default: f64| match args.get(key) {
        None | Some(DslValue::Null) => Ok(default),
        Some(value) => value.as_f64().filter(|value| value.is_finite()).ok_or_else(|| Error::HeightRange.fault()),
    };
    let system = args.get("system").and_then(DslValue::as_str).unwrap_or("auto").to_owned();
    let zone = number("zone", 32.0)?;
    let zone = (zone.fract() == 0.0 && (1.0..=60.0).contains(&zone)).then_some(zone as u32).ok_or_else(|| Error::CoordinateSystem.fault())?;
    SystemChoice::parse(&system, zone).ok_or_else(|| Error::CoordinateSystem.fault())?;
    let (lowest, highest) = (number("lowest", 0.0)?, number("highest", 1000.0)?);
    if lowest >= highest {
        return Err(Error::HeightRange.fault());
    }
    Ok(ImportElevationGrid { system, zone, lowest, highest })
}

impl ImportElevationGrid {
    pub fn from_action(args: &DslValue) -> Result<Self, Fault> {
        choice(args)
    }

    fn arguments(&self) -> DslValue {
        use semio_framework_value::ToValue;
        DslValue::object([("system".into(), self.system.to_value()), ("zone".into(), self.zone.to_value()), ("lowest".into(), self.lowest.to_value()), ("highest".into(), self.highest.to_value())])
    }
}

/// 🎚️ The reference system and PNG height fields of the import.
pub fn action_arguments() -> Vec<ActionArgDef> {
    let option = |(id, en, de): (&str, &str, &str)| ActionArgOption::new(id, LocalizedLabel::native(en, de));
    let labels = [
        ("From the File", "Aus der Datei"), ("Unknown: Around the Current Terrain", "Unbekannt: um das aktuelle Gelände"), ("WGS84 / ETRS89 Degrees", "WGS84 / ETRS89 in Grad"), ("Web Mercator", "Web Mercator"),
        ("UTM North", "UTM Nord"), ("UTM South", "UTM Süd"), ("Swiss LV95", "Schweizer LV95"), ("Swiss LV03", "Schweizer LV03"),
    ];
    let systems = SystemChoice::IDS.into_iter().zip(labels).map(|(id, (en, de))| option((id, en, de))).collect();
    let number = |id, en, de, schema, default: f64| ActionArgDef::with_schema(id, LocalizedLabel::native(en, de), schema).default_value(&default);
    vec![
        ActionArgDef::select("system", LocalizedLabel::native("Reference System", "Bezugssystem"), systems).default_value(&"auto"),
        ActionArgDef::with_schema("zone", LocalizedLabel::native("UTM Zone", "UTM-Zone"), ArgSchema::number(Some(1.0), Some(60.0), Some(1.0), true)).default_value(&32_u32),
        number("lowest", "PNG Black (m)", "PNG Schwarz (m)", ArgSchema::number(None, None, None, false), 0.0),
        number("highest", "PNG White (m)", "PNG Weiß (m)", ArgSchema::number(None, None, None, false), 1000.0),
    ]
}

pub fn handle(command: &ImportElevationGrid, _: &ArtifactView<'_, GisTerrainSnapshot>, _: &ConfigView<'_, NoConfig>) -> Result<Emit<GisTerrainMutation, NoConfigMutation>, Fault> {
    Ok(Emit::effect(Effect::RequestFileOpen {
        req: RequestId(0x45534752), accept: EXTENSIONS.join(","), read_as: Some("dataUrl".into()),
        import_action: FILE_ACTION.into(), args: Some(command.arguments()), multiple: false, max_file_bytes: Some(MAX_PICK_BYTES),
    }))
}

pub mod file {
    use super::*;

    /// 📄️ One picked or dropped file: `payload` is a base64 data URL, or the text of a grid as it is.
    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-elevation-grid-file")]
    pub struct ImportElevationGridFile {
        pub payload: String,
        pub name: String,
        pub system: String,
        pub zone: u32,
        pub lowest: f64,
        pub highest: f64,
    }

    impl ImportElevationGridFile {
        /// 📝️ A grid given as text, with the default choices.
        pub fn text(payload: impl Into<String>) -> Self {
            Self { payload: payload.into(), name: String::new(), system: "auto".into(), zone: 32, lowest: 0.0, highest: 1000.0 }
        }

        /// 📦️ Moves the bounded, complete picker payload into the retained command.
        pub fn receive(args: &mut Option<DslValue>) -> Result<Self, Fault> {
            let chosen = choice(args.as_ref().unwrap_or(&DslValue::Null))?;
            let name = args.as_ref().and_then(|args| args.get("name")).and_then(DslValue::as_str).unwrap_or_default().to_owned();
            let payload = local_file::receive(args, MAX_PAYLOAD_BYTES as u32).ok_or_else(|| Error::FileSize.fault())?;
            Ok(Self { payload, name, system: chosen.system, zone: chosen.zone, lowest: chosen.lowest, highest: chosen.highest })
        }

        /// 🎛️ What the reader is told about this file.
        pub(crate) fn options(&self) -> Result<ImportOptions<'_>, Fault> {
            let system = SystemChoice::parse(&self.system, self.zone).ok_or_else(|| Error::CoordinateSystem.fault())?;
            Ok(ImportOptions { name: &self.name, system, lowest: self.lowest, highest: self.highest })
        }
    }

    pub fn handle(file: &ImportElevationGridFile, doc: &ArtifactView<'_, GisTerrainSnapshot>, _: &ConfigView<'_, NoConfig>) -> Result<Emit<GisTerrainMutation, NoConfigMutation>, Fault> {
        let (source, notices) = elevation_raster::import(&file.payload, file.options()?, doc.snapshot).map_err(import_fault)?;
        Ok(publication(doc.snapshot, source, &notices, None))
    }
}

/// 📣️ One elevation replacement, none when nothing changes, with the import's notifications.
fn publication(current: &GisTerrainSnapshot, source: ElevationSource, notices: &[Notice], view: Option<&semio_plugin::ViewModel>) -> Emit<GisTerrainMutation, NoConfigMutation> {
    let mut emit = if current.elevation_source.as_ref() == Some(&source) {
        Emit::default()
    } else {
        Emit::mutations(vec![GisTerrainMutation::ReplaceElevationSource(ReplaceElevationSource { new_elevation_source: Some(source) })])
    };
    emit.effects = media::notify(notices, view);
    emit.effects.push(media::frame_terrain());
    emit
}

/// 🚫️ The fault of a refused grid: its own, or the mesh import's where placing or sampling failed.
fn import_fault(error: ascii_grid::ImportError) -> Fault {
    match error {
        ascii_grid::ImportError::Grid(error) => error.fault(),
        ascii_grid::ImportError::Surface(error) => media::MediaFault::Exchange(error).fault(),
    }
}

pub(super) trait ErrorNotice {
    fn details(self) -> (&'static str, &'static str, &'static str);
    fn fault(self) -> Fault;
}

impl ErrorNotice for Error {
    fn fault(self) -> Fault {
        let (code, en, _) = self.details();
        Fault::new(FaultOrigin::App, FaultCode::new(code), en)
    }

    fn details(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::FileSize => ("gis.terrain.import.size", "Choose a complete elevation file of 16 MB or smaller, or an SRTM tile.", "Wähle eine vollständige Höhendatei mit höchstens 16 MB oder eine SRTM-Kachel."),
            Self::Header => ("gis.terrain.import.header", "The file header is incomplete or its points do not form a regular grid. An ASCII Grid needs dimensions, cell size or DX and DY, and a matching corner or centre origin.", "Der Dateikopf ist unvollständig oder die Punkte bilden kein regelmäßiges Raster. Ein ASCII-Raster benötigt Abmessungen, Zellgröße oder DX und DY sowie zusammengehörige Eck- oder Mittelpunktkoordinaten."),
            Self::Bounds => ("gis.terrain.import.bounds", "The extent of the grid is not a valid area in the chosen reference system.", "Die Ausdehnung des Rasters ist im gewählten Bezugssystem keine gültige Fläche."),
            Self::Dimensions => ("gis.terrain.import.dimensions", "Choose an elevation grid with at least 2 samples on each axis and at most 36 million samples.", "Wähle ein Höhenraster mit mindestens 2 Rasterpunkten pro Achse und höchstens 36 Millionen Rasterpunkten."),
            Self::Samples => ("gis.terrain.import.samples", "Supply the declared number of finite heights in metres, between -2147483 and 2147483.", "Gib die angegebene Anzahl endlicher Höhenwerte in Metern an, zwischen -2147483 und 2147483."),
            Self::Format => ("gis.terrain.import.format", "Choose an ASCII Grid, XYZ, SRTM (.hgt), GeoTIFF or PNG file.", "Wähle eine ASCII-Raster-, XYZ-, SRTM- (.hgt), GeoTIFF- oder PNG-Datei."),
            Self::Truncated => ("gis.terrain.import.truncated", "The file is incomplete.", "Die Datei ist unvollständig."),
            Self::Encoding => ("gis.terrain.import.encoding", "The file did not arrive intact. Choose it again.", "Die Datei kam nicht unversehrt an. Wähle sie erneut."),
            Self::Unsupported => ("gis.terrain.import.unsupported", "This variant is not supported. GeoTIFF: one band of 16 or 32 bit integers or 32 bit floats, stored, PackBits, LZW or Deflate. PNG: 8 or 16 bit grey without interlacing.", "Diese Variante wird nicht unterstützt. GeoTIFF: ein Kanal mit 16- oder 32-Bit-Ganzzahlen oder 32-Bit-Gleitkommazahlen, unkomprimiert, PackBits, LZW oder Deflate. PNG: 8 oder 16 Bit Graustufen ohne Interlacing."),
            Self::Georeference => ("gis.terrain.import.georeference", "The GeoTIFF has no usable north-up georeference.", "Die GeoTIFF-Datei hat keine verwendbare, nach Norden ausgerichtete Georeferenz."),
            Self::CoordinateSystem => ("gis.terrain.import.system", "The reference system is not known. Choose WGS84, ETRS89, Web Mercator, UTM, LV95 or LV03, or import it as unknown.", "Das Bezugssystem ist nicht bekannt. Wähle WGS84, ETRS89, Web Mercator, UTM, LV95 oder LV03 oder importiere es als unbekannt."),
            Self::TileName => ("gis.terrain.import.tile", "An SRTM tile needs its original name, such as N46E007.hgt.", "Eine SRTM-Kachel braucht ihren ursprünglichen Namen, etwa N46E007.hgt."),
            Self::HeightRange => ("gis.terrain.import.heights", "The height of black must be below the height of white.", "Die Höhe für Schwarz muss unter der Höhe für Weiß liegen."),
            Self::Missing => ("gis.terrain.export.missing", "This terrain has no saved elevation grid.", "Dieses Gelände hat kein gespeichertes Höhenraster."),
        }
    }
}

/// 🔔️ Registers the native notifications for file admission and encoding faults.
pub(crate) fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
    static NOTICES: std::sync::LazyLock<[(&'static str, LocalizedLabel); 14]> = std::sync::LazyLock::new(|| {
        [Error::FileSize, Error::Header, Error::Bounds, Error::Dimensions, Error::Samples, Error::Missing, Error::Format, Error::Truncated, Error::Encoding, Error::Unsupported, Error::Georeference, Error::CoordinateSystem, Error::TileName, Error::HeightRange].map(|error| {
            let (code, en, de) = error.details();
            (code, LocalizedLabel::native(en, de))
        })
    });
    NOTICES.as_slice()
}

pub(super) mod ascii_grid {
    pub(in super::super) use semio_s_artifact_gis_gisterrain_inferences::standards::v1::subsets::any::io::text::ascii_grid::{Error, ImportError, MAX_CELL_BYTES, MAX_HEADER_BYTES, encode, encode_header, write_row};

    #[cfg(test)]
    pub(super) fn decode(text: &str) -> Result<super::ElevationSource, ImportError> {
        semio_s_artifact_gis_gisterrain_inferences::standards::v1::subsets::any::io::text::ascii_grid::decode(text, super::MAX_FILE_BYTES as usize)
    }
}

#[path = "⏩️work/🦀️.rs"]
pub(crate) mod work;

#[path = "📤️export/🦀️.rs"]
pub mod export;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
