from pathlib import Path
from hashlib import sha256
import json

ticket = Path(__file__).parent
generated = ticket / '🗑️generated'
source = (generated / 'am/01/objects/3daf301f3f902adb6ec175a207cd10daa08b86a4bc8a1f42b02baef069394139').read_text()
test = (generated / 'am/01/objects/abfff9c165df725dfc0f42463085b2be53321cc05a02cf4408cbf4018b21197d').read_text()
test += '''

#[test]
fn incremental_ink_matches_eager_marks_in_dxf_order() {
    use semio_s_artifact_bim_model_incremental_tests::standards::v1::subsets::any::io::export::sheets::ink::{SheetInkCursor, SheetInkGroup, SheetInkStep};
    use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::sheet_layout::tables::{PlacedTable, TableBlock, TableColumn, TableLine};
    for revisions in [0, 2] {
        let model = model(revisions);
        let drawings: BTreeMap<&str, &ViewLinework> = BTreeMap::new();
        let mut layout = layout_of(&model, "sh-1", &drawings, &Default::default());
        if revisions == 2 {
            let rect = PaperRect { x: 20.0, y: 20.0, width: 60.0, height: 20.0 };
            layout.viewports[0].table = Some(PlacedTable {
                columns: vec![TableColumn { field: None, key: "name".into(), heading: "Name".into(), width: 40.0, numeric: false }, TableColumn { field: None, key: "count".into(), heading: "Count".into(), width: 20.0, numeric: true }],
                blocks: vec![TableBlock { rect, header_height: 8.0, lines: vec![TableLine { total: false, group: false, y: 8.0, height: 6.0, cells: vec![vec!["Door".into()], vec!["3".into()]] }, TableLine { total: true, group: false, y: 14.0, height: 6.0, cells: vec![vec!["".into()], vec!["4".into()]] }] }],
                text_size: 2.5, first: 0, shown: 2, rows: 2, cut: false,
            });
            layout.clouds.push(vec![(1.0, 2.0), (3.0, 4.0), (5.0, 6.0)]);
        }
        let labels = labels();
        let eager = sheet_marks(&layout, &labels);
        let expected = eager.frame.into_iter().map(|m| (SheetInkGroup::Frame, m))
            .chain(eager.schedules.into_iter().flat_map(|(_, marks)| marks.into_iter().map(|m| (SheetInkGroup::Schedules, m))))
            .chain(eager.captions.into_iter().map(|m| (SheetInkGroup::Captions, m)))
            .chain(eager.north_arrows.into_iter().flat_map(|arrow| arrow.marks.into_iter().map(|m| (SheetInkGroup::NorthArrows, m))))
            .chain(eager.title_block.into_iter().map(|m| (SheetInkGroup::TitleBlock, m)))
            .chain(eager.revisions.into_iter().map(|m| (SheetInkGroup::Revisions, m))).collect::<Vec<_>>();
        let mut cursor = SheetInkCursor::new();
        let mut actual = Vec::new();
        loop { match cursor.step(&layout, &labels) { SheetInkStep::Mark(group, mark) => actual.push((group, mark)), SheetInkStep::Progress => {}, SheetInkStep::Done => break } }
        assert_eq!(actual, expected);
    }
}
'''
objects = generated / 'sheet-objects'
def store(value):
    digest = sha256(value.encode()).hexdigest()
    (objects / digest).write_text(value)
    return digest
print('test', store(test))

