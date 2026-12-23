//! 🧳️ `s.wfc.grid3d` mutation — `SetCellPins`: sets the pins of a run of cells in one packed row, so keeping a finished
//! collapse is one undo step for every grid the schema allows. It is its own exact undo.

use crate::diff::Grid3dDiff;
use crate::schema::snapshot::*;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️SetCellPins
/// 🤚️ The word of a cell whose pin stays as it is.
pub const KEEP_PIN: u16 = u16::MAX;
/// 📍️ The word of a cell that loses its pin.
pub const UNPIN: u16 = u16::MAX - 1;
/// 📏️ The most cells one row carries; a larger grid takes several rows of one transaction.
pub const CELLS_PER_ROW: usize = 32_768;

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// 🗜️ Little-endian 16-bit words as unpadded base64, low bits first.
pub fn pack_words(words: &[u16]) -> String {
    let mut text = String::with_capacity(words.len() * 8 / 3 + 2);
    let (mut bits, mut filled) = (0u64, 0u32);
    for &word in words {
        bits |= u64::from(word) << filled;
        filled += 16;
        while filled >= 6 {
            text.push(BASE64[(bits & 63) as usize] as char);
            bits >>= 6;
            filled -= 6;
        }
    }
    if filled > 0 {
        text.push(BASE64[(bits & 63) as usize] as char);
    }
    text
}

/// 🗜️ The words of a packed text; `None` outside the alphabet or for a length no word count writes.
pub fn unpack_words(text: &str) -> Option<Vec<u16>> {
    let count = text.len() * 6 / 16;
    if (count * 16).div_ceil(6) != text.len() {
        return None;
    }
    let mut words = Vec::with_capacity(count);
    let (mut bits, mut filled) = (0u64, 0u32);
    for symbol in text.bytes() {
        bits |= (BASE64.iter().position(|candidate| *candidate == symbol)? as u64) << filled;
        filled += 6;
        if filled >= 16 {
            words.push((bits & 0xffff) as u16);
            bits >>= 16;
            filled -= 16;
        }
    }
    Some(words)
}

/// 🧭️ The grid size and a digest of the tile ids the words of one row were packed for.
pub fn cell_layout(snapshot: &Grid3dSnapshot) -> String {
    let digest = snapshot.tiles.iter().flat_map(|tile| tile.id.bytes().chain([0xff])).fold(0xcbf2_9ce4_8422_2325u64, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3));
    format!("{}x{}x{}:{digest:016x}", snapshot.width, snapshot.height, snapshot.depth)
}

/// 🚧️ Whether the document can no longer take a pin of the tile at a cell: the cell is masked or its restriction excludes the tile.
pub fn stale_pins(base: &Grid3dSnapshot) -> impl Fn((u32, u32, u32), &str) -> bool + '_ {
    let masked: std::collections::BTreeSet<(u32, u32, u32)> = base.masked.iter().map(|cell| (cell.x, cell.y, cell.z)).collect();
    let restricted: std::collections::BTreeMap<(u32, u32, u32), &[String]> = base.restricted.iter().map(|cell| ((cell.x, cell.y, cell.z), cell.tile_ids.as_slice())).collect();
    move |cell, tile| masked.contains(&cell) || restricted.get(&cell).is_some_and(|allowed| !allowed.iter().any(|allowed| allowed == tile))
}

/// 🧳️ `pins` holds one word per cell from `first` on, in `z`, `y`, `x` order: a tile index, [`UNPIN`] or [`KEEP_PIN`].
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct SetCellPins {
    pub layout: String,
    pub first: u32,
    pub pins: String,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn set_cell_pins<Op>(layout: String, first: u32, pins: String) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::set_cell_pins::SetCellPins>,
{
    Op::from(SetCellPins { layout, first, pins })
}

impl SetCellPins {
    /// 🔢️ How many cells the row changes.
    pub fn changes(&self) -> usize {
        unpack_words(&self.pins).map_or(0, |words| words.into_iter().filter(|word| *word != KEEP_PIN).count())
    }
}

impl<Op> MutationKind<Grid3dSnapshot, Op> for SetCellPins
where
    Op: protocol::Mutation<Grid3dSnapshot, Diff = Grid3dDiff> + From<SetCellPins> + From<crate::standards::v1::subsets::any::schema::mutations::restrict_cell::RestrictCell>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "cell-pins", kind: "set-cell-pins", record: "SetCellPins" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        match self.changes() {
            1 => semio_ui_locale::LocalizedLabel::native("Set 1 cell pin", "1 Zellanheftung setzen"),
            count => semio_ui_locale::LocalizedLabel::native(&format!("Set {count} cell pins"), &format!("{count} Zellanheftungen setzen")),
        }
    }
    fn target(&self) -> Vec<String> {
        Vec::new()
    }
}

impl<Op> protocol::ColdMutationKind<Grid3dSnapshot, Op> for SetCellPins
where
    Op: protocol::ColdMutation<Grid3dSnapshot, ReferenceDiff = Grid3dDiff> + From<SetCellPins> + From<crate::standards::v1::subsets::any::schema::mutations::restrict_cell::RestrictCell>,
{
    fn diff(&self, base: &Grid3dSnapshot) -> protocol::MutationOutcome<Grid3dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Grid3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️SetCellPins
