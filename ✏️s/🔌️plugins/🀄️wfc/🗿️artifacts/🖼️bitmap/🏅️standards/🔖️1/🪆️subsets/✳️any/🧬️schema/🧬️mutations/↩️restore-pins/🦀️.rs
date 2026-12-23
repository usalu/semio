//! ↩️ Sets the pins of the pixels one packed rectangle names, and only of those: a word per pixel is a palette index, `PIXEL_UNPIN` or
//! `PIXEL_KEEP`. It is its own exact undo, so that undoing an edit never touches a pin another user set elsewhere.
use crate::diff::BitmapDiff;
use crate::schema::snapshot::{pack_words, pin_word, BitmapPinnedPixel, BitmapPixelRect, BitmapSnapshot, PIXEL_KEEP};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct RestorePins {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub pins: String,
}

impl RestorePins {
    pub fn rect(&self) -> BitmapPixelRect {
        BitmapPixelRect { x: self.x, y: self.y, width: self.width, height: self.height }
    }

    /// 📌️ The edit that gives every named pixel its pin, or takes it, over the smallest rectangle around them; `None` for no pixel.
    pub fn of(changes: &[(u32, u32, Option<u32>)]) -> Option<Self> {
        let rect = BitmapPixelRect::around(changes.iter().map(|(x, y, _)| (*x, *y)))?;
        let mut words = vec![PIXEL_KEEP; rect.area()];
        for (x, y, color) in changes {
            words[((y - rect.y) * rect.width + x - rect.x) as usize] = pin_word(*color);
        }
        Some(Self { x: rect.x, y: rect.y, width: rect.width, height: rect.height, pins: pack_words(&words) })
    }
}

impl RestorePins {
    /// 🧩️ The edit that pins a complete row-major solution, naming only the pixels whose pin differs from the `held` row-major
    /// pins; `None` when the document already carries it.
    pub fn solution(width: u32, height: u32, solution: &[BitmapPinnedPixel], held: &[BitmapPinnedPixel]) -> Option<Self> {
        let mut held = held.iter().peekable();
        let words: Vec<u16> = solution
            .iter()
            .map(|pin| {
                while held.next_if(|other| (other.y, other.x) < (pin.y, pin.x)).is_some() {}
                match held.peek() {
                    Some(other) if (other.x, other.y, other.color) == (pin.x, pin.y, pin.color) => PIXEL_KEEP,
                    _ => pin_word(Some(pin.color)),
                }
            })
            .collect();
        words.iter().any(|word| *word != PIXEL_KEEP).then(|| Self { x: 0, y: 0, width, height, pins: pack_words(&words) })
    }
}

/// 🏗️ Wraps one packed pin edit in its canonical event.
pub fn restore_pins<Op>(payload: RestorePins) -> Op
where
    Op: From<RestorePins>,
{
    Op::from(payload)
}

impl<Op> MutationKind<BitmapSnapshot, Op> for RestorePins
where
    Op: protocol::Mutation<BitmapSnapshot, Diff = BitmapDiff> + From<RestorePins> + From<crate::standards::v1::subsets::any::schema::mutations::restore_pins::RestorePins>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "restore", entity: "pins", kind: "restore-pins", record: "PinsRestored" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Set Pins", "Anheftungen setzen")
    }
    fn target(&self) -> Vec<String> {
        vec!["pinned".into()]
    }
}

impl<Op> protocol::ColdMutationKind<BitmapSnapshot, Op> for RestorePins
where
    Op: protocol::ColdMutation<BitmapSnapshot, ReferenceDiff = BitmapDiff> + From<RestorePins> + From<crate::standards::v1::subsets::any::schema::mutations::restore_pins::RestorePins>,
{
    fn diff(&self, base: &BitmapSnapshot) -> protocol::MutationOutcome<BitmapDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &BitmapSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
