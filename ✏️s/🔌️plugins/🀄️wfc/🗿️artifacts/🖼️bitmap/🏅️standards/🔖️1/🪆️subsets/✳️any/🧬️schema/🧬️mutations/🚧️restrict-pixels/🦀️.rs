//! 🚧️ Partially collapses output cells: every addressed cell takes exactly the colours named for it, an addressed cell without rows is released, and every other cell stays as it was.
use crate::diff::BitmapDiff;
use crate::schema::snapshot::{BitmapPixel, BitmapRestrictedPixel, BitmapSnapshot};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct RestrictPixels {
    pub cells: Vec<BitmapPixel>,
    pub allowed: Vec<BitmapRestrictedPixel>,
}

/// 🏗️ Wraps one batch of cell restrictions in its canonical event.
pub fn restrict_pixels<Op>(cells: Vec<BitmapPixel>, allowed: Vec<BitmapRestrictedPixel>) -> Op
where
    Op: From<RestrictPixels>,
{
    Op::from(RestrictPixels { cells, allowed })
}

impl<Op> MutationKind<BitmapSnapshot, Op> for RestrictPixels
where
    Op: protocol::Mutation<BitmapSnapshot, Diff = BitmapDiff> + From<RestrictPixels>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "pixel-domain", kind: "restrict-pixels", record: "ChangedPixelDomain" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        match self.allowed.is_empty() {
            true => semio_ui_locale::LocalizedLabel::native("Release Pixels", "Pixel freigeben"),
            false => semio_ui_locale::LocalizedLabel::native("Restrict Pixels", "Pixel einschränken"),
        }
    }
    fn target(&self) -> Vec<String> {
        vec!["restricted".into()]
    }
}

impl<Op> protocol::ColdMutationKind<BitmapSnapshot, Op> for RestrictPixels
where
    Op: protocol::ColdMutation<BitmapSnapshot, ReferenceDiff = BitmapDiff> + From<RestrictPixels>,
{
    fn diff(&self, base: &BitmapSnapshot) -> protocol::MutationOutcome<BitmapDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &BitmapSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
