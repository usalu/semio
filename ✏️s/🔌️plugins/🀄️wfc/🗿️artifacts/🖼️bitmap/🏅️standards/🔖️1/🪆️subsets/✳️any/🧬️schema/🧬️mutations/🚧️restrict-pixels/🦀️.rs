//! 🚧️ Partially collapses output cells over one packed rectangle: `cells` holds one word per pixel, `PIXEL_KEEP` or an index into
//! `sets`; a named pixel takes exactly the colours of its set, an empty set releases it, and every other pixel stays as it was.
use crate::diff::BitmapDiff;
use crate::schema::snapshot::{pack_words, packed_bytes, set_word, BitmapPixelRect, BitmapSnapshot, PIXEL_KEEP};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct RestrictPixels {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub sets: Vec<String>,
    pub cells: String,
}

impl RestrictPixels {
    pub fn rect(&self) -> BitmapPixelRect {
        BitmapPixelRect { x: self.x, y: self.y, width: self.width, height: self.height }
    }

    /// 🚧️ The edit that gives every named pixel exactly its colours, over the smallest rectangle around them; `None` for no pixel.
    pub fn of<'a>(changes: impl Iterator<Item = (u32, u32, &'a [u32])> + Clone) -> Option<Self> {
        let rect = BitmapPixelRect::around(changes.clone().map(|(x, y, _)| (x, y)))?;
        let mut words = vec![PIXEL_KEEP; rect.area()];
        let mut sets = Vec::new();
        for (x, y, colors) in changes {
            words[((y - rect.y) * rect.width + x - rect.x) as usize] = set_word(&mut sets, colors.iter().copied());
        }
        Some(Self { x: rect.x, y: rect.y, width: rect.width, height: rect.height, sets, cells: pack_words(&words) })
    }
}

/// 🏗️ Wraps one packed batch of cell restrictions in its canonical event.
pub fn restrict_pixels<Op>(payload: RestrictPixels) -> Op
where
    Op: From<RestrictPixels>,
{
    Op::from(payload)
}

impl<Op> MutationKind<BitmapSnapshot, Op> for RestrictPixels
where
    Op: protocol::Mutation<BitmapSnapshot, Diff = BitmapDiff> + From<RestrictPixels>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "pixel-domain", kind: "restrict-pixels", record: "ChangedPixelDomain" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        match self.sets.iter().all(|set| packed_bytes(set) == Some(0)) {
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
    Op: protocol::ColdMutation<BitmapSnapshot, ReferenceDiff = BitmapDiff> + From<RestrictPixels> + From<crate::standards::v1::subsets::any::schema::mutations::restore_pins::RestorePins>,
{
    fn diff(&self, base: &BitmapSnapshot) -> protocol::MutationOutcome<BitmapDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &BitmapSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
