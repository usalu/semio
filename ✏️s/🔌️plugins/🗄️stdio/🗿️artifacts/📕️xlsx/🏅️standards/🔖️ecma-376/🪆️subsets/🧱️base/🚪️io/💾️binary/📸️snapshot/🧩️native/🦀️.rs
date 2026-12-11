//! 📕️ Complete XLSX schema, OPC entities and ordered typed XML native fields.
use crate::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxSnapshot, XlsxXmlPart};
use semio_os_kernel::{
    io_schema::IoPayload,
    sqlite_snapshot::{SnapshotEncoding, SqliteDatabaseLimits, SqliteSnapshotControl, SqliteSnapshotPhase},
};
use semio_framework_value::{NativeEncodeControl, ValueError, ValueRefusalKind};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::schema::snapshot::ownership::{retire_xml_document,XmlDocumentView};
use semio_s_artifact_stdio_zip::opc::native::{OpcNativeReader, OpcNativeWriter};
#[path = "💰️backing/🦀️.rs"]
pub(in crate::standards::v_ecma_376::subsets::base::io) mod backing;
struct Parts(Vec<XlsxXmlPart>);
impl Drop for Parts {
    fn drop(&mut self) {
        for part in self.0.drain(..) {
            retire_xml_document(part.document);
        }
    }
}
fn write(snapshot: &XlsxSnapshot, writer: &mut OpcNativeWriter<'_, '_, '_>) -> Result<(), ValueError> {
    writer.rows(1)?;
    if writer.encoding == SnapshotEncoding::Binary {
        let token = b"stdio.xlsx.pack v1";
        writer.raw(b"\x89SEM\r\n\x1a\n")?;
        writer.raw(&(token.len() as u32).to_le_bytes())?;
        writer.raw(token)?;
        writer.raw(&[1])?;
    } else {
        writer.raw(b"semio stdio.xlsx.dsl v1\n[")?;
    }
    writer.string(&snapshot.schema)?;
    writer.delimiter(b",")?;
    writer.package(&snapshot.opc)?;
    writer.delimiter(b",")?;
    writer.list(&snapshot.xml_parts, |writer, part| {
        writer.delimiter(b"[")?;
        writer.string(&part.path)?;
        writer.delimiter(b",")?;
        writer.string(&part.content_type)?;
        writer.delimiter(b",")?;
        writer.document(XmlDocumentView::from(&part.document))?;
        writer.delimiter(b"]")
    })?;
    writer.delimiter(b"]")
}

pub(in crate::standards::v_ecma_376::subsets::base::io) fn preflight(snapshot: &XlsxSnapshot, encoding: SnapshotEncoding, control: &mut SqliteSnapshotControl<'_>) -> Result<(), ValueError> {
    backing::preflight(snapshot, encoding, control)
}
fn read(reader: &mut OpcNativeReader<'_, '_, '_>) -> Result<XlsxSnapshot, ValueError> {
    reader.rows(1)?;
    if reader.binary {
        if reader.take(1)? != [1] {
            return Err(ValueError::new(ValueRefusalKind::InvalidValue, "XLSX native revision differs"));
        }
    } else {
        reader.delimiter(b'[')?;
    }
    let schema = reader.string()?;
    reader.delimiter(b',')?;
    let opc = reader.package()?;
    reader.delimiter(b',')?;
    reader.delimiter(b'[')?;
    let count = if reader.binary { usize::try_from(reader.unsigned()?).map_err(|_| ValueError::new(ValueRefusalKind::InvalidValue, "XLSX native part length exceeds platform width"))? } else { 0 };
    if reader.binary {
        reader.rows(count)?;
    }
    let mut parts = Parts(reader.control.allocate_vec::<XlsxXmlPart>(count)?);
    while if reader.binary { parts.0.len() < count } else { reader.bytes.get(reader.position) != Some(&b']') } {
        if !reader.binary {
            reader.rows(1)?;
            reader.reserve(&mut parts.0)?;
        }
        if !parts.0.is_empty() {
            reader.delimiter(b',')?;
        }
        reader.delimiter(b'[')?;
        let path = reader.string()?;
        reader.delimiter(b',')?;
        let content_type = reader.string()?;
        reader.delimiter(b',')?;
        let document = semio_framework_value::DecodedValue::new(reader.document()?, retire_xml_document);
        reader.delimiter(b']')?;
        parts.0.push(XlsxXmlPart { path, content_type, document: document.take() });
    }
    reader.delimiter(b']')?;
    reader.delimiter(b']')?;
    if reader.position != reader.bytes.len() {
        return Err(ValueError::new(ValueRefusalKind::InvalidValue, "XLSX native input has trailing fields"));
    }
    reader.control.checkpoint()?;
    Ok(XlsxSnapshot { schema, opc, xml_parts: std::mem::take(&mut parts.0) })
}

