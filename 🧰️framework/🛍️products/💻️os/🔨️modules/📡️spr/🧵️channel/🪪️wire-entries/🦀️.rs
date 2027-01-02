//! 🪪️ Wire entry records: the document identity, media-export handle and state, child pack entries and window-config pack entry.

use super::malformed;

/// 🪪️ A bounded document root identity read independently from authored renderer props.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[derive(semio_framework_value::RetireOwned)]
pub struct AppDocumentIdentity {
    pub app_instance_id: u32,
    #[serde(with = "identity_revision")]
    pub base_revision: u64,
    #[serde(deserialize_with = "deserialize_identity_document_id")]
    pub parent_document_id: Option<String>,
}

mod identity_revision {
    pub fn serialize<S:serde::Serializer>(revision:&u64,serializer:S)->Result<S::Ok,S::Error>{serializer.serialize_str(&revision.to_string())}
    pub fn deserialize<'de,D:serde::Deserializer<'de>>(deserializer:D)->Result<u64,D::Error>{let value=<String as serde::Deserialize>::deserialize(deserializer)?;let revision=value.parse::<u64>().map_err(serde::de::Error::custom)?;if revision.to_string()!=value{return Err(serde::de::Error::custom("document revision must be canonical u64 decimal"))}Ok(revision)}
}

fn deserialize_identity_document_id<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    serde::Deserialize::deserialize(deserializer)
}
//#region 🔖️MediaExportWire
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[derive(semio_framework_value::RetireOwned)]
pub struct MediaExportHandleWire {
    pub app_instance_id: u32,
    pub parent_document_id: String,
    pub operation_id: u64,
    pub base_revision: u64,
    pub generation: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[derive(semio_framework_value::RetireOwned)]
pub enum MediaExportStateWire {
    Running,
    Complete,
    Cancelled,
    Failed,
}

impl MediaExportStateWire {
    pub(super) fn wire(self) -> u8 {
        match self {
            Self::Running => 0,
            Self::Complete => 1,
            Self::Cancelled => 2,
            Self::Failed => 3,
        }
    }

    pub(super) fn from_wire(value: u8) -> Result<Self, protocol::ProtocolError> {
        match value {
            0 => Ok(Self::Running),
            1 => Ok(Self::Complete),
            2 => Ok(Self::Cancelled),
            3 => Ok(Self::Failed),
            _ => Err(malformed("media export state", 0, "unknown state")),
        }
    }
}
//#endregion 🔖️MediaExportWire
