//! 🚪️ Canonical foreign-format routes use the original native snapshot receiver.
use semio_os_kernel::io::io_mechanism::{ArchiveChildren,Serializer,Deserializer,IoEntry,IoRunControl,serializer_entry,deserializer_entry};
use semio_framework_artifact_reference::{Dialect,StandardId,SubsetId};
use semio_framework_value::{ValueError,ValueRefusalKind};
use semio_framework_diagnostic::notice::Noticed;
use semio_framework::io_schema::{IoPayload,IoOutcome,IoError,IoFidelity,IoResult};
use std::sync::OnceLock;
use crate::standards::v1::subsets::any::io::board_diagnostic;
use crate::standards::v1::subsets::any::io::export::serializers::artifacts as writers;
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts as readers;
use crate::Puzzle2dSnapshot as Snapshot;

/// 🏷️ The native puzzle2d dialect every foreign-format route starts from.
pub const NATIVE:Dialect=Dialect{artifact_kind:"s.puzzle.puzzle2d",standard:StandardId("1"),subset:SubsetId::ANY};
fn failure(error:semio_framework_diagnostic::TextError)->IoError{IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue,error.to_string()))}
fn text(bytes:Vec<u8>)->IoResult<IoPayload>{String::from_utf8(bytes).map(|text|IoOutcome::clean(IoPayload::Text(text))).map_err(|_|IoError::from_value_error(ValueError::literal(ValueRefusalKind::InvalidValue,"declared text format must produce UTF8")))}
fn written(result:Result<Noticed<Vec<u8>>,semio_framework_diagnostic::TextError>,carry:fn(Vec<u8>)->IoResult<IoPayload>)->IoResult<IoPayload>{let Noticed{value,notices}=result.map_err(failure)?;carry(value).map(|outcome|IoOutcome{value:outcome.value,diagnostics:notices.iter().map(board_diagnostic).collect()})}
fn binary(bytes:Vec<u8>)->IoResult<IoPayload>{Ok(IoOutcome::clean(IoPayload::Binary(bytes)))}
fn read(result:Result<Noticed<Snapshot>,semio_framework_diagnostic::TextError>)->IoResult<Snapshot>{result.map(|board|IoOutcome{diagnostics:board.notices.iter().map(board_diagnostic).collect(),value:board.value}).map_err(failure)}
fn bytes(payload:&IoPayload)->&[u8]{match payload{IoPayload::Binary(bytes)=>bytes,IoPayload::Text(text)=>text.as_bytes()}}

const DWG:Dialect=Dialect{artifact_kind:"s.stdio.dwg",standard:StandardId("ac1024"),subset:SubsetId::ANY};
#[path="🔀️hubs/🦀️.rs"]
pub mod hubs;

