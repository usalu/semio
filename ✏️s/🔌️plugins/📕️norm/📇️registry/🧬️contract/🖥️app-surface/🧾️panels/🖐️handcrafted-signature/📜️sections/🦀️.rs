//! 📜️ The sections of a signature window: small fixed groups of rows and scrolling lists of any length, together with the drawings on the one node ledger of the window body. A list builds only the rows the host shows, so every entry of the document stays reachable.
//!
//! 🔗️ Ledger: `semio_plugin::TreeWindows`; budget: `semio_ui_contract::{TREE_WINDOW_BODY_NODE_BUDGET, TREE_WINDOW_FIXED_NODE_HEADROOM}`.

use super::*;
use crate::diagrams2d::{clipped_text, drawing_nodes, drawn_diagrams, render_diagram_cards, render_diagrams, render_undrawn_diagrams, DiagramsWindowSpec};
use semio_plugin::{retire_unplaced, tree_window_indexed_item, TREE_WINDOW_BODY_NODE_BUDGET, TREE_WINDOW_FIXED_NODE_HEADROOM};
use semio_ui_contract::UI_FIXED_LIST_ITEMS;

//#region 🔖️Limits
/// 🔢️ The entries a text alternative names before it counts the rest.
pub const NAMED_ENTRIES: usize = 8;

/// 🔽️ The rows up to which an overview list starts open; a longer one starts closed so the entries to edit come first.
pub const OPEN_OVERVIEW_ROWS: usize = 8;

/// 🧾️ The records the fixed rows leave to the scrolling lists: one open entry and its neighbours.
pub const LIST_RESERVE: usize = 32;

/// 🖼️ The markers up to which a single drawing shows its table twin as fixed rows; a drawing with more becomes a card, whose markers scroll.
pub const FIXED_DRAWING_MARKERS: usize = 8;

/// 🖼️ The records the fixed rows leave to a list of cards, or more if its first drawn card needs more.
pub const DRAWING_RESERVE: usize = 36;

/// 🖼️ The records of a list of cards beside its rows: the tree and its section.
const GALLERY_FRAME: usize = 2;

/// ✂️ The records below which a disclosure is dropped instead of shortened: itself, one row with a control and the note.
pub const SHORTENED_RECORDS: usize = 6;
//#endregion 🔖️Limits

//#region 🔖️Sections
/// 🗣️ An English and a German wording.
pub type Wording<'t> = (&'t str, &'t str);

/// 🧱️ The row `index` of a scrolling list, built only while it is in view and possibly more than once per paint.
pub type SignatureRow<'r> = Box<dyn FnMut(usize) -> UiAssemblyResult<BuiltNode> + 'r>;

/// 📜️ One section of a signature window. `place` says where all rows of a fixed group are listed if the window has no room for them (`in the outliner`, `in der Gliederung`).
pub enum SignatureSection<'r> {
    Fixed { group: SignatureGroup, place: Option<Wording<'r>> },
    Listed { key: String, title: String, open: bool, total: usize, row: SignatureRow<'r> },
}

impl From<SignatureGroup> for SignatureSection<'_> {
    fn from(group: SignatureGroup) -> Self {
        Self::Fixed { group, place: None }
    }
}

impl<'r> SignatureSection<'r> {
    /// 📜️ A scrolling list of `total` rows.
    pub fn listed(key: String, title: String, total: usize, row: impl FnMut(usize) -> UiAssemblyResult<BuiltNode> + 'r) -> Self {
        Self::Listed { key, title, open: true, total, row: Box::new(row) }
    }

    /// 📋️ A read-only overview of `total` rows that starts closed when it is long.
    pub fn overview(key: String, title: String, total: usize, row: impl FnMut(usize) -> UiAssemblyResult<BuiltNode> + 'r) -> Self {
        Self::Listed { key, title, open: total <= OPEN_OVERVIEW_ROWS, total, row: Box::new(row) }
    }