cursor = r'''
/// 🗂️ The canonical groups of a sheet's printable ink.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum SheetInkGroup { Frame, Schedules, Captions, NorthArrows, TitleBlock, Revisions }

/// 🪜️ One mark, a bounded transition, or the end of a sheet's ink.
pub enum SheetInkStep { Mark(SheetInkGroup, Mark), Progress, Done }

/// 🧵️ A borrowed-input cursor over sheet marks, without retaining a sheet or its marks.
#[derive(Default, semio_framework_value::RetireOwned)]
pub struct SheetInkCursor {
    phase: usize, viewport: usize, block: usize, item: usize, row: usize, sub: usize,
    line: usize, pending: Vec<String>,
}

impl SheetInkCursor {
    /// 🌱️ Starts before the frame without allocating.
    pub fn new() -> Self { Self::default() }

    /// ▶️ Emits one mark or advances one state. Wrapping a single cell may scale with its text.
    pub fn step(&mut self, layout: &SheetLayout, labels: &TitleLabels) -> SheetInkStep {
        use SheetInkGroup as G;
        use SheetInkStep::{Done, Mark as Emit, Progress};
        match self.phase {
            0 => { self.phase = 1; Emit(G::Frame, Mark::Rect { class: "frame", rect: layout.frame, width: FRAME_WIDTH }) }
            1 => {
                let Some(placed) = layout.viewports.get(self.viewport) else { self.phase = 2; self.viewport = 0; return Progress };
                let Some(table) = placed.table.as_ref() else { self.viewport += 1; return Progress };
                let Some(block) = table.blocks.get(self.block) else { self.viewport += 1; self.block = 0; self.item = 0; self.row = 0; self.sub = 0; return Progress };
                let rect = block.rect;
                let size = table.text_size;
                let (pad, leading) = (PADDING * size, LEADING * size);
                let baseline = |top: f64, line: usize| rect.y + top + pad / 2.0 + size + line as f64 * leading;
                let left = |index: usize| table.columns.iter().take(index).fold(rect.x, |x, column| x + column.width);
                let at = |index: usize| if table.columns[index].numeric { (left(index) + table.columns[index].width - pad, Anchor::End) } else { (left(index) + pad, Anchor::Start) };
                match self.sub {
                    0 => { self.sub = 1; self.item = 1; Emit(G::Schedules, Mark::Rect { class: "schedule", rect, width: OUTLINE_WIDTH }) }
                    1 => if self.item < table.columns.len() { let x = left(self.item); self.item += 1; Emit(G::Schedules, Mark::Line { class: "schedule-column", from: (x, rect.y), to: (x, rect.bottom()), width: GRID_WIDTH }) } else { self.sub = 2; Progress },
                    2 => { self.sub = 3; self.item = 0; Emit(G::Schedules, Mark::Line { class: "schedule-header", from: (rect.x, rect.y + block.header_height), to: (rect.right(), rect.y + block.header_height), width: OUTLINE_WIDTH }) }
                    3 => {
                        let Some(column) = table.columns.get(self.item) else { self.sub = 4; self.item = 0; return Progress };
                        if let Some(text) = self.pending.pop() { let (x, anchor) = at(self.item); let y = baseline(0.0, self.line); self.line += 1; Emit(G::Schedules, Mark::Text { class: "schedule-heading", x, y, size, bold: true, anchor, text }) }
                        else if self.line > 0 { self.item += 1; self.line = 0; Progress }
                        else { let heading = column.field.as_ref().and_then(|field| labels.headings.get(field)).unwrap_or(&column.heading); self.pending = wrap(heading, characters(column.width, size)).into_iter().take(HEADER_LINES).collect(); self.pending.reverse(); if self.pending.is_empty() { self.item += 1; } Progress }
                    }
                    4 => {
                        let Some(row) = block.lines.get(self.row) else { self.block += 1; self.row = 0; self.item = 0; self.sub = 0; return Progress };
                        let Some(cell) = row.cells.get(self.item) else { self.sub = 5; return Progress };
                        if let Some(text) = self.pending.pop() { let line = self.line; self.line += 1; if text.is_empty() { return Progress } let (x, anchor) = at(self.item); Emit(G::Schedules, Mark::Text { class: "schedule-cell", x, y: baseline(row.y, line), size, bold: row.total || row.group, anchor, text }) }
                        else if self.line > 0 { self.item += 1; self.line = 0; Progress }
                        else {
                            let column = &table.columns[self.item];
                            let room = row.cells.iter().map(Vec::len).max().unwrap_or(1);
                            let total = row.total.then(|| row.cells.iter().position(|cell| cell.iter().all(String::is_empty))).flatten();
                            let joined = cell.join(" ");
                            self.pending = if total == Some(self.item) { vec![labels.total.clone()] } else if let Some(word) = labels.values.get(&format!("{}/{joined}", column.key)) { wrap(word, characters(column.width, size)).into_iter().take(room).collect() } else { cell.clone() };
                            self.pending.reverse();
                            if self.pending.is_empty() { self.item += 1; }
                            Progress
                        }
                    }
                    _ => { let row = &block.lines[self.row]; self.row += 1; self.item = 0; self.sub = 4; Emit(G::Schedules, Mark::Line { class: "schedule-row", from: (rect.x, rect.y + row.y + row.height), to: (rect.right(), rect.y + row.y + row.height), width: GRID_WIDTH }) }
                }
            }
            2 => if let Some(placed) = layout.viewports.get(self.viewport) { self.viewport += 1; Emit(G::Captions, Mark::Text { class: "caption", x: placed.window.x, y: placed.window.bottom() + CAPTION_GAP, size: CAPTION_SIZE, bold: true, anchor: Anchor::Start, text: if placed.table.is_some() { placed.label.clone() } else { caption_text(&placed.label, placed.scale) } }) } else { self.phase = 3; self.viewport = 0; Progress },
            3 => {
                let Some(placed) = layout.viewports.get(self.viewport) else { self.phase = 4; self.item = 0; self.sub = 0; return Progress };
                let Some(angle) = placed.north else { self.viewport += 1; return Progress };
                let arrow = north_arrow(&placed.viewport, &placed.window, angle, &labels.north);
                let mark = arrow.marks.into_iter().nth(self.sub);
                if let Some(mark) = mark { self.sub += 1; Emit(G::NorthArrows, mark) } else { self.sub = 0; self.viewport += 1; Progress }
            }
            4 => {
                if self.sub == 0 { self.sub = 1; return Emit(G::TitleBlock, Mark::Rect { class: "title-block", rect: layout.title_block.rect, width: OUTLINE_WIDTH }); }
                let Some(cell) = layout.title_block.cells.get(self.item) else { self.phase = 5; self.item = 0; self.sub = 0; return Progress };
                let k = (cell.rect.height / FULL_ROW).min(1.0); let (size, bold) = value_size(cell.field);
                let mark = match self.sub {
                    1 => Mark::Rect { class: "title-cell", rect: cell.rect, width: GRID_WIDTH },
                    2 => Mark::Text { class: "cell-label", x: cell.rect.x + INSET, y: cell.rect.y + 3.2 * k, size: HEADING_SIZE * k, bold: false, anchor: Anchor::Start, text: labels.field(cell.field).to_string() },
                    _ => Mark::Text { class: "cell-value", x: cell.rect.x + INSET, y: cell.rect.bottom() - 4.5 * k, size: size * k, bold, anchor: Anchor::Start, text: cell.value.clone() },
                };
                if self.sub == 3 { self.item += 1; self.sub = 1; } else { self.sub += 1; }
                Emit(G::TitleBlock, mark)
            }
            5 => {
                let table = &layout.revisions; let edges = column_edges(table.rect.width);
                if table.rows.is_empty() { self.phase = 6; self.item = 0; self.sub = 0; return Progress; }
                if self.sub == 0 { self.sub = 1; return Emit(G::Revisions, Mark::Rect { class: "revision-table", rect: table.rect, width: OUTLINE_WIDTH }); }
                if self.sub == 1 { if self.item < 4 { let i = self.item; self.item += 1; return Emit(G::Revisions, Mark::Text { class: "revision-heading", x: table.rect.x + edges[i] + INSET, y: table.rect.y + 4.2, size: REVISION_SIZE, bold: true, anchor: Anchor::Start, text: labels.columns()[i].to_string() }); } self.item = 1; self.sub = 2; return Progress; }
                if self.sub == 2 { if self.item < 4 { let x = table.rect.x + edges[self.item]; self.item += 1; return Emit(G::Revisions, Mark::Line { class: "revision-column", from: (x, table.rect.y), to: (x, table.rect.bottom()), width: GRID_WIDTH }); } self.item = 0; self.sub = 3; return Progress; }
                let Some(row) = table.rows.get(self.row) else { self.phase = 6; self.item = 0; self.sub = 0; self.row = 0; return Progress };
                if self.sub == 3 { self.sub = 4; return Emit(G::Revisions, Mark::Rect { class: "revision-row", rect: row.rect, width: GRID_WIDTH }); }
                let texts = [&row.mark, &row.date, &row.description, &row.author]; let i = self.item; let mark = Mark::Text { class: "revision-text", x: row.rect.x + edges[i] + INSET, y: row.rect.y + 4.2, size: REVISION_SIZE, bold: false, anchor: Anchor::Start, text: texts[i].clone() };
                self.item += 1; if self.item == 4 { self.item = 0; self.row += 1; self.sub = 3; }
                Emit(G::Revisions, mark)
            }
            6 => {
                let Some(cloud) = layout.clouds.get(self.item) else { self.phase = 7; return Progress };
                if cloud.is_empty() || self.sub >= cloud.len() { self.item += 1; self.sub = 0; return Progress; }
                let mark = Mark::Line { class: "revision-cloud", from: cloud[self.sub], to: cloud[(self.sub + 1) % cloud.len()], width: OUTLINE_WIDTH }; self.sub += 1; Emit(G::Revisions, mark)
            }
            _ => Done,
        }
    }
}
'''
source = source.replace('PaperRect, SheetLayout, TitleField, NORTH_DROP', 'PaperRect, PlacedViewport, SheetLayout, TitleField, NORTH_DROP', 1)
helpers = '''
fn frame_mark(layout: &SheetLayout) -> Mark {
    Mark::Rect { class: "frame", rect: layout.frame, width: FRAME_WIDTH }
}

fn caption_mark(placed: &PlacedViewport) -> Mark {
    Mark::Text { class: "caption", x: placed.window.x, y: placed.window.bottom() + CAPTION_GAP, size: CAPTION_SIZE, bold: true, anchor: Anchor::Start, text: if placed.table.is_some() { placed.label.clone() } else { caption_text(&placed.label, placed.scale) } }
}
'''
anchor = '\n/// ✒️ The marks of one placed schedule:'
assert anchor in source
source = source.replace(anchor, '\n' + helpers + anchor, 1)
old_frame = 'let frame = vec![Mark::Rect { class: "frame", rect: layout.frame, width: FRAME_WIDTH }];'
old_caption = '.map(|placed| Mark::Text { class: "caption", x: placed.window.x, y: placed.window.bottom() + CAPTION_GAP, size: CAPTION_SIZE, bold: true, anchor: Anchor::Start, text: if placed.table.is_some() { placed.label.clone() } else { caption_text(&placed.label, placed.scale) } })'
assert old_frame in source and old_caption in source
source = source.replace(old_frame, 'let frame = vec![frame_mark(layout)];', 1).replace(old_caption, '.map(caption_mark)', 1)
cursor = cursor.replace('Emit(G::Frame, Mark::Rect { class: "frame", rect: layout.frame, width: FRAME_WIDTH })', 'Emit(G::Frame, frame_mark(layout))', 1)
cursor = cursor.replace('Emit(G::Captions, Mark::Text { class: "caption", x: placed.window.x, y: placed.window.bottom() + CAPTION_GAP, size: CAPTION_SIZE, bold: true, anchor: Anchor::Start, text: if placed.table.is_some() { placed.label.clone() } else { caption_text(&placed.label, placed.scale) } })', 'Emit(G::Captions, caption_mark(placed))', 1)
source += '\n' + cursor + '\n'
source_id = store(source)
test_id = store(test)
print('source', source_id)
base = '✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📄️sheets/✒️ink/'
rows = [
    {'stage':'guest', 'path':base+'🦀️.rs', 'before':'3daf301f3f902adb6ec175a207cd10daa08b86a4bc8a1f42b02baef069394139', 'after':source_id, 'source':'object'},
    {'stage':'guest', 'path':base+'🧪️tests/🔬️unit/🦀️.rs', 'before':'abfff9c165df725dfc0f42463085b2be53321cc05a02cf4408cbf4018b21197d', 'after':test_id, 'source':'object'},
]
encoded = json.dumps(rows, ensure_ascii=False, indent=2)+'\n'
(ticket / 'bim-sheet-ink-cursor-fragment.json').write_text(encoded)
print('fragment', sha256(encoded.encode()).hexdigest())
