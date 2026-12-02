//! 🧪 Isolated tests for the staged validator and the live byte-range cursor.
const XLSX_MAX_COLUMN: u32 = 16383;
const XLSX_MAX_ROW: u32 = 1048576;
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🧮️array-formula/📐️range/🦀️.rs"] mod live_range;
use live_range::ArrayRangeCursor;
#[path = "xlsx-array-field-cursor.rs"] mod field_cursor;
use field_cursor::{ArrayFieldsCursor, Failure, Grant};
fn run(range: &str, value: &str) -> Result<((u32,u32,u32,u32),String), Failure> {
 let mut c = ArrayFieldsCursor::default();
 for _ in 0..100_000 {
  let q=c.demand(value);
  assert_eq!(c.step(range,value,Grant::default())?,false);
  if c.step(range,value,q)? { return Ok(c.take(ArrayFieldsCursor::take_demand()).unwrap()); }
 }
 panic!("cursor did not terminate")
}
#[test]
fn neutral_fixture_and_live_parser_agree() {
 for line in include_str!("xlsx-array-field-cases.tsv").lines() {
  let fields: Vec<_> = line.split('\t').collect();
  let actual=run(fields[0],fields[1]);
  match fields[2] {
   "RANGE" => assert_eq!(actual,Err(Failure::InvalidRange),"{line}"),
   "FORMULA" => assert_eq!(actual,Err(Failure::InvalidFormula),"{line}"),
   bounds => {let n:Vec<u32>=bounds.split(',').map(|x|x.parse().unwrap()).collect(); assert_eq!(actual,Ok(((n[0],n[1],n[2],n[3]),fields[3].into())),"{line}");}
  }
 }
}
#[test]
fn grant_shortage_and_cancelled_prefixes_preserve_owners() {
 let range="  B2:B4 "; let value="= ä \u{2003} ";
 let mut baseline=ArrayFieldsCursor::default(); let mut turns=0;
 loop {let q=baseline.demand(value); if baseline.step(range,value,q).unwrap(){break} turns+=1;}
 for stop in 0..=turns {
  let mut c=ArrayFieldsCursor::default();
  for _ in 0..stop {let q=c.demand(value); if q.copy>0 {let mut short=q;short.copy-=1;assert!(!c.step(range,value,short).unwrap());} if q.capacity>0 {let mut short=q;short.capacity-=1;assert!(!c.step(range,value,short).unwrap());} assert!(!c.step(range,value,q).unwrap());}
  c.begin_close();
  assert_eq!(c.step(range,value,Grant{copy:usize::MAX,capacity:usize::MAX,release:usize::MAX,work:usize::MAX}),Err(Failure::Closing));
  let quote=c.demand("");
  if quote.release>0 { let mut short=quote; short.release-=1; assert!(!c.close_step(short)); assert_eq!(c.demand(""),quote); }
  while !c.close_step(c.demand("")) {}
 }
}
#[test]
fn long_whitespace_and_formula_copy_are_individually_bounded() {
 let range=format!("{}A1{}", " ".repeat(256), " ".repeat(256));
 let value=format!("={}x{}", " ".repeat(256), "é".repeat(256));
 let mut c=ArrayFieldsCursor::default(); let mut turns=0;
 loop {let q=c.demand(&value); assert!(q.work<=1); turns+=1; if c.step(&range,&value,q).unwrap(){break}}
 assert!(turns>1024);
 assert_eq!(c.take(ArrayFieldsCursor::take_demand()).unwrap().1,&value[1..]);
}
#[test]
fn changed_original_is_rejected() {
 let range=String::from("A1"); let foreign=range.clone(); let value=String::from("=1"); let mut c=ArrayFieldsCursor::default();
 let q=c.demand(&value); assert!(!c.step(&range,&value,q).unwrap());
 let q=c.demand(&value); assert_eq!(c.step(&foreign,&value,q),Err(Failure::ChangedSource));
 c.begin_close(); while !c.close_step(c.demand("")) {}
}

#[test]
fn prefix_handoff_moves_sheet_once_under_combined_quote() {
    let range = "B2:B4";
    let value = "=SUM(A1:A3)";
    let mut cursor = ArrayFieldsCursor::default();
    let mut sheet = Some(String::from("Sheet ä"));
    let pointer = sheet.as_ref().unwrap().as_ptr();
    let quote = ArrayFieldsCursor::take_prefix_demand();
    assert!(cursor.take_prefix(&mut sheet, quote).is_none());
    for _ in 0..100 {
        let demand = cursor.demand(value);
        if cursor.step(range, value, demand).unwrap() { break; }
    }
    assert!(cursor.take_prefix(&mut sheet, Grant { copy: quote.copy - 1, ..quote }).is_none());
    assert_eq!(sheet.as_ref().unwrap().as_ptr(), pointer);
    let (sheet_name, bounds, formula) = cursor.take_prefix(&mut sheet, quote).unwrap().into_parts();
    assert_eq!(sheet_name.as_ptr(), pointer);
    assert_eq!(bounds, (2,1,4,1));
    assert_eq!(formula, "SUM(A1:A3)");
    assert!(sheet.is_none());
    assert!(cursor.take_prefix(&mut Some("replacement".into()), quote).is_none());
}
