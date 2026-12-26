//! 📂️ Opens a local Esri ASCII Grid in the terrain editor.

use crate::mutations::{GisTerrainMutation, ReplaceElevationSource};
use crate::schema::snapshot::{ElevationSource, GisTerrainSnapshot};
use super::{local_file, media};
use semio_s_artifact_gis_gisterrain_inferences::standards::v1::subsets::any::io::exchange::Notice;
use ascii_grid::Error;
/// 📏️ The largest ASCII Grid file one import takes: a 1000 × 1000 grid is about 7 MB.
pub const MAX_FILE_BYTES: u32 = 16 * 1024 * 1024;
use semio_framework_value::DslValue;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin, NoConfig, NoConfigMutation};
use semio_ui_locale::LocalizedLabel;

pub const REQUEST_ACTION: &str = "importElevationGrid";
pub const FILE_ACTION: &str = "importElevationGridFile";

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "import-elevation-grid")]
pub struct ImportElevationGrid {}

pub fn handle(_: &ImportElevationGrid, _: &ArtifactView<'_, GisTerrainSnapshot>, _: &ConfigView<'_, NoConfig>) -> Result<Emit<GisTerrainMutation, NoConfigMutation>, Fault> {
    Ok(Emit::effect(local_file::open(0x45534752, ".asc", FILE_ACTION, MAX_FILE_BYTES)))
}

pub mod file {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-elevation-grid-file")]
    pub struct ImportElevationGridFile {
        pub payload: String,
    }

    impl ImportElevationGridFile {
        /// 📦️ Moves the bounded, complete picker text into the retained command.
        pub fn receive(args: &mut Option<DslValue>) -> Result<Self, Fault> {
            local_file::receive(args, MAX_FILE_BYTES).map(|payload| Self { payload }).ok_or_else(|| Error::FileSize.fault())
        }
    }

    pub fn handle(file: &ImportElevationGridFile, doc: &ArtifactView<'_, GisTerrainSnapshot>, _: &ConfigView<'_, NoConfig>) -> Result<Emit<GisTerrainMutation, NoConfigMutation>, Fault> {
        let (source, notices) = ascii_grid::import(&file.payload, doc.snapshot).map_err(import_fault)?;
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
            Self::FileSize => ("gis.terrain.import.size", "Choose a complete ASCII Grid file of 16 MB or smaller.", "Wähle eine vollständige ASCII-Rasterdatei mit höchstens 16 MB."),
            Self::Header => ("gis.terrain.import.header", "The ASCII Grid header requires dimensions, cell size or DX and DY, and a matching corner or centre origin.", "Der ASCII-Rasterkopf benötigt Abmessungen, Zellgröße oder DX und DY sowie zusammengehörige Eck- oder Mittelpunktkoordinaten."),
            Self::Bounds => ("gis.terrain.import.bounds", "The extent of the ASCII Grid is not a valid area.", "Die Ausdehnung des ASCII-Rasters ist keine gültige Fläche."),
            Self::Dimensions => ("gis.terrain.import.dimensions", "Choose an elevation grid with at least 2 samples on each axis.", "Wähle ein Höhenraster mit mindestens 2 Rasterpunkten pro Achse."),
            Self::Samples => ("gis.terrain.import.samples", "Supply the declared number of finite heights in metres, between -2147483 and 2147483.", "Gib die angegebene Anzahl endlicher Höhenwerte in Metern an, zwischen -2147483 und 2147483."),
            Self::Missing => ("gis.terrain.export.missing", "This terrain has no saved elevation grid.", "Dieses Gelände hat kein gespeichertes Höhenraster."),
        }
    }
}

/// 🔔️ Registers the native notifications for file admission and encoding faults.
pub(crate) fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
    static NOTICES: std::sync::LazyLock<[(&'static str, LocalizedLabel); 6]> = std::sync::LazyLock::new(|| {
        [Error::FileSize, Error::Header, Error::Bounds, Error::Dimensions, Error::Samples, Error::Missing].map(|error| {
            let (code, en, de) = error.details();
            (code, LocalizedLabel::native(en, de))
        })
    });
    NOTICES.as_slice()
}

pub(super) mod ascii_grid {
    pub(in super::super) use semio_s_artifact_gis_gisterrain_inferences::standards::v1::subsets::any::io::text::ascii_grid::{Error, GridImport, ImportError, MAX_CELL_BYTES, MAX_HEADER_BYTES, encode, encode_header, write_row};

    pub(super) fn import(text: &str, current: &super::GisTerrainSnapshot) -> Result<(super::ElevationSource, Vec<super::Notice>), ImportError> {
        semio_s_artifact_gis_gisterrain_inferences::standards::v1::subsets::any::io::text::ascii_grid::import(text, super::MAX_FILE_BYTES as usize, current)
    }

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
