#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🧭️canonical-edit/sheet-slot-identity.rs"]
mod selected;
#[test] fn case_0() { assert_eq!(selected::sheet_slot_identity("xl/workbook.xml", [].into_iter(), [].into_iter()), (1, "xl/worksheets/sheet1.xml".into(), "worksheets/sheet1.xml".into())); }
#[test] fn case_1() { assert_eq!(selected::sheet_slot_identity("xl/workbook.xml", [1,3].into_iter(), ["xl/worksheets/sheet1.xml"].into_iter()), (2, "xl/worksheets/sheet2.xml".into(), "worksheets/sheet2.xml".into())); }
#[test] fn case_2() { assert_eq!(selected::sheet_slot_identity("workbook.xml", [2,1].into_iter(), ["worksheets/sheet1.xml","worksheets/sheet3.xml"].into_iter()), (3, "worksheets/sheet2.xml".into(), "worksheets/sheet2.xml".into())); }
#[test] fn case_3() { assert_eq!(selected::sheet_slot_identity("/xl/workbook.xml", [1].into_iter(), ["xl/worksheets/sheet1.xml"].into_iter()), (2, "/xl/worksheets/sheet2.xml".into(), "worksheets/sheet2.xml".into())); }
