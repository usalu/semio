//! 📋️ A schedule placed on a sheet: the rows of the inferred schedule table flow into column blocks of the authored width and height, every block under a repeated header. The texts are the ones the CSV export
//! writes; localizing headings and enumerated cells is left to whoever draws them. A viewport that continues another starts after its last row, so a long list runs over several sheets.

use super::PaperRect;
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::schedules::{RowKind, ScheduleCell, ScheduleTable};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{ModelSnapshot, Schedule};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{ScheduleKey, TableFrame};
use std::collections::{BTreeMap, BTreeSet};

/// 📏️ The space between two column blocks in paper millimetres.
pub const BLOCK_GAP: f64 = 4.0;
/// 📏️ The mean width of a character in text sizes.
pub const CHARACTER: f64 = 0.55;
/// 📏️ The distance of two text baselines in text sizes.
pub const LEADING: f64 = 1.35;
/// 📏️ The air between a cell edge and its text in text sizes.
pub const PADDING: f64 = 0.4;
/// 📏️ The text lines of a header row.
pub const HEADER_LINES: usize = 2;

/// 🏷️ One column: the built-in field whose localized name heads it (none for an authored heading or a property), the text that heads it otherwise, its width and whether it holds numbers.
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetainedClone)]
pub struct TableColumn {
    pub field: Option<String>,
    pub key: String,
    pub heading: String,
    pub width: f64,
    pub numeric: bool,
}

/// 🧾️ One row on the paper: its top below the block, its height and the text lines of every cell.
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetainedClone)]
pub struct TableLine {
    pub total: bool,
    pub group: bool,
    pub y: f64,
    pub height: f64,
    pub cells: Vec<Vec<String>>,
}

/// ▭️ One column block: its rectangle, the height of its header row and its rows.
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetainedClone)]
pub struct TableBlock {
    pub rect: PaperRect,
    pub header_height: f64,
    pub lines: Vec<TableLine>,
}

/// 📋️ A schedule as it lies on a sheet: its columns, its blocks, the text size and which of its rows the blocks hold.
#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetainedClone)]
pub struct PlacedTable {
    pub columns: Vec<TableColumn>,
    pub blocks: Vec<TableBlock>,
    pub text_size: f64,
    pub first: u32,
    pub shown: u32,
    pub rows: u32,
    pub cut: bool,
}

/// ↩️ The lines of `text` broken at spaces so that none is longer than `most` characters; a longer word is broken inside.
pub fn wrap(text: &str, most: usize) -> Vec<String> {
    let most = most.max(1);
    let mut lines = vec![String::new()];
    for word in text.split_whitespace() {
        let mut letters: Vec<char> = word.chars().collect();
        let used = lines.last().map_or(0, |line| line.chars().count());
        if used > 0 && used + 1 + letters.len() <= most {
            let line = lines.last_mut().expect("a line");
            line.push(' ');
            line.push_str(word);
            continue;
        }
        if used > 0 {
            lines.push(String::new());
        }
        while letters.len() > most {
            let rest = letters.split_off(most);
            lines.last_mut().expect("a line").extend(letters);
            lines.push(String::new());
            letters = rest;
        }
        lines.last_mut().expect("a line").extend(letters);
    }
    lines
}

/// 🔢️ The characters a column of `width` millimetres holds at `text_size`.
pub fn characters(width: f64, text_size: f64) -> usize {
    ((width - 2.0 * PADDING * text_size) / (CHARACTER * text_size)).floor().max(1.0) as usize
}

fn columns_of(schedule: &Schedule, rows: &[(RowKind, Vec<String>)], numeric: &[bool], width: f64) -> Vec<TableColumn> {
    let natural: Vec<f64> = schedule
        .columns
        .iter()
        .enumerate()
        .map(|(index, column)| {
            let cells = rows.iter().map(|(_, cells)| cells.get(index).map_or(0, |cell| cell.chars().count())).max().unwrap_or(0);
            let heading = column.heading.as_deref().map_or_else(|| column.key.token().chars().count(), |heading| heading.chars().count().div_ceil(HEADER_LINES));
            cells.max(heading).clamp(5, 40) as f64
        })
        .collect();
    let sum: f64 = natural.iter().sum();
    schedule
        .columns
        .iter()
        .enumerate()
        .map(|(index, column)| {
            let key = column.key.token();
            TableColumn {
                field: (column.heading.is_none() && matches!(column.key, ScheduleKey::Field { .. })).then(|| key.clone()),
                heading: column.heading.clone().unwrap_or_else(|| key.clone()),
                key,
                width: width * natural[index] / sum.max(1.0),
                numeric: numeric[index],
            }
        })
        .collect()
}

struct Measured {
    columns: Vec<TableColumn>,
    lines: Vec<TableLine>,
    header: f64,
}