    /// ✏️ The `total` entries of a document list, followed by the row that inserts one at `add` (list path and wording) while the window edits.
    pub fn entries(context: SignatureContext<'r>, base: &'r str, key: String, title: String, total: usize, add: Option<(String, Wording<'r>)>, mut row: impl FnMut(usize) -> UiAssemblyResult<BuiltNode> + 'r) -> Self {
        let add = add.filter(|_| context.controller.is_some());
        let rows = total + usize::from(add.is_some());
        Self::listed(key, title, rows, move |index| match &add {
            Some((path, (en, de))) if index == total => blocks::add_row(context.controller, context.locale, base, path, total, en, de)?.ok_or_else(|| ui_error("ui.node.child")),
            _ => row(index),
        })
    }
}

/// 🗂️ One entry of a list as a disclosure of `total` rows, built only while it is open; an entry whose id is too long for the host to address starts open, so its rows are never out of reach. `id` is unique in its list and `windows` are those of the body.
pub fn signature_entry(windows: &TreeWindows<'_>, id: &str, title: String, open: bool, total: usize, row: impl FnMut(usize) -> UiAssemblyResult<BuiltNode>) -> UiAssemblyResult<BuiltNode> {
    let open = open || windows.path_of(id).chars().count() > semio_plugin::VIEW_CONTEXT_IDENTIFIER_CHARS;
    let item = ui::tree_item(norm_ui_label(title)?).try_id(id).map_err(|_| ui_error("ui.node.id"))?;
    tree_window_indexed_item(windows, item, id, open, total, row)
}

/// 🗂️ One entry of a document list: its characteristic values (row id, label, cells), one control per path and the row that removes it (list path, index, wording).
pub struct SignatureEntry<'e> {
    pub id: String,
    pub title: String,
    pub open: bool,
    pub values: Option<(String, String, Vec<String>)>,
    pub paths: Vec<String>,
    pub remove: Option<(&'e str, usize, Wording<'e>)>,
}

impl SignatureEntry<'_> {
    /// 🗂️ The disclosure row of the entry.
    pub fn build(self, base: &str, context: &SignatureContext<'_>) -> UiAssemblyResult<BuiltNode> {
        let values = usize::from(self.values.is_some());
        let remove = self.remove.filter(|_| context.controller.is_some());
        let total = values + self.paths.len() + usize::from(remove.is_some());
        signature_entry(context.windows, &self.id, self.title, self.open, total, |slot| {
            if let Some((id, label, cells)) = self.values.as_ref().filter(|_| slot == 0) {
                return signature_table_row(id.clone(), label, cells);
            }
            let row = match (self.paths.get(slot - values), remove) {
                (Some(path), _) => signature_field_rows(base, context, std::slice::from_ref(path))?.pop(),
                (None, Some((list, index, (en, de)))) => signature_remove_row(base, context, list, index, en, de)?,
                (None, None) => None,
            };
            row.ok_or_else(|| ui_error("ui.node.child"))
        })
    }
}
//#endregion 🔖️Sections

//#region 🔖️Shortened
/// 📝️ The first [`NAMED_ENTRIES`] of `total` entries in words, joined by `separator`, then how many more there are and the `place` that lists them (`in the list below`, `in der Liste unten`).
pub fn named_entries(total: usize, separator: &str, (place_en, place_de): Wording<'_>, locale: Locale, entry: impl Fn(usize) -> String) -> String {
    let words = (0..total.min(NAMED_ENTRIES)).map(entry).collect::<Vec<_>>().join(separator);
    match total.saturating_sub(NAMED_ENTRIES) {
        0 => words,
        more => format!("{words}{separator}{}", chrome(&format!("and {more} more {place_en}"), &format!("und {more} weitere {place_de}"), locale)),
    }
}

/// ✂️ The row that says how many of `total` entries a shortened list shows and where all of them are listed; `None` while the list is complete.
pub fn shortened_row(base: &str, shown: usize, total: usize, (en, de): Wording<'_>, place: Option<Wording<'_>>, locale: Locale) -> UiAssemblyResult<Option<BuiltNode>> {
    if shown >= total {
        return Ok(None);
    }
    let (rest_en, rest_de) = place.map_or_else(|| ("the window has no room for more".to_owned(), "mehr fasst das Fenster nicht".to_owned()), |(en, de)| (format!("all of them {en}"), format!("alle {de}")));
    let text = chrome(&format!("{en}: {shown} of {total}, {rest_en}"), &format!("{de}: {shown} von {total}, {rest_de}"), locale);
    tree_item_desc(format!("{base}.shortened"), norm_ui_label(text)?, None).map(Some)
}

