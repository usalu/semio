//! 🖼️ Canonical Draw raster reference carried by document operations.

use crate::raster_blob::{BlobReference, RasterError, RasterReference};
use semio_framework_value::{paged::PagedUtf8, ValueError};

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
pub enum DrawingRasterFormat {
    Rgba8,
}

#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
pub struct DrawingBlobReference {
    pub version: u8,
    pub root: PagedUtf8<64>,
    pub size: u64,
    pub pages: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
pub struct DrawingRasterBlobReference {
    pub width: u32,
    pub height: u32,
    pub format: DrawingRasterFormat,
    #[dsl(block)]
    pub blob: DrawingBlobReference,
}

impl DrawingRasterBlobReference {
    /// 🔎️ Checks the persisted canonical extent and recovers its fixed digest without allocation.
    pub fn checked(&self) -> Result<RasterReference, RasterError> {
        if self.blob.root.len() != 64 {
            return Err(RasterError::InvalidReference);
        }
        let mut hex = [0; 64];
        for (target, byte) in hex.iter_mut().zip(self.blob.root.bytes()) {
            *target = byte;
        }
        let reference = RasterReference {
            width: self.width,
            height: self.height,
            blob: BlobReference {
                version: self.blob.version,
                root: BlobReference::parse_root_hex(&hex)?,
                size: self.blob.size,
                pages: self.blob.pages,
            },
        };
        reference.validate()?;
        Ok(reference)
    }

    /// 📦️ Constructs the canonical record from a validated, fixed-size content reference.
    pub fn from_reference(reference: RasterReference) -> Result<Self, ValueError> {
        reference.validate().map_err(|_| ValueError::literal(
            semio_framework_value::ValueRefusalKind::InvalidValue, "Invalid Draw raster blob extent",
        ))?;
        let root = reference.blob.root_hex();
        let root = std::str::from_utf8(&root).expect("hexadecimal digest is ASCII");
        Ok(Self {
            width: reference.width,
            height: reference.height,
            format: DrawingRasterFormat::Rgba8,
            blob: DrawingBlobReference {
                version: reference.blob.version,
                root: PagedUtf8::try_from_str(root)?,
                size: reference.blob.size,
                pages: reference.blob.pages,
            },
        })
    }
}
