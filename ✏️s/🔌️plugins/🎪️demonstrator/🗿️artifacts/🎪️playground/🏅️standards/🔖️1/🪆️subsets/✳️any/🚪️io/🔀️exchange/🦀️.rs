//! 🔀️ A playground document as files: mounts the stdio leaves of `🚪️io` and picks one by format or file extension.
//! @see ../📥️import/🧩️deserializers
//! @see ../📤️export/🧵️serializers

use crate::standards::v1::subsets::any::schema::snapshot::PlaygroundSnapshot;
use semio_framework_diagnostic::{TextError, TextSpan};
use semio_framework_value::ValueRefusalKind;

#[path = "."]
pub mod import {
    #[path = "."]
    pub mod deserializers {
        #[path = "."]
        pub mod artifacts {
            #[path = "."]
            pub mod json {
                #[path = "."]
                pub mod v_rfc8259 {
                    #[path = "."]
                    pub mod any {
                        #[path = "../📥️import/🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod zip {
                #[path = "."]
                pub mod v2_0 {
                    #[path = "."]
                    pub mod any {
                        #[path = "../📥️import/🧩️deserializers/🗿️artifacts/🎒️zip/🔖️2.0/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
        }
    }
}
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
                    #[path = "."]
                    pub mod any {
                        #[path = "../📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod zip {
                #[path = "."]
                pub mod v2_0 {
                    #[path = "."]
                    pub mod any {
                        #[path = "../📤️export/🧵️serializers/🗿️artifacts/🎒️zip/🔖️2.0/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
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

/// 📥️ One read file and the members of it the document has no place for.
#[derive(Debug)]
pub struct ImportedFile {
    pub snapshot: PlaygroundSnapshot,
    pub ignored: Vec<String>,
}

fn unknown_format(format: &str) -> TextError {
    TextError::new(ValueRefusalKind::InvalidValue, format!("no `{format}` file format"), TextSpan::at(1, 1))
}

/// 📤️ Writes `snapshot` as `format`.
pub fn export_file(snapshot: &PlaygroundSnapshot, format: &str) -> Result<ExportedFile, TextError> {
    let (mime, bytes) = match format {
        "json" => ("application/json", export::serializers::artifacts::json::v_rfc8259::any::serialize_bytes(snapshot)?),
        "zip" => ("application/zip", export::serializers::artifacts::zip::v2_0::any::serialize_bytes(snapshot)?),
        other => return Err(unknown_format(other)),
    };
    Ok(ExportedFile { name: format!("playground.{format}"), mime, bytes })
}

/// 📥️ Reads the file `name`, whose extension picks the leaf.
pub fn import_file(name: &str, bytes: &[u8]) -> Result<ImportedFile, TextError> {
    let extension = name.rsplit_once('.').map(|(_, extension)| extension.to_ascii_lowercase()).unwrap_or_default();
    Ok(match extension.as_str() {
        "json" => ImportedFile { snapshot: import::deserializers::artifacts::json::v_rfc8259::any::deserialize_bytes(bytes)?, ignored: import::deserializers::artifacts::json::v_rfc8259::any::ignored_members(bytes)? },
        "zip" => ImportedFile { snapshot: import::deserializers::artifacts::zip::v2_0::any::deserialize_bytes(bytes)?, ignored: import::deserializers::artifacts::zip::v2_0::any::ignored_members(bytes)? },
        other => return Err(unknown_format(other)),
    })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
