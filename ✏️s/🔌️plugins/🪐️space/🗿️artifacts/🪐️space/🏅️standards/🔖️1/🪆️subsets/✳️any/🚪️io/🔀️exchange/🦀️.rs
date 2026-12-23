//! 🔀️ A space index as files: mounts the stdio leaves of `🚪️io` and picks one by format. Export only.
//! @see ../📤️export/🧵️serializers

use crate::standards::v1::subsets::any::schema::snapshot::SSpaceSnapshot;
use semio_framework_diagnostic::{TextError, TextSpan};
use semio_framework_value::ValueRefusalKind;

#[path = "."]
pub mod export {
    #[path = "."]
    pub mod serializers {
        #[path = "."]
        pub mod artifacts {
            #[path = "."]
            pub mod json {
                #[path = "."]
                pub mod v_rfc8259 {
                    #[path = "../📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
                    pub mod any;
                }
            }
            #[path = "."]
            pub mod txt {
                #[path = "."]
                pub mod v_utf_8 {
                    #[path = "../📤️export/🧵️serializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs"]
                    pub mod any;
                }
            }
            #[path = "."]
            pub mod zip {
                #[path = "."]
                pub mod v2_0 {
                    #[path = "../📤️export/🧵️serializers/🗿️artifacts/🎒️zip/🔖️2.0/✳️any/🦀️.rs"]
                    pub mod any;
                }
            }
        }
    }
}

/// 📤️ One written file.
pub struct ExportedFile {
    pub name: String,
    pub mime: &'static str,
    pub bytes: Vec<u8>,
}

/// 📤️ Writes `snapshot` as `format`.
pub fn export_file(snapshot: &SSpaceSnapshot, format: &str) -> Result<ExportedFile, TextError> {
    let (mime, bytes) = match format {
        "json" => ("application/json", export::serializers::artifacts::json::v_rfc8259::any::serialize_bytes(snapshot)?),
        "txt" => ("text/plain", export::serializers::artifacts::txt::v_utf_8::any::serialize_bytes(snapshot)?),
        "zip" => ("application/zip", export::serializers::artifacts::zip::v2_0::any::serialize_bytes(snapshot)?),
        other => return Err(TextError::new(ValueRefusalKind::InvalidValue, format!("no `{other}` file format"), TextSpan::at(1, 1))),
    };
    Ok(ExportedFile { name: format!("space-index.{format}"), mime, bytes })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