fn measure(frame: &TableFrame, schedule: &Schedule, table: Option<&ScheduleTable>) -> Measured {
    let rows: Vec<(RowKind, Vec<String>)> = table.map_or_else(Vec::new, |table| table.rows.iter().map(|row| (row.kind, row.cells.iter().map(ScheduleCell::printed).collect())).collect());
    let numeric: Vec<bool> = (0..schedule.columns.len()).map(|index| table.is_some_and(|table| table.rows.iter().any(|row| matches!(row.cells.get(index), Some(ScheduleCell::Number { .. }))))).collect();
    let columns = columns_of(schedule, &rows, &numeric, frame.width);
    let (leading, air) = (LEADING * frame.text_size, PADDING * frame.text_size);
    let lines = rows
        .iter()
        .map(|(kind, cells)| {
            let cells: Vec<Vec<String>> = columns.iter().zip(cells).map(|(column, cell)| wrap(cell, characters(column.width, frame.text_size))).collect();
            let height = cells.iter().map(Vec::len).max().unwrap_or(1) as f64 * leading + air;
            TableLine { total: *kind == RowKind::Total, group: *kind == RowKind::Group, y: 0.0, height, cells }
        })
        .collect();
    Measured { columns, lines, header: HEADER_LINES as f64 * leading + air }
}

/// 🧱️ The rows from `start` on that each block holds: a block takes rows while they fit under the height of the frame, and at least one.
fn flow(frame: &TableFrame, measured: &Measured, start: usize) -> Vec<std::ops::Range<usize>> {
    let count = measured.lines.len();
    let mut blocks = Vec::new();
    let mut next = start.min(count);
    for _ in 0..frame.columns.max(1) {
        let from = next;
        let mut y = measured.header;
        while next < count && (frame.height <= 0.0 || next == from || y + measured.lines[next].height <= frame.height) {
            y += measured.lines[next].height;
            next += 1;
        }
        if from < next || blocks.is_empty() {
            blocks.push(from..next);
        }
        if next >= count {
            break;
        }
    }
    blocks
}

/// 🔗️ The first row of viewport `id`: what the viewports it continues have already shown.
fn first_row(snapshot: &ModelSnapshot, id: &str, schedule: &Schedule, table: Option<&ScheduleTable>) -> usize {
    let mut seen = BTreeSet::from([id.to_string()]);
    let mut frames = Vec::new();
    let mut at = snapshot.viewports.get(id);
    while let Some(viewport) = at {
        let Some(previous) = viewport.table.as_ref().and_then(|frame| frame.continues.as_ref()).filter(|previous| seen.insert((*previous).clone())) else { break };
        at = snapshot.viewports.get(previous).filter(|row| row.view == viewport.view);
        frames.extend(at.and_then(|row| row.table.as_ref()));
    }
    frames.iter().rev().fold(0, |start, frame| flow(frame, &measure(frame, schedule, table), start).last().map_or(start, |block| block.end))
}

/// 📋️ The table of viewport `id` of the schedule it shows, placed at `(x, y)` on the paper; none when the schedule is gone.
pub fn place(snapshot: &ModelSnapshot, id: &str, frame: &TableFrame, shown: &str, (x, y): (f64, f64), tables: &BTreeMap<&str, &ScheduleTable>) -> Option<(PlacedTable, PaperRect)> {
    let schedule = snapshot.schedules.get(shown)?;
    let table = tables.get(shown).copied();
    let measured = measure(frame, schedule, table);
    let first = first_row(snapshot, id, schedule, table).min(measured.lines.len());
    let ranges = flow(frame, &measured, first);
    let end = ranges.last().map_or(first, |block| block.end);
    let blocks: Vec<TableBlock> = ranges
        .into_iter()
        .enumerate()
        .map(|(index, range)| {
            let mut top = measured.header;
            let lines: Vec<TableLine> = measured.lines[range]
                .iter()
                .map(|line| {
                    let placed = TableLine { y: top, ..line.clone() };
                    top += line.height;
                    placed
                })
                .collect();
            TableBlock { rect: PaperRect { x: x + index as f64 * (frame.width + BLOCK_GAP), y, width: frame.width, height: top }, header_height: measured.header, lines }
        })
        .collect();
    let window = PaperRect {
        x,
        y,
        width: blocks.len() as f64 * (frame.width + BLOCK_GAP) - BLOCK_GAP,
        height: blocks.iter().map(|block| block.rect.height).fold(0.0, f64::max),
    };
    let followed = snapshot.viewports.values().any(|row| row.view == shown && row.table.as_ref().is_some_and(|next| next.continues.as_deref() == Some(id)));
    let placed = PlacedTable { columns: measured.columns, blocks, text_size: frame.text_size, first: first as u32, shown: (end - first) as u32, rows: measured.lines.len() as u32, cut: !followed && end < measured.lines.len() };
    Some((placed, window))
}
