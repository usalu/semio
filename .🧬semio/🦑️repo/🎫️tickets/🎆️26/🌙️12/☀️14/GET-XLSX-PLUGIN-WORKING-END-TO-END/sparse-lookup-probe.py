"""🔎 Compile the current lookup implementation against a minimal calculation host."""
from pathlib import Path
import subprocess
import sys
import tempfile

root = Path(sys.argv[1])
core = (root / "🦀️.rs").read_text()
lookup = (root / "🔎️lookup/🦀️.rs").read_text()
criteria = (root / "🔎️criteria/🦀️.rs").read_text()

def section(source, start, end):
    return source[source.index(start):source.index(end, source.index(start))]

source = r'''
#![allow(dead_code)]
use std::{alloc::{GlobalAlloc, Layout, System}, cell::Cell, cmp::Ordering, collections::BTreeMap};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

struct CountingAllocator;
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) { unsafe { System.dealloc(ptr, layout) } }
}

#[derive(Clone, Debug, PartialEq)] enum Val { Empty, Text(String), Num(f64), Bool(bool) }
type XlsxCellValue = Val;
#[derive(Clone, Copy, PartialEq, Debug)] enum Fail { Unsupported, Excel(&'static str) }
type Eval<T> = Result<T, Fail>;
const VALUE: Fail = Fail::Excel("#VALUE!");
const NA: Fail = Fail::Excel("#N/A");
const REF: Fail = Fail::Excel("#REF!");
impl Val {
    fn number(&self) -> Eval<f64> {
        match self { Self::Empty => Ok(0.0), Self::Num(value) => Ok(*value),
                     Self::Bool(value) => Ok(f64::from(*value)), Self::Text(value) => value.parse().map_err(|_| VALUE) }
    }
}
#[derive(Clone, Copy)] struct Area { first_sheet: usize, last_sheet: usize, rows: (u32,u32), cols: (u32,u32) }
enum Expr { Value(Val), Range(Area) }
enum Operand { Area(Area), Scalar }
struct Group { sheet: String, first_row: u32, last_row: u32, first_col: u32, last_col: u32 }
struct Sheet { name: String }
struct Workbook { sheets: Vec<Sheet> }
struct Calc<'a> {
    arrays: Vec<Group>, workbook: Workbook, cells: Vec<BTreeMap<(u32,u32), &'a XlsxCellValue>>, visits: Cell<usize>,
}
impl<'a> Calc<'a> {
    fn argument(&self, _: usize, args: &[Option<Expr>], i: usize) -> Eval<Val> {
        match args.get(i).and_then(Option::as_ref) { Some(Expr::Value(v)) => Ok(v.clone()), _ => Err(VALUE) }
    }
    fn operand(&self, _: usize, expr: &Expr) -> Eval<Operand> {
        Ok(match expr { Expr::Range(area) => Operand::Area(*area), _ => Operand::Scalar })
    }
    fn stored_cell_value(&self, _: usize, _: u32, _: u32, stored: Option<&Val>) -> Eval<Val> {
        self.visits.set(self.visits.get() + 1);
        Ok(stored.cloned().unwrap_or(Val::Empty))
    }
    fn cell_value(&self, sheet: usize, row: u32, col: u32) -> Eval<Val> {
        self.stored_cell_value(sheet, row, col, self.cells[sheet].get(&(row, col)).copied())
    }
'''
source += section(core, "    fn area_entries", "    fn area_has_uncertain_array") + "\n}\n"
source += section(core, "fn compare(left:", "fn round_half_away")
source += "mod criteria { use std::borrow::Cow;\n" + criteria[criteria.index("#[derive(Clone, Copy)]\npub(super) enum Token"):] + "\n}"
source += "\nmod lookup {\n" + lookup + "\n}"
source += r'''
fn text(value: &str) -> Val { Val::Text(value.into()) }
fn val(value: Val) -> Option<Expr> { Some(Expr::Value(value)) }
fn num(value: f64) -> Option<Expr> { val(Val::Num(value)) }
fn range(rows: (u32,u32), cols: (u32,u32)) -> Option<Expr> {
    Some(Expr::Range(Area { first_sheet: 0, last_sheet: 0, rows, cols }))
}
fn main() {
    let labels = [text("Alpha"), text("alpine"), text("ALPHA"), text("literal*"), text("literal?"), text("literal~"), text("München")];
    let one = Val::Num(1.0);
    let nine = Val::Num(9.0);
    let three = Val::Num(3.0);
    let thirty = Val::Num(30.0);
    let missing = val(text("missing"));
    let mut cells = BTreeMap::new();
    for (row, value) in [2,4,6,7,8,9,10].into_iter().zip(&labels) { cells.insert((row, 0), value); }
    for (column, value) in [(3,&one),(4,&three),(6,&nine)] { cells.insert((2, column), value); }
    cells.insert((3,4), &thirty);
    for row in 1..=100_000 { cells.insert((row, 2), &one); }
    let calc = Calc { arrays: vec![], workbook: Workbook { sheets: vec![Sheet { name: "S".into() }] }, cells: vec![cells], visits: Cell::new(0) };
    for (pattern, expected) in [("aLPhA",2.0),("ALP*",2.0),("literal~*",7.0),("literal~?",8.0),("literal~~",9.0),("mÜNCHEN",10.0)] {
        assert_eq!(calc.exact_lookup(0, "MATCH", &[val(text(pattern)), range((1,12),(0,0)), num(0.0)]), Ok(Val::Num(expected)));
    }
    assert_eq!(calc.exact_lookup(0,"MATCH",&[num(8.0),range((2,2),(3,6)),num(1.0)]), Ok(Val::Num(2.0)));
    assert_eq!(calc.exact_lookup(0,"MATCH",&[val(text("absent")),range((1,12),(0,0)),num(0.0)]), Err(NA));
    assert_eq!(calc.modern_lookup(0,"XMATCH",&[val(text("ALP*")),range((1,12),(0,0)),num(2.0),num(-1.0)]), Ok(Val::Num(6.0)));
    assert_eq!(calc.modern_lookup(0,"XLOOKUP",&[num(8.0),range((2,2),(3,6)),range((3,3),(3,6)),missing,num(-1.0),num(2.0)]), Ok(Val::Num(30.0)));
    assert_eq!(compare(&text("München"), &text("MÜNCHEN")), Ordering::Equal);
    assert_eq!(compare(&Val::Empty, &Val::Bool(false)), Ordering::Equal);
    assert_eq!(compare(&Val::Empty, &text("")), Ordering::Equal);
    let args = [num(1.0), range((1,100_000),(2,2)), num(0.0)];
    let before = ALLOCATIONS.load(Relaxed);
    calc.visits.set(0);
    let result = calc.exact_lookup(0, "MATCH", &args);
    let allocations = ALLOCATIONS.load(Relaxed) - before;
    assert_eq!(result, Ok(Val::Num(1.0)));
    assert_eq!(calc.visits.get(), 1);
    assert_eq!(allocations, 0);
    let args = [num(1.0), range((1,100_000),(2,2)), num(0.0), num(-1.0)];
    let before = ALLOCATIONS.load(Relaxed);
    calc.visits.set(0);
    let result = calc.modern_lookup(0, "XMATCH", &args);
    let allocations = ALLOCATIONS.load(Relaxed) - before;
    assert_eq!(result, Ok(Val::Num(100_000.0)));
    assert_eq!(calc.visits.get(), 1);
    assert_eq!(allocations, 0);
    println!("15 lookup and comparison cases passed; forward and reverse hits visit one of 100,000 cells without heap allocation");
}
'''
output = Path(__file__).parent / "🗑️generated"
output.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=output) as directory:
    work = Path(directory)
    unit = work / "lookup.rs"
    unit.write_text(source)
    binary = work / "lookup"
    rustc = Path.home() / ".cargo" / "bin" / "rustc"
    subprocess.run([rustc, "--edition=2024", "-o", binary, unit], check=True)
    subprocess.run([binary], check=True)
