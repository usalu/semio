//! 📥️ Drawing import: the deserializers that read SVG, DXF, DWG, PDF, plain text and JSON documents into a drawing.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;


//#region 🪢️TaxonomyMounts
#[path = "."]
pub mod deserializers {
    #[path = "."]
    pub mod artifacts {
        #[path = "."]
        pub mod dwg {
            #[path = "."]
            pub mod v_ac1018 {
                #[path = "🧩️deserializers/🗿️artifacts/🖊️dwg/🔖️ac1018/✳️any/🦀️.rs"]
                pub mod any;
            }
        }
        #[path = "."]
        pub mod dxf {
            #[path = "."]
            pub mod v_r12 {
                #[path = "🧩️deserializers/🗿️artifacts/📐️dxf/🔖️r12/✳️any/🦀️.rs"]
                pub mod any;
            }
        }
        #[path = "."]
        pub mod json {
            #[path = "."]
            pub mod v_rfc8259 {
                #[path = "🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
                pub mod any;
            }
        }
        #[path = "."]
        pub mod pdf {
            #[path = "."]
            pub mod v1_4 {
                #[path = "🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🦀️.rs"]
                pub mod any;
            }
        }
        #[path = "."]
        pub mod svg {
            #[path = "."]
            pub mod v1_1 {
                #[path = "🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs"]
                pub mod any;
            }
        }
        #[path = "."]
        pub mod txt {
            #[path = "."]
            pub mod v_utf_8 {
                #[path = "🧩️deserializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs"]
                pub mod any;
            }
        }
    }
}
//#endregion 🪢️TaxonomyMounts

#[path = "🧱️lift/🦀️.rs"]
pub mod lift;

/// 🔎️ The formats a Draw document can be read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportFormat { Svg, Dxf, Dwg, Pdf, Txt, Json }

impl ImportFormat {
    pub const ALL: [Self; 6] = [Self::Svg, Self::Dxf, Self::Dwg, Self::Pdf, Self::Txt, Self::Json];
    pub const fn name(self) -> &'static str {
        match self { Self::Svg => "svg", Self::Dxf => "dxf", Self::Dwg => "dwg", Self::Pdf => "pdf", Self::Txt => "txt", Self::Json => "json" }
    }
    pub const fn media_type(self) -> &'static str {
        match self { Self::Svg => "image/svg+xml", Self::Dxf => "image/vnd.dxf", Self::Dwg => "image/vnd.dwg", Self::Pdf => "application/pdf", Self::Txt => "text/plain", Self::Json => "application/json" }
    }
    /// 🕵️ The format of `bytes` by the file name's extension, else by what the content starts with.
    pub fn of(name: &str, bytes: &[u8]) -> Self {
        let extension = name.rsplit_once('.').map(|(_, extension)| extension.to_ascii_lowercase());
        if let Some(format) = Self::ALL.into_iter().find(|format| extension.as_deref() == Some(format.name())) {
            return format;
        }
        let head = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes).trim_ascii_start();
        if head.starts_with(b"%PDF-") { Self::Pdf }
        else if head.starts_with(b"AC10") { Self::Dwg }
        else if head.starts_with(b"<") { Self::Svg }
        else if head.starts_with(b"{") { Self::Json }
        else if head.starts_with(b"0\n") || head.starts_with(b"0\r\n") || head.starts_with(b"999") { Self::Dxf }
        else { Self::Txt }
    }
}

/// 📥️ The drawing a file of `format` holds, with the identity `id`, and what it left out; SVG has its own stepped job.
pub fn drawing_from_file(format: ImportFormat, bytes: &[u8], id: &str) -> Result<lift::Imported, String> {
    use deserializers::artifacts as from;
    let text = || std::str::from_utf8(bytes).map_err(|_| "drawing.import.encoding".to_string());
    match format {
        ImportFormat::Dxf => from::dxf::v_r12::any::drawing_from_dxf_text(&String::from_utf8_lossy(bytes), id),
        ImportFormat::Dwg => from::dwg::v_ac1018::any::drawing_from_dwg_bytes(bytes, id),
        ImportFormat::Pdf => from::pdf::v1_4::any::drawing_from_pdf_bytes(bytes, id),
        ImportFormat::Txt => Ok(from::txt::v_utf_8::any::drawing_from_text(text()?, id)),
        ImportFormat::Json => {
            let mut snapshot: semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot = semio_framework_pack_json::from_json_str(text()?, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| "drawing.import.json".to_string())?;
            if snapshot.schema.is_empty() {
                snapshot.schema = semio_s_artifact_draw_drawing_model::DRAWING_DOCUMENT_SCHEMA.into();
            }
            Ok(lift::Imported { snapshot, losses: Default::default() })
        }
        ImportFormat::Svg => Err("drawing.import.format".into()),
    }
}

fn refused(message: String) -> semio_framework::io_schema::IoError {
    semio_framework::io_schema::IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, message))
}

fn identity(bytes: &[u8], control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> Result<String, semio_framework::io_schema::IoError> {
    use semio_framework::io_schema::IoError;
    let digest = semio_framework_hash::Sha256::digest(bytes);
    let identity = semio_s_artifact_draw_drawing_io::text::identity::publication::admit_identity(semio_s_artifact_draw_drawing_model::identity::DrawingIdentityKind::Svg, &[&digest], control.encode().map_err(IoError::from_value_error)?).map_err(IoError::from_value_error)?;
    Ok(identity.key().to_string_owner())
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
