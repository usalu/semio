use std::{alloc::{GlobalAlloc, Layout, System}, cell::Cell};

thread_local! { static WATCH: Cell<bool> = const { Cell::new(false) }; static ALLOCATED: Cell<usize> = const { Cell::new(0) }; }
struct Audited;
#[global_allocator]
static ALLOCATOR: Audited = Audited;
unsafe impl GlobalAlloc for Audited {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if WATCH.with(Cell::get) { ALLOCATED.with(|sum| sum.set(sum.get() + layout.size())); }
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) { unsafe { System.dealloc(ptr, layout) } }
}

fn one(cursor: &mut TabSeparatedActions, input: &str) -> Result<Option<TabSeparatedAction>, ClipboardTextFault> {
    let start = cursor.position();
    WATCH.with(|watch| watch.set(true));
    let outcome = cursor.next(input, 1);
    WATCH.with(|watch| watch.set(false));
    assert_eq!(ALLOCATED.with(|sum| sum.replace(0)), 0);
    assert!(cursor.position() - start <= 1);
    outcome
}

fn assert_rows(input: &str, expected: &[&[&str]]) {
    let mut cursor = TabSeparatedActions::new(input);
    let mut rows = vec![];
    let mut row = vec![];
    let mut field = String::new();
    for _ in 0..(2 * input.len() + 8) {
        match one(&mut cursor, input).unwrap() {
            Some(TabSeparatedAction::Text(value)) => field.push(value),
            Some(TabSeparatedAction::FieldEnd) => row.push(std::mem::take(&mut field)),
            Some(TabSeparatedAction::RowEnd) => rows.push(std::mem::take(&mut row)),
            Some(TabSeparatedAction::Ready) => { assert_eq!(rows, expected); return; },
            None => {},
        }
    }
    panic!("TSV grammar did not reach its terminal action");
}

#[test]
fn original_one_byte_grammar_matches_the_independent_csv_results() {
    DECLARED_CASES
}

#[test]
fn malformed_and_foreign_text_refuse_without_allocating() {
    for (input, expected) in [
        ("\"a\"β", ClipboardTextFault::TrailingQuotedText),
        ("\"a", ClipboardTextFault::UnterminatedQuote),
    ] {
        let mut cursor = TabSeparatedActions::new(input);
        let mut actual = None;
        for _ in 0..input.len()+4 {
            match one(&mut cursor, input) {
                Ok(Some(TabSeparatedAction::Ready)) => break,
                Err(fault) => { actual = Some(fault); break; }
                _ => {},
            }
        }
        assert_eq!(actual, Some(expected));
    }
    let input = String::from("a\tb");
    let other = input.clone();
    let mut cursor = TabSeparatedActions::new(&input);
    assert_eq!(one(&mut cursor, &other), Err(ClipboardTextFault::ForeignSource));
}