/// 🗂️ Whether `node` is a disclosure of built rows, which may lose its last rows; a row with a control or a scrolling list stays whole.
fn is_disclosure(node: &BuiltNode) -> bool {
    let item = |node: &BuiltNode| matches!(node.component, semio_ui_contract::Component::TreeItem(_));
    matches!(&node.component, semio_ui_contract::Component::TreeItem(props) if props.window.is_none()) && !node.children.is_empty() && node.children.iter().all(item)
}

/// ✂️ Shortens the disclosure `node` to `room` records from its end, inside its last kept disclosure first, and says how many of its rows are left.
fn shorten(node: &mut BuiltNode, room: usize, place: Option<Wording<'_>>, locale: Locale) -> UiAssemblyResult<()> {
    let total = node.children.len();
    while records(node) + 1 > room {
        let Some(mut last) = node.children.pop() else { break };
        let left = room.saturating_sub(records(node) + 1);
        if left < SHORTENED_RECORDS || !is_disclosure(&last) {
            retire_unplaced(last);
            continue;
        }
        shorten(&mut last, left, place, locale)?;
        push_row(node, last)?;
        break;
    }
    match shortened_row(node.key.as_str(), node.children.len(), total, ("Rows shown", "Gezeigte Zeilen"), place, locale)? {
        Some(note) => push_row(node, note),
        None => Ok(()),
    }
}

fn push_row(node: &mut BuiltNode, row: BuiltNode) -> UiAssemblyResult<()> {
    node.children.try_push(row).map_err(|row| {
        retire_unplaced(row);
        ui_error("ui.node.children")
    })
}

/// ✂️ Keeps the rows of `group` that fit `room` records and one fixed list, shortens the first disclosure that does not, retires the rest and says so; returns the records the kept rows cost. The note itself is paid by the caller.
fn fit(mut group: SignatureGroup, place: Option<Wording<'_>>, room: usize, locale: Locale) -> UiAssemblyResult<(SignatureGroup, usize)> {
    let costs: Vec<usize> = group.rows.iter().map(records).collect();
    let whole: usize = costs.iter().sum();
    if costs.len() <= UI_FIXED_LIST_ITEMS && whole <= room {
        return Ok((group, whole));
    }
    let mut spent = 0;
    let kept = costs.iter().take(UI_FIXED_LIST_ITEMS - 1).take_while(|cost| {
        spent += **cost;
        spent <= room
    }).count();
    let left = room.saturating_sub(costs[..kept].iter().sum());
    let partly = kept + 1 < UI_FIXED_LIST_ITEMS && left >= SHORTENED_RECORDS && group.rows.get(kept).is_some_and(is_disclosure);
    let shown = kept + usize::from(partly);
    group.rows.drain(shown..).for_each(retire_unplaced);
    if partly {
        shorten(&mut group.rows[kept], left, place, locale)?;
    }
    let spent = group.rows.iter().map(records).sum();
    group.rows.extend(shortened_row(&group.key, shown, costs.len(), ("Rows shown", "Gezeigte Zeilen"), place, locale)?);
    Ok((group, spent))
}
//#endregion 🔖️Shortened

//#region 🔖️Body
/// 🧮️ The node records of one built subtree.
fn records(node: &BuiltNode) -> usize {
    1 + node.children.iter().map(records).sum::<usize>()
}

/// 🔑️ One text under an explicit reconciliation key: a built node keeps the key it was built with, so two unkeyed text siblings would share the positional key of their own build.
fn keyed_text(key: String, value: &str, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let mut node = render_text_chunks(&clipped_text(value, None, locale))?;
    node.key = ui_text(key)?;
    Ok(node)
}

/// 🧮️ The records of the rows of a fixed group; a scrolling list charges its own.
fn fixed_records(section: &SignatureSection<'_>) -> usize {
    match section {
        SignatureSection::Fixed { group, .. } => group.rows.iter().map(records).sum(),
        SignatureSection::Listed { .. } => 0,
    }
}

