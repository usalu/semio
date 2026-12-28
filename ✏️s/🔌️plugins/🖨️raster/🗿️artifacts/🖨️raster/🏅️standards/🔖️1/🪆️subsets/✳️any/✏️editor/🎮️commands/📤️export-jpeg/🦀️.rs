//! 📤️ Export the visible layer composition as a JPEG through a cancellable download job.
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use crate::config::{RasterConfig, RasterConfigMutation};
use semio_plugin::{ArtifactView,ConfigView,Emit,Fault};
use semio_framework_value_derive::{FromValue,ToValue};

/// 🎚️ Quality used when the command names none.
pub const DEFAULT_QUALITY:u8=90;
/// ⬜️ Opaque colour behind transparent pixels when the command names none.
pub const DEFAULT_BACKGROUND:[u8;3]=[255,255,255];

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword="export-jpeg")]
pub struct ExportJpeg {pub quality:Option<u32>,pub background:Option<String>,pub percent:Option<u32>,pub width:Option<u32>,pub height:Option<u32>,pub pixelated:Option<bool>}

impl ExportJpeg {
    /// 🎛️ The quality 1..=100 and `#rrggbb` background this export uses.
    pub fn settings(&self)->Result<(u8,[u8;3]),&'static str> {
        let quality=match self.quality {None=>DEFAULT_QUALITY,Some(value)=>u8::try_from(value).ok().filter(|value|(1..=100).contains(value)).ok_or("raster.export.quality-invalid")?};
        let background=match self.background.as_deref() {
            None|Some("")=>DEFAULT_BACKGROUND,
            Some(text)=>{
                let digits=text.strip_prefix('#').filter(|digits|digits.len()==6&&digits.bytes().all(|digit|digit.is_ascii_hexdigit())).ok_or("raster.export.background-invalid")?;
                let value=u32::from_str_radix(digits,16).map_err(|_|"raster.export.background-invalid")?;
                [(value>>16) as u8,(value>>8) as u8,value as u8]
            }
        };
        Ok((quality,background))
    }
}

pub fn handle(_: &ExportJpeg,_: &ArtifactView<'_,RasterSnapshot>,_: &ConfigView<'_,RasterConfig>)->Result<Emit<RasterMutation,RasterConfigMutation>,Fault> {Err(Fault::from("raster.export-job-required"))}