pub struct DwgFormat;
impl Serializer<Snapshot> for DwgFormat{
 const INTO:Dialect=DWG;
 const FIDELITY:IoFidelity=IoFidelity::Lossy;
 async fn serialize(from:&Snapshot,_:&ArchiveChildren,control:&mut IoRunControl<'_,'_>)->IoResult<IoPayload>{control.checkpoint().map_err(IoError::from_value_error)?;written(writers::dwg::v_ac1024::any::serialize_reporting(from),binary)}
}
const DXF:Dialect=Dialect{artifact_kind:"s.stdio.dxf",standard:StandardId("r12"),subset:SubsetId::ANY};
pub struct DxfFormat;
impl Serializer<Snapshot> for DxfFormat{
 const INTO:Dialect=DXF;
 const FIDELITY:IoFidelity=IoFidelity::Lossy;
 async fn serialize(from:&Snapshot,_:&ArchiveChildren,control:&mut IoRunControl<'_,'_>)->IoResult<IoPayload>{control.checkpoint().map_err(IoError::from_value_error)?;written(writers::dxf::v_r12::any::serialize_reporting(from),text)}
}
const JSON:Dialect=Dialect{artifact_kind:"s.stdio.json",standard:StandardId("rfc8259"),subset:SubsetId::ANY};
pub struct JsonFormat;
impl Serializer<Snapshot> for JsonFormat{
 const OWNED_FACTORY:Option<semio_os_kernel::io::io_mechanism::OwnedSerializerFactory>=Some(super::owned::JSON_FACTORY);
 const INTO:Dialect=JSON;
 const FIDELITY:IoFidelity=IoFidelity::Exact;
 async fn serialize(from:&Snapshot,_:&ArchiveChildren,control:&mut IoRunControl<'_,'_>)->IoResult<IoPayload>{control.checkpoint().map_err(IoError::from_value_error)?;crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::any::serialize_bytes(from).map_err(failure).and_then(text)}
}
impl Deserializer<Snapshot> for JsonFormat{
 const FROM:Dialect=JSON;
 const FIDELITY:IoFidelity=IoFidelity::Exact;
 async fn deserialize(payload:&IoPayload,control:&mut IoRunControl<'_,'_>)->IoResult<Snapshot>{control.checkpoint().map_err(IoError::from_value_error)?;crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::deserialize_bytes(bytes(payload)).map(IoOutcome::clean).map_err(failure)}
}
const PNG:Dialect=Dialect{artifact_kind:"s.stdio.png",standard:StandardId("1.2"),subset:SubsetId::ANY};
pub struct PngFormat;
impl Serializer<Snapshot> for PngFormat{
 const INTO:Dialect=PNG;
 const FIDELITY:IoFidelity=IoFidelity::Lossy;
 async fn serialize(from:&Snapshot,_:&ArchiveChildren,control:&mut IoRunControl<'_,'_>)->IoResult<IoPayload>{control.checkpoint().map_err(IoError::from_value_error)?;written(writers::png::v1_2::any::serialize_reporting(from),binary)}
}
const SVG:Dialect=Dialect{artifact_kind:"s.stdio.svg",standard:StandardId("1.1"),subset:SubsetId::ANY};
pub struct SvgFormat;
impl Serializer<Snapshot> for SvgFormat{
 const INTO:Dialect=SVG;
 const FIDELITY:IoFidelity=IoFidelity::Lossy;
 async fn serialize(from:&Snapshot,_:&ArchiveChildren,control:&mut IoRunControl<'_,'_>)->IoResult<IoPayload>{control.checkpoint().map_err(IoError::from_value_error)?;written(writers::svg::v1_1::any::serialize_reporting(from),text)}
}
const TXT:Dialect=Dialect{artifact_kind:"s.stdio.txt",standard:StandardId("utf-8"),subset:SubsetId::ANY};
pub struct TxtFormat;
impl Serializer<Snapshot> for TxtFormat{
 const INTO:Dialect=TXT;
 const FIDELITY:IoFidelity=IoFidelity::Exact;
 async fn serialize(from:&Snapshot,_:&ArchiveChildren,control:&mut IoRunControl<'_,'_>)->IoResult<IoPayload>{control.checkpoint().map_err(IoError::from_value_error)?;crate::standards::v1::subsets::any::io::export::serializers::artifacts::txt::v_utf_8::any::serialize_bytes(from).map_err(failure).and_then(text)}
}
impl Deserializer<Snapshot> for TxtFormat{
 const FROM:Dialect=TXT;
 const FIDELITY:IoFidelity=IoFidelity::Exact;
 async fn deserialize(payload:&IoPayload,control:&mut IoRunControl<'_,'_>)->IoResult<Snapshot>{control.checkpoint().map_err(IoError::from_value_error)?;crate::standards::v1::subsets::any::io::import::deserializers::artifacts::txt::v_utf_8::any::deserialize_bytes(bytes(payload)).map(IoOutcome::clean).map_err(failure)}
}

