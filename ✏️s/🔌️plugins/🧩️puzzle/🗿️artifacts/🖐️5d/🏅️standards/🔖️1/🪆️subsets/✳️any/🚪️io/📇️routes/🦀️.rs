//! 🚪️ Canonical foreign-format routes use the original native snapshot receiver.
use semio_os_kernel::io::io_mechanism::{ArchiveChildren,Serializer,Deserializer,IoEntry,IoRunControl,serializer_entry,deserializer_entry};
use semio_framework_artifact_reference::{Dialect,StandardId,SubsetId};
use semio_framework_value::{ValueError,ValueRefusalKind};
use semio_framework::io_schema::{IoPayload,IoOutcome,IoError,IoFidelity,IoResult};
use std::sync::OnceLock;
use crate::Puzzle5dSnapshot as Snapshot;

const NATIVE:Dialect=Dialect{artifact_kind:"s.puzzle.puzzle5d",standard:StandardId("1"),subset:SubsetId::ANY};
fn failure(error:semio_framework_diagnostic::TextError)->IoError{IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue,error.to_string()))}
fn text(bytes:Vec<u8>)->IoResult<IoPayload>{String::from_utf8(bytes).map(|text|IoOutcome::clean(IoPayload::Text(text))).map_err(|_|IoError::from_value_error(ValueError::literal(ValueRefusalKind::InvalidValue,"declared text format must produce UTF8")))}
fn bytes(payload:&IoPayload)->&[u8]{match payload{IoPayload::Binary(bytes)=>bytes,IoPayload::Text(text)=>text.as_bytes()}}

const JSON:Dialect=Dialect{artifact_kind:"s.stdio.json",standard:StandardId("rfc8259"),subset:SubsetId::ANY};
#[path="🔀️hubs/🦀️.rs"]
pub mod hubs;

pub struct JsonFormat;
impl Serializer<Snapshot> for JsonFormat{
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
 async fn serialize(from:&Snapshot,_:&ArchiveChildren,control:&mut IoRunControl<'_,'_>)->IoResult<IoPayload>{control.checkpoint().map_err(IoError::from_value_error)?;crate::standards::v1::subsets::any::io::export::serializers::artifacts::png::v1_2::any::serialize_bytes(from).map(|bytes|IoOutcome::clean(IoPayload::Binary(bytes))).map_err(failure)}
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
const ZIP:Dialect=Dialect{artifact_kind:"s.stdio.zip",standard:StandardId("2.0"),subset:SubsetId::ANY};
pub struct ZipFormat;
impl Serializer<Snapshot> for ZipFormat{
 const INTO:Dialect=ZIP;
 const FIDELITY:IoFidelity=IoFidelity::Exact;
 async fn serialize(from:&Snapshot,_:&ArchiveChildren,control:&mut IoRunControl<'_,'_>)->IoResult<IoPayload>{control.checkpoint().map_err(IoError::from_value_error)?;crate::standards::v1::subsets::any::io::export::serializers::artifacts::zip::v2_0::any::serialize_bytes(from).map(|bytes|IoOutcome::clean(IoPayload::Binary(bytes))).map_err(failure)}
}
impl Deserializer<Snapshot> for ZipFormat{
 const FROM:Dialect=ZIP;
 const FIDELITY:IoFidelity=IoFidelity::Exact;
 async fn deserialize(payload:&IoPayload,control:&mut IoRunControl<'_,'_>)->IoResult<Snapshot>{control.checkpoint().map_err(IoError::from_value_error)?;crate::standards::v1::subsets::any::io::import::deserializers::artifacts::zip::v2_0::any::deserialize_bytes(bytes(payload)).map(IoOutcome::clean).map_err(failure)}
}

fn assembled(exported:Result<semio_s_plugin_puzzle_assembly::Exported,String>)->IoResult<IoPayload>{
 let exported=exported.map_err(|message|IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue,message)))?;
 let diagnostics=exported.losses.iter().map(|loss|{let mut diagnostic=semio_framework_diagnostic::Diagnostic::error("puzzle.assembly.loss",semio_framework_diagnostic::TextSpan::at(1,1),loss.message(semio_s_plugin_puzzle_assembly::Language::En));diagnostic.severity=semio_framework_diagnostic::Severity::Warning;diagnostic}).collect();
 Ok(IoOutcome{value:IoPayload::Binary(exported.bytes),diagnostics})
}

