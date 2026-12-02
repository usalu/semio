"""🧪 Compile and compare retained and cold placement against current XLSX source."""

import json
import os
import runpy
import subprocess
from pathlib import Path

ticket = Path(__file__).resolve().parent
runpy.run_path(str(ticket / 'xlsx-retained-row-harness.py'))
base = Path.cwd() / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/📐️cell-placement/🦀️.rs'
source = base.read_text()
placement = source[source.index('/// 📍️ One allowed insertion slot'):source.index('/// 🔩️ Adds or removes an explicit reference')]
groups = (base.parent.parent / '🧭️cell-address/🧮️array-groups/🦀️.rs').read_text()
vacancy = groups[groups.index('#[derive(Default)]\nstruct ArrayVacancy'):groups.index('\nimpl ArrayGroupCursor')]
row_record = next(line for line in groups.splitlines() if 'vacancy.row_insertion.record(' in line)
row_match = next(line for line in groups.splitlines() if 'row == vacancy.target.0 && vacancy.matching_row.is_none()' in line)
cell_record = next(line for line in groups.splitlines() if 'vacancy.cell_insertion.record(' in line)
planner = (base.parent.parent.parent / '🧬️mutations/🧭️canonical-edit/🦀️.rs').read_text()
cell_choice = next(line for line in planner.splitlines() if 'let (index, previous, next) = if let Some((_, probe))' in line)
row_choice = next(line for line in planner.splitlines() if 'let index = if let Some((_, probe)) = verified_placement' in line)
cases = json.loads((ticket / 'xlsx-retained-slot-cases.json').read_text())
checks = []
for case in cases:
    events = ''.join(f'probe.record({index}, {position}, {str(explicit).lower()}, {case["target"]});' for index, position, explicit in case['events'])
    if 'error' in case:
        assertion = f'assert_eq!(probe.resolve(WorksheetAxis::Columns(1), {case["target"]}).unwrap_err(), {json.dumps(case["error"])});'
    else:
        index, previous = case['expected']
        prior = 'None' if previous is None else f'Some({previous})'
        assertion = f'assert_eq!(probe.resolve(WorksheetAxis::Columns(1), {case["target"]}).unwrap(), ({index}, {prior}));'
    mutability = 'mut ' if events else ''
    checks.append('{ let ' + mutability + 'probe = WorksheetInsertionProbe::default();' + events + assertion + ' }')
generated = ticket / '🗑️generated'
text = (generated / 'xlsx-retained-row.rs').read_text()
integration = '''
 for ns in SPREADSHEETML_NAMESPACES {
  let mut scenarios = vec![
   (vec![element("row", &[("r","2")], vec![element("c", &[("r","A2")], vec![]), element("f:skip", &[("xmlns:f","urn:foreign")], vec![]), element("c", &[("r","C2")], vec![])])], Some(0)),
   (vec![element("row", &[("r","2")], vec![element("c", &[], vec![]), element("c", &[("r","C2")], vec![])])], Some(0)),
   (vec![element("row", &[("r","2")], vec![element("c", &[("r","C2")], vec![]), element("c", &[("r","A2")], vec![])])], Some(0)),
   ({ let mut cells = vec![element("c", &[("r","A2")], vec![])]; cells.extend((0..1000).map(|_| element("f:skip", &[("xmlns:f","urn:foreign")], vec![]))); cells.push(element("c", &[("r","C2")], vec![])); vec![element("row", &[("r","2")], cells)] }, Some(0)),
   (vec![element("row", &[("r","1")], vec![]), element("row", &[("r","3")], vec![])], None),
   (vec![element("row", &[("r","5")], vec![]), element("row", &[("r","2")], vec![element("c", &[("r","C2")], vec![])]), element("row", &[("r","2")], vec![])], Some(1)),
  ];
  let mut random = 0x1234_5678u32;
  for _ in 0..1000 {
   let mut cells = Vec::new();
   for _ in 0..12 {
    random = random.wrapping_mul(1664525).wrapping_add(1013904223);
    if random % 7 == 0 { cells.push(element("f:skip", &[("xmlns:f","urn:foreign")], vec![])); }
    else if random % 3 == 0 { cells.push(element("c", &[], vec![])); }
    else { let reference = format!("{}2", (b'A' + ((random >> 8) % 8) as u8) as char); cells.push(element("c", &[("r", &reference)], vec![])); }
   }
   scenarios.push((vec![element("row", &[("r","2")], cells)], Some(0)));
  }
  for (rows, expected_row) in scenarios {
   let root = element("worksheet", &[("xmlns",ns)], vec![element("sheetData", &[], rows.clone())]);
   let mut vacancy = ArrayVacancy { target: (2,1,2,1), ..Default::default() };
   let mut cursor = cells::WorksheetCellCursor::default();
   loop { let (work,status) = cursor.advance(&root,4)?; assert!(work <= 4); match status {
    cells::WorksheetCellStatus::Row { index, row, explicit } => { ROW_RECORD ROW_MATCH },
    cells::WorksheetCellStatus::Cell(position) => { CELL_RECORD },
    cells::WorksheetCellStatus::Complete => break, _ => {}
   } }
   assert_eq!(vacancy.matching_row, expected_row);
   let scope = vec![(String::new(),ns.to_string())];
   let (axis, coordinate, items, probe) = if let Some(index) = vacancy.matching_row {
    let XmlNode::Element { children, .. } = &rows[index] else { unreachable!() };
    (WorksheetAxis::Columns(2), 1, children.as_slice(), vacancy.cell_insertion)
   } else { (WorksheetAxis::Rows, 2, rows.as_slice(), vacancy.row_insertion) };
   let cold = match worksheet_insertion(items, &scope, ns, axis, coordinate, None) {
    Ok(cold) => cold,
    Err(error) => { assert_eq!(probe.resolve(axis, coordinate).unwrap_err(), error); continue },
   };
   assert_eq!(probe.resolve(axis, coordinate)?, (cold.index, cold.previous));
   for verified_placement in [None, Some((vacancy.matching_row, probe))] {
    let physical = None; let namespace = ns;
    if vacancy.matching_row.is_some() {
     let children = items; let row_scope = scope.clone(); let column = coordinate;
CELL_CHOICE
     assert_eq!((index, previous), (cold.index, cold.previous)); let _ = next;
    } else {
     let rows = items; let sheet_data_scope = scope.clone(); let row_number = coordinate;
ROW_CHOICE
     assert_eq!(index, cold.index);
    }
   }
  }
 }
'''.replace('ROW_RECORD', row_record).replace('ROW_MATCH', row_match).replace('CELL_RECORD', cell_record).replace('CELL_CHOICE', cell_choice).replace('ROW_CHOICE', row_choice)
text = text.replace('fn main() -> Result<(), String> {', placement + '\ntype Rectangle = (u32,u32,u32,u32);\n' + vacancy + '\nfn main() -> Result<(), String> {\n' + '\n'.join(checks) + integration, 1)
rust = generated / 'xlsx-retained-slot.rs'
binary = generated / ('xlsx-retained-slot.exe' if os.name == 'nt' else 'xlsx-retained-slot')
rust.write_text(text, encoding='utf-8')
subprocess.run(['rustc', '--edition=2021', str(rust), '-o', str(binary)], check=True)
subprocess.run([str(binary)], check=True)