const PDF:Dialect=Dialect{artifact_kind:"s.stdio.pdf",standard:StandardId("1.4"),subset:SubsetId::ANY};
pub struct PdfFormat;
impl Serializer<Snapshot> for PdfFormat{
 const INTO:Dialect=PDF;
 const FIDELITY:IoFidelity=IoFidelity::Lossy;
 async fn serialize(from:&Snapshot,_:&ArchiveChildren,control:&mut IoRunControl<'_,'_>)->IoResult<IoPayload>{control.checkpoint().map_err(IoError::from_value_error)?;written(writers::pdf::v1_4::any::serialize_reporting(from),binary)}
}
impl Deserializer<Snapshot> for SvgFormat{
 const FROM:Dialect=SVG;
 const FIDELITY:IoFidelity=IoFidelity::Lossy;
 async fn deserialize(payload:&IoPayload,control:&mut IoRunControl<'_,'_>)->IoResult<Snapshot>{control.checkpoint().map_err(IoError::from_value_error)?;read(readers::svg::v1_1::any::deserialize_reporting(bytes(payload)))}
}
impl Deserializer<Snapshot> for DxfFormat{
 const FROM:Dialect=DXF;
 const FIDELITY:IoFidelity=IoFidelity::Lossy;
 async fn deserialize(payload:&IoPayload,control:&mut IoRunControl<'_,'_>)->IoResult<Snapshot>{control.checkpoint().map_err(IoError::from_value_error)?;read(readers::dxf::v_r12::any::deserialize_reporting(bytes(payload)))}
}
impl Deserializer<Snapshot> for DwgFormat{
 const FROM:Dialect=DWG;
 const FIDELITY:IoFidelity=IoFidelity::Lossy;
 async fn deserialize(payload:&IoPayload,control:&mut IoRunControl<'_,'_>)->IoResult<Snapshot>{control.checkpoint().map_err(IoError::from_value_error)?;read(readers::dwg::v_ac1024::any::deserialize_reporting(bytes(payload)))}
}
impl Deserializer<Snapshot> for PdfFormat{
 const FROM:Dialect=PDF;
 const FIDELITY:IoFidelity=IoFidelity::Lossy;
 async fn deserialize(payload:&IoPayload,control:&mut IoRunControl<'_,'_>)->IoResult<Snapshot>{control.checkpoint().map_err(IoError::from_value_error)?;read(readers::pdf::v1_4::any::deserialize_reporting(bytes(payload)))}
}

/// 🧾️ The routes this subset owns, freshly built; a composition root extends them with the routes it adds.
pub fn rows()->Vec<IoEntry>{
 vec![
  deserializer_entry::<Snapshot,DwgFormat>(NATIVE),
  deserializer_entry::<Snapshot,DxfFormat>(NATIVE),
  deserializer_entry::<Snapshot,JsonFormat>(NATIVE),
  deserializer_entry::<Snapshot,PdfFormat>(NATIVE),
  deserializer_entry::<Snapshot,SvgFormat>(NATIVE),
  deserializer_entry::<Snapshot,TxtFormat>(NATIVE),
  serializer_entry::<Snapshot,DwgFormat>(NATIVE),
  serializer_entry::<Snapshot,DxfFormat>(NATIVE),
  serializer_entry::<Snapshot,JsonFormat>(NATIVE),
  serializer_entry::<Snapshot,PdfFormat>(NATIVE),
  serializer_entry::<Snapshot,PngFormat>(NATIVE),
  serializer_entry::<Snapshot,SvgFormat>(NATIVE),
  serializer_entry::<Snapshot,TxtFormat>(NATIVE),
 ].into_iter().chain(hubs::rows()).collect()
}

/// 🧾️ The routes this subset owns, built once.
pub fn entries()->&'static [IoEntry]{
 static ENTRIES:OnceLock<Vec<IoEntry>>=OnceLock::new();
 ENTRIES.get_or_init(rows).as_slice()
}
