//! 🧱️ binary rep for stdio.svg 📸️snapshot

pub const COMPONENT_PROTOCOL_SEMIO: &str = include_str!("📡️.protocol.semio");
pub const COMPONENT_PROTOCOL_PATH: &str = concat!(module_path!(), "::📡️.protocol.semio");

#[allow(unused_imports)]
mod snapshot_codec {
use super::*;
use crate::standards::v1_1::subsets::base::schema::snapshot::*;
use crate::STDIO_SVG_DOCUMENT_SCHEMA;
use framework_schema::ArtifactSchema;
use crate::schema::snapshot::{SvgAttr, SvgDocument, SvgNode};
use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::{xml_document_from_text, xml_document_to_text_checked};

/// 🧪️ P2-FG3: `stdio.svg` is TEXT-NATIVE (per the W0 census row) — there is no "binary SVG"; the
/// pack container is the SEMIO envelope wrapping the artifact's own REAL wire text
/// (`write_svg_xml`/`parse_svg_xml`, themselves `xml_document_to_text`/`xml_document_from_text`)
/// verbatim, same treatment `📰️xml`'s own `ArtifactPack` gives its restated XML text
/// (`📰️xml/…/📸️snapshot/🦀️.rs`'s own P2-FG1 fix). Replaces the previous
/// generic object-serialization placeholder, which satisfied the trait but did not describe the
/// structured SVG state frame.
impl pack::snapshot::ArtifactPack for SvgSnapshot {
    /// 🪶️ Publishes this owner's actual relational snapshot capability.
    

    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let _ = options;
        let mut raw = vec![1];
        crate::standards::v1_1::subsets::base::io::binary::snapshot::encode_snapshot_binary(self, &mut raw);
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|e| store::PackError::from(e.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &raw))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, inner) = store::semio_format::unwrap_binary(bytes).map_err(|e| store::PackError::from(e.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let _ = options;
        let mut reader = store::ByteReader::new(&inner);
        let version = reader.read_u8().map_err(|e| store::PackError::from(e))?;
        if version != 1 {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::UnsupportedOwner, format!("unsupported svg snapshot state version {version}"))));
        }
        crate::standards::v1_1::subsets::base::io::binary::snapshot::decode_snapshot_binary(&mut reader).map_err(|detail| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, detail)))
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> { Self::decode_pack_from_source_owned(source, options) }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for SvgSnapshot {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}

fn sqlite_snapshot_codec() -> Option<store::os_store::serialization::ArtifactSqliteSnapshotCodec> {
        Some(<Self as store::os_store::ArtifactSqliteSnapshotOperations>::sqlite_codec())
    }
}
}

#[allow(unused_imports)]
mod snapshot_wire_codec {
use crate::schema::snapshot::node_at;
use crate::SvgSnapshot;
use crate::schema::snapshot::{SvgDocument, SvgNode};

pub fn encode_snapshot_binary(snapshot: &SvgSnapshot, output: &mut Vec<u8>) {
    use crate::standards::v1_1::subsets::base::io::binary::snapshot::document_parts::enc_svg_node_bin;
    use crate::standards::v1_1::subsets::base::io::binary::snapshot::document_parts::{write_str_lp};
    use crate::standards::v1_1::subsets::base::io::binary::snapshot::document_parts::{enc_declaration_bin};
    use crate::standards::v1_1::subsets::base::io::binary::snapshot::document_parts::{enc_doctype_bin};
    use crate::standards::v1_1::subsets::base::io::binary::snapshot::document_parts::{enc_prolog_bin};
    write_str_lp(output, &snapshot.schema);
    output.push(u8::from(snapshot.doc.root.is_some()));
    if let Some(root) = &snapshot.doc.root {
        enc_svg_node_bin(root, output);
    }
    output.push(u8::from(snapshot.doc.doctype.is_some()));
    if let Some(doctype) = &snapshot.doc.doctype {
        enc_doctype_bin(doctype, output);
    }
    output.push(u8::from(snapshot.doc.declaration.is_some()));
    if let Some(declaration) = &snapshot.doc.declaration {
        enc_declaration_bin(declaration, output);
    }
    enc_prolog_bin(&snapshot.doc.prolog, output);
    enc_prolog_bin(&snapshot.doc.epilog, output);
}

pub fn decode_snapshot_binary(reader: &mut store::ByteReader<'_>) -> Result<SvgSnapshot, String> {
    use crate::standards::v1_1::subsets::base::io::binary::snapshot::document_parts::{dec_svg_node_bin};
    use crate::standards::v1_1::subsets::base::io::binary::snapshot::document_parts::{read_str_lp};
    use crate::standards::v1_1::subsets::base::io::binary::snapshot::document_parts::{dec_declaration_bin};
    use crate::standards::v1_1::subsets::base::io::binary::snapshot::document_parts::{dec_doctype_bin};
    use crate::standards::v1_1::subsets::base::io::binary::snapshot::document_parts::{dec_prolog_bin};
    let schema = read_str_lp(reader)?;
    let root = if reader.read_u8().map_err(|error| error.to_string())? != 0 { Some(dec_svg_node_bin(reader)?) } else { None };
    let doctype = if reader.read_u8().map_err(|error| error.to_string())? != 0 { Some(dec_doctype_bin(reader)?) } else { None };
    let declaration = if reader.read_u8().map_err(|error| error.to_string())? != 0 { Some(dec_declaration_bin(reader)?) } else { None };
    let prolog = dec_prolog_bin(reader)?;
    let epilog = dec_prolog_bin(reader)?;
    let snapshot = SvgSnapshot { schema, doc: SvgDocument { root, doctype, declaration, prolog, epilog } };
    Ok(snapshot)
}
}
pub use snapshot_wire_codec::*;

#[path = "🧱️document-parts/🦀️.rs"]
pub mod document_parts;
