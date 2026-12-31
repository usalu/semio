//! 📤️ The original photo mutation projects its own fields into the canonical operation wire.
use crate::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_framework_dsl_record::{BorrowedRecordSpec, native_encoding::{FieldProjectionSource, FieldProjectionView}};
use semio_framework_value::{Number, ValueError};

/// 🖼️ Borrows the actual CreateAsset operation, including its original image data, through each funded cursor turn.
/// The enclosing owner must preserve this same immutable operation and its frontier until cursor retirement.
pub struct BorrowedCreateAssetWire<'a> { source: &'a RemodelingMutation }

impl<'a> BorrowedCreateAssetWire<'a> {
    pub const RECORD: BorrowedRecordSpec = protocol::os_pack::pack_rt::BorrowedWireValue::RECORD;

    pub fn new(source: &'a RemodelingMutation) -> Result<Self, ValueError> {
        if !matches!(source, RemodelingMutation::CreateAsset(_)) { return Err(invalid()); }
        Ok(Self { source })
    }
}

fn invalid() -> ValueError { ValueError::invariant("original CreateAsset wire source or field path differs") }

impl FieldProjectionSource for BorrowedCreateAssetWire<'_> {
    fn projection_identity(&self) -> usize { self.source as *const RemodelingMutation as usize }

    fn projection_view(&self, path: &[usize]) -> Result<FieldProjectionView<'_>, ValueError> {
        let RemodelingMutation::CreateAsset(create) = self.source else { return Err(invalid()); };
        Ok(match path {
            [] => FieldProjectionView::Record(&[1]),
            [0] => FieldProjectionView::IntrinsicObject(3),
            [0, 0] => FieldProjectionView::IntrinsicObject(4),
            [0, 0, 0] => FieldProjectionView::IntrinsicText(&create.asset.data),
            [0, 0, 1] => FieldProjectionView::IntrinsicNumber(Number::UInt(u64::from(create.asset.height))),
            [0, 0, 2] => FieldProjectionView::IntrinsicText(&create.asset.mime),
            [0, 0, 3] => FieldProjectionView::IntrinsicNumber(Number::UInt(u64::from(create.asset.width))),
            [0, 1] => FieldProjectionView::IntrinsicText(&create.key),
            [0, 2] => FieldProjectionView::IntrinsicText("createAsset"),
            _ => return Err(invalid()),
        })
    }

    fn projection_key(&self, path: &[usize], index: usize) -> Result<&str, ValueError> {
        match path {
            [0] => ["asset", "key", "mutation"].get(index).copied(),
            [0, 0] => ["data", "height", "mime", "width"].get(index).copied(),
            _ => None,
        }.ok_or_else(invalid)
    }
}
