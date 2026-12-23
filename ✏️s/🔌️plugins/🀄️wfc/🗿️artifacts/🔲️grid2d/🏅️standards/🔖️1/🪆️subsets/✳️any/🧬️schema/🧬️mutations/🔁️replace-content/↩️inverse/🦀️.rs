//! ↩️ Inverse for `ReplaceContent` — the same mutation carrying what the document held before.

use crate::schema::snapshot::Grid2dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::replace_content::{replace_content, Grid2dContent};

pub fn inverse<Op>(payload: &super::ReplaceContent, base: &Grid2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::replace_content::ReplaceContent>,
{
    Ok((!payload.content.is_held_by(base)).then(|| replace_content(Grid2dContent::of(base))).into_iter().collect())
}