/// 🧮️ Fits the fixed groups into `room` records, the cheapest first, so that one long group is shortened before a short one loses a row; every group keeps its title and its note.
fn fit_groups<'r>(sections: Vec<SignatureSection<'r>>, room: usize, locale: Locale) -> UiAssemblyResult<(Vec<SignatureSection<'r>>, usize)> {
    let fixed = sections.iter().filter(|section| matches!(section, SignatureSection::Fixed { .. })).count();
    let mut order: Vec<usize> = (0..sections.len()).collect();
    order.sort_by_key(|index| fixed_records(&sections[*index]));
    let mut slots: Vec<Option<SignatureSection<'r>>> = sections.into_iter().map(Some).collect();
    let mut spent = 2 * fixed;
    for index in order {
        slots[index] = match slots[index].take() {
            Some(SignatureSection::Fixed { group, place }) => {
                let (group, used) = fit(group, place, room.saturating_sub(spent), locale)?;
                spent += used;
                Some(SignatureSection::Fixed { group, place })
            }
            listed => listed,
        };
    }
    Ok((slots.into_iter().flatten().collect(), spent))
}

/// 💳️ Charges `records` of the window body to the ledger of `body_key`.
fn charge(windows: &TreeWindows<'_>, body_key: &str, records: usize) -> UiAssemblyResult<()> {
    if windows.try_debit_row_chrome(body_key, records) { Ok(()) } else { Err(ui_error("ui.fixed-capacity")) }
}

/// ♻️ Retires the built rows of a section whose window is refused.
fn retire_section(section: SignatureSection<'_>) {
    if let SignatureSection::Fixed { group, .. } = section {
        group.rows.into_iter().for_each(retire_unplaced);
    }
}

/// 🖼️ How the drawings of a signature window are shown, chosen by what they cost before the fixed rows are fitted.
#[derive(Clone, Copy)]
enum Drawings {
    None,
    /// The only drawing with its table twin as fixed rows: all its records and those its own windows charge.
    Whole { records: usize, charged: usize },
    /// A scrolling list of cards that `records` are kept for: its frame, the titles above the first drawn card and that card.
    Cards { records: usize },
    /// The titles alone, because the window cannot hold a drawing beside its other rows.
    Titles,
}

impl Drawings {
    /// 🎟️ The fullest way that costs at most `most` records.
    fn within(most: usize, body_key: &str, diagrams: &[Diagram2d], spec: &DiagramsWindowSpec, locale: Locale) -> UiAssemblyResult<Self> {
        if diagrams.is_empty() {
            return Ok(Self::None);
        }
        if diagrams.len() == 1 && diagrams[0].markers.len() <= FIXED_DRAWING_MARKERS {
            let (records, charged) = drawing_nodes(body_key, &diagrams[0], spec, locale)?;
            if records <= most {
                return Ok(Self::Whole { records, charged });
            }
        }
        let first = drawn_diagrams(body_key, diagrams, spec, locale, 1)?.into_iter().enumerate().find_map(|(index, nodes)| Some((index, nodes?)));
        Ok(match first {
            Some((index, nodes)) if GALLERY_FRAME + nodes <= most => Self::Cards { records: (GALLERY_FRAME + index + nodes).max(DRAWING_RESERVE).min(most) },
            _ => Self::Titles,
        })
    }

    /// 🧾️ The records the fixed rows leave to the drawings.
    fn reserve(self) -> usize {
        match self {
            Self::None => 0,
            Self::Whole { records, .. } | Self::Cards { records } => records,
            Self::Titles => GALLERY_FRAME + 1,
        }
    }

    /// 💳️ The records nobody else charges: the drawing beside its windows, or the tree around the list of cards.
    fn uncharged(self) -> usize {
        match self {
            Self::None => 0,
            Self::Whole { records, charged } => records.saturating_sub(charged),
            Self::Cards { .. } | Self::Titles => 1,
        }
    }