const GLTF:Dialect=Dialect{artifact_kind:"s.stdio.gltf",standard:StandardId("2.0"),subset:SubsetId::ANY};
pub struct GltfFormat;
impl Serializer<Snapshot> for GltfFormat{
 const INTO:Dialect=GLTF;
 const FIDELITY:IoFidelity=IoFidelity::Lossy;
 async fn serialize(from:&Snapshot,_:&ArchiveChildren,control:&mut IoRunControl<'_,'_>)->IoResult<IoPayload>{control.checkpoint().map_err(IoError::from_value_error)?;assembled(crate::standards::v1::subsets::any::io::export::serializers::artifacts::gltf::v2_0::any::serialize_bytes(from))}
}
impl Deserializer<Snapshot> for GltfFormat{
 const FROM:Dialect=GLTF;
 const FIDELITY:IoFidelity=IoFidelity::Lossy;
 async fn deserialize(payload:&IoPayload,control:&mut IoRunControl<'_,'_>)->IoResult<Snapshot>{control.checkpoint().map_err(IoError::from_value_error)?;crate::standards::v1::subsets::any::io::import::deserializers::artifacts::gltf::v2_0::any::deserialize_bytes(bytes(payload)).map(IoOutcome::clean).map_err(failure)}
}
const OBJ:Dialect=Dialect{artifact_kind:"s.stdio.obj",standard:StandardId("3.0"),subset:SubsetId::ANY};
pub struct ObjFormat;
impl Serializer<Snapshot> for ObjFormat{
 const INTO:Dialect=OBJ;
 const FIDELITY:IoFidelity=IoFidelity::Lossy;
 async fn serialize(from:&Snapshot,_:&ArchiveChildren,control:&mut IoRunControl<'_,'_>)->IoResult<IoPayload>{control.checkpoint().map_err(IoError::from_value_error)?;assembled(crate::standards::v1::subsets::any::io::export::serializers::artifacts::obj::v3_0::any::serialize_bytes(from))}
}
const STL:Dialect=Dialect{artifact_kind:"s.stdio.stl",standard:StandardId("ascii"),subset:SubsetId::ANY};
pub struct StlFormat;
impl Serializer<Snapshot> for StlFormat{
 const INTO:Dialect=STL;
 const FIDELITY:IoFidelity=IoFidelity::Lossy;
 async fn serialize(from:&Snapshot,_:&ArchiveChildren,control:&mut IoRunControl<'_,'_>)->IoResult<IoPayload>{control.checkpoint().map_err(IoError::from_value_error)?;assembled(crate::standards::v1::subsets::any::io::export::serializers::artifacts::stl::v_ascii::any::serialize_bytes(from))}
}
const PLY:Dialect=Dialect{artifact_kind:"s.stdio.ply",standard:StandardId("1.0"),subset:SubsetId::ANY};
pub struct PlyFormat;
impl Serializer<Snapshot> for PlyFormat{
 const INTO:Dialect=PLY;
 const FIDELITY:IoFidelity=IoFidelity::Lossy;
 async fn serialize(from:&Snapshot,_:&ArchiveChildren,control:&mut IoRunControl<'_,'_>)->IoResult<IoPayload>{control.checkpoint().map_err(IoError::from_value_error)?;assembled(crate::standards::v1::subsets::any::io::export::serializers::artifacts::ply::v1_0::any::serialize_bytes(from))}
}

pub fn entries()->&'static [IoEntry]{
 static ENTRIES:OnceLock<Vec<IoEntry>>=OnceLock::new();
 ENTRIES.get_or_init(||[
  deserializer_entry::<Snapshot,JsonFormat>(NATIVE),
  deserializer_entry::<Snapshot,TxtFormat>(NATIVE),
  deserializer_entry::<Snapshot,ZipFormat>(NATIVE),
  serializer_entry::<Snapshot,JsonFormat>(NATIVE),
  serializer_entry::<Snapshot,PngFormat>(NATIVE),
  serializer_entry::<Snapshot,TxtFormat>(NATIVE),
  serializer_entry::<Snapshot,ZipFormat>(NATIVE),
  deserializer_entry::<Snapshot,GltfFormat>(NATIVE),
  serializer_entry::<Snapshot,GltfFormat>(NATIVE),
  serializer_entry::<Snapshot,ObjFormat>(NATIVE),
  serializer_entry::<Snapshot,StlFormat>(NATIVE),
  serializer_entry::<Snapshot,PlyFormat>(NATIVE),
 ].into_iter().chain(hubs::rows()).collect()).as_slice()
}
