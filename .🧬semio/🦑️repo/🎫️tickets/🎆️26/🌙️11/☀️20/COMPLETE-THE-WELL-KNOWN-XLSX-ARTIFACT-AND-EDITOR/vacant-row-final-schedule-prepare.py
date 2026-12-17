from pathlib import Path

ticket = Path(__file__).resolve().parent
stage = ticket / "🗑️generated"
out = stage / "store-array-vacant-row-final-schedule"
out.mkdir(parents=True, exist_ok=True)
base = (stage / "store-array-vacant-row-sheetdata/fixture.rs").read_text()
base += '\n#[path="' + str(stage / "store-array-sparse-batch/batch.rs") + '"] mod batch;\n'
base = base.replace('let mut row_slot=None;let mut output=None;', 'let mut schedule=batch::SparseWorksheetBatch::new(1,3).unwrap();let mut row_slot=None;let mut output=None;')
base = base.replace('row.push_cell(&proof,parent,&mut cell,&mut effect(d,w)).unwrap();assert!(cell.is_none());released+=retire_cell(writer);', '''row.push_cell(&proof,parent,&mut cell,&mut effect(d,w)).unwrap();assert!(cell.is_none());released+=retire_cell(writer);
   let target=batch::Target{ordinal,row:5,column:[0,2,4][ordinal],site:site::Site::MissingRow{sheet_data:1,gap:0},edit:batch::CellEdit::Insert};assert_eq!(schedule.next(Some(target)).unwrap(),batch::Schedule::Cell(target));schedule.accept(Some(target),batch::Schedule::Cell(target)).unwrap();''')
base = base.replace('assert_eq!(allocated,released+heap(node));flush_row(parent,&mut output);', '''assert_eq!(allocated,released+heap(node));let finish=schedule.next(None).unwrap();assert_eq!(finish,batch::Schedule::FinishRow(batch::RowEdits{row:5,location:batch::RowLocation::Vacancy(0),additions:3,removals:0}));schedule.accept(None,finish).unwrap();assert_eq!(schedule.finish_sheet_counts(1).unwrap(),(1,0));assert!(!schedule.complete());flush_row(parent,&mut output,&mut schedule);''')
base = base.replace("fn flush_row(parent:RetainedCloneRef<'_,XmlNode>,output:&mut Option<XmlNode>)", "fn flush_row(parent:RetainedCloneRef<'_,XmlNode>,output:&mut Option<XmlNode>,schedule:&mut batch::SparseWorksheetBatch)")
base = base.replace('assert!(driver.is_none());\n}', 'assert!(driver.is_none());assert!(!schedule.complete());schedule.accept(None,batch::Schedule::FinishSheet{additions:1}).unwrap();assert!(schedule.complete());\n}')
assert "flush_row(parent,&mut output,&mut schedule)" in base
assert "schedule.accept(Some(target),batch::Schedule::Cell(target))" in base
assert "schedule.accept(None,batch::Schedule::FinishSheet{additions:1})" in base
(out / "fixture.rs").write_text(base)