pub(in crate::standards::v_ecma_376::subsets::base::io) fn decode(payload: &IoPayload, limits: SqliteDatabaseLimits, native_control: &mut NativeDecodeControl<'_>) -> Result<XlsxSnapshot, ValueError> {
    match payload {
        IoPayload::Binary(bytes) => backing::input(bytes, true, limits, native_control),
        IoPayload::Text(text) => backing::input(text.as_bytes(), false, limits, native_control),
    }
}

pub(in crate::standards::v_ecma_376::subsets::base::io) fn encode(snapshot: &XlsxSnapshot, encoding: SnapshotEncoding, limits: SqliteDatabaseLimits, native_control: &mut NativeEncodeControl<'_>) -> Result<IoPayload, ValueError> {
    backing::encode(snapshot, encoding, limits, native_control)
}

pub(in crate::standards::v_ecma_376::subsets::base::io) fn encode_standalone(snapshot: &XlsxSnapshot, encoding: SnapshotEncoding, control: &mut SqliteSnapshotControl<'_>) -> Result<IoPayload, ValueError> {
    let mut observer = |_| true;
    let mut native_control = NativeEncodeControl::new(control.limits().max_allocation_bytes, &mut observer);
    backing::encode(snapshot, encoding, control.limits(), &mut native_control)
}

pub(in crate::standards::v_ecma_376::subsets::base::io) fn decode_text(text: &str, control: &mut SqliteSnapshotControl<'_>) -> Result<XlsxSnapshot, ValueError> {
    let mut observer = |_| true;
    let mut native_control = NativeDecodeControl::new(control.limits().max_allocation_bytes, &mut observer);
    backing::input(text.as_bytes(), false, control.limits(), &mut native_control)
}

pub(in crate::standards::v_ecma_376::subsets::base::io) fn decode_binary(bytes: &[u8], control: &mut SqliteSnapshotControl<'_>) -> Result<XlsxSnapshot, ValueError> {
    let mut observer = |_| true;
    let mut native_control = NativeDecodeControl::new(control.limits().max_allocation_bytes, &mut observer);
    backing::input(bytes, true, control.limits(), &mut native_control)
}

pub(in crate::standards::v_ecma_376::subsets::base::io) fn pack_limits(limits: &store::mounted_pack_rt::PackLimits) -> SqliteDatabaseLimits {
    SqliteDatabaseLimits {
        max_file_bytes: usize::try_from(limits.max_file_len).unwrap_or(usize::MAX),
        max_value_bytes: usize::try_from(limits.max_total_alloc).unwrap_or(usize::MAX),
        max_rows: usize::try_from(limits.max_items).unwrap_or(usize::MAX),
        ..SqliteDatabaseLimits::default()
    }
}

pub(in crate::standards::v_ecma_376::subsets::base::io) fn decode_source(source:&dyn semio_framework_value::ByteReadSource, control:&mut SqliteSnapshotControl<'_>)->Result<XlsxSnapshot,ValueError>{
 let limits=control.limits();
 if source.byte_len()>limits.max_file_bytes{return Err(ValueError::new(ValueRefusalKind::OwnershipLimit,"XLSX native input exceeds caller file ceiling"));}
 let header=b"\x89SEM\r\n\x1a\n\x12\x00\x00\x00stdio.xlsx.pack v1";
 if source.byte_len()<header.len()||header.iter().enumerate().any(|(i,byte)|source.byte_at(i)!=Some(*byte)){return Err(ValueError::new(ValueRefusalKind::InvalidValue,"XLSX native header differs"));}
 let mut observer=|_|true;let mut native=NativeDecodeControl::new(limits.max_allocation_bytes,&mut observer);native.begin_stage(source.byte_len()-header.len())?;
 let mut reader=semio_s_artifact_stdio_zip::opc::native::OpcPagedReader{source,position:header.len(),rows:0,limits,control:&mut native};
 reader.rows(1)?;if reader.byte()?!=1{return Err(ValueError::new(ValueRefusalKind::InvalidValue,"XLSX native revision differs"));}
 let schema=reader.string()?;let opc=reader.package()?;let count=usize::try_from(reader.unsigned()?).map_err(|_|ValueError::new(ValueRefusalKind::InvalidValue,"XLSX native part length exceeds platform width"))?;reader.rows(count)?;
 let mut parts=Parts(reader.control.allocate_vec::<XlsxXmlPart>(count)?);
 for _ in 0..count{let path=reader.string()?;let content_type=reader.string()?;let document=reader.document()?;parts.0.push(XlsxXmlPart{path,content_type,document});}
 if reader.position!=source.byte_len(){return Err(ValueError::new(ValueRefusalKind::InvalidValue,"XLSX native input has trailing fields"));}
 reader.control.checkpoint()?;Ok(XlsxSnapshot{schema,opc,xml_parts:std::mem::take(&mut parts.0)})
}