    fn render(self, body_key: &str, diagrams: &[Diagram2d], spec: &DiagramsWindowSpec, windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<Option<BuiltNode>> {
        let mut drawn = match self {
            Self::None => return Ok(None),
            Self::Whole { .. } => render_diagrams(body_key, diagrams, spec, windows, locale)?,
            Self::Cards { .. } => render_diagram_cards(body_key, diagrams, spec, windows, locale)?,
            Self::Titles => render_undrawn_diagrams(body_key, diagrams, windows, locale)?,
        };
        match ui_text(format!("{body_key}.drawings")) {
            Ok(key) => {
                drawn.key = key;
                Ok(Some(drawn))
            }
            Err(error) => {
                retire_unplaced(drawn);
                Err(error)
            }
        }
    }
}

/// 🪟️ The signature window body: the heading, the text alternative of the drawing, the sections in one tree and the drawings of the diagram set with their own screen-reader text and table twin. The drawings are priced first and leave the fixed groups up to half of the room, then the groups are fitted into what the drawings and the lists leave; a group that does not fit is shortened and says so. All of it is charged to the ledger before the drawings are built, so the rows a reader opens in a table twin and the scrolling lists take only what is left and the window is never refused for its length.
pub fn render_signature_window<'r, S: Into<SignatureSection<'r>>>(body_key: &str, heading: &str, alternative: &str, sections: Vec<S>, diagrams: &[Diagram2d], controller: Option<&'static str>, windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let sections: Vec<SignatureSection<'r>> = sections.into_iter().map(Into::into).collect();
    let mut parts = vec![keyed_text(format!("{body_key}.heading"), heading, locale)?, keyed_text(format!("{body_key}.alternative"), alternative, locale)?];
    let spec = DiagramsWindowSpec { controller_id: controller, ..DiagramsWindowSpec::default() };
    let lists = sections.iter().filter(|section| matches!(section, SignatureSection::Listed { .. })).count();
    let headroom = TREE_WINDOW_FIXED_NODE_HEADROOM.saturating_sub(lists + usize::from(!diagrams.is_empty()));
    let texts = 2 + parts.iter().map(records).sum::<usize>();
    let room = (TREE_WINDOW_BODY_NODE_BUDGET + headroom).saturating_sub(texts + if lists > 0 { LIST_RESERVE } else { 0 });
    let before = TREE_WINDOW_BODY_NODE_BUDGET - windows.nodes_remaining();
    let titles = 2 * (sections.len() - lists);
    let least = (titles + sections.iter().map(fixed_records).sum::<usize>()).min(room / 2).max(titles + SHORTENED_RECORDS);
    let drawings = match Drawings::within(room.saturating_sub(least), body_key, diagrams, &spec, locale) {
        Ok(drawings) => drawings,
        Err(error) => {
            parts.into_iter().for_each(retire_unplaced);
            sections.into_iter().for_each(retire_section);
            return Err(error);
        }
    };
    let (sections, groups) = fit_groups(sections, room.saturating_sub(drawings.reserve()), locale)?;
    let owed = (texts + groups + drawings.uncharged()).saturating_sub(before + headroom);
    let drawn = match charge(windows, body_key, owed).and_then(|()| drawings.render(body_key, diagrams, &spec, windows, locale)) {
        Ok(drawn) => drawn,
        Err(error) => {
            parts.into_iter().for_each(retire_unplaced);
            sections.into_iter().for_each(retire_section);
            return Err(error);
        }
    };
    let mut tree = PanelTreeBuilder::new(format!("{body_key}.signature").as_str())?;
    for section in sections {
        tree = match section {
            SignatureSection::Fixed { group, .. } => tree.section(group.key.as_str(), Some(norm_ui_label(group.title)?), true, ui_node_list(group.rows.into_iter().map(Ok))?)?,
            SignatureSection::Listed { key, title, open, total, row } => tree.window_indexed_section(windows, &key, Some(norm_ui_label(title)?), open, total, row)?,
        };
    }
    parts.push(tree.build()?);
    parts.extend(drawn);
    ui::column().try_children(parts).map_err(|_| ui_error("ui.node.children"))?.try_build().map_err(|_| ui_error("ui.node.build"))
}
//#endregion 🔖️Body

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
