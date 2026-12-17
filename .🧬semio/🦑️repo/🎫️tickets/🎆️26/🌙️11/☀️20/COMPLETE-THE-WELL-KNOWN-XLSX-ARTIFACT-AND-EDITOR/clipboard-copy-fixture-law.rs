use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

struct ObservedAllocator;
static BYTES: AtomicUsize = AtomicUsize::new(0);
#[global_allocator]
static ALLOCATOR: ObservedAllocator = ObservedAllocator;

unsafe impl GlobalAlloc for ObservedAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) }
    }
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        BYTES.fetch_add(size, Ordering::Relaxed);
        unsafe { System.realloc(pointer, layout, size) }
    }
}

fn measured<T>(run: impl FnOnce() -> T) -> (T, usize) {
    let before = BYTES.load(Ordering::Relaxed);
    let result = run();
    (result, BYTES.load(Ordering::Relaxed) - before)
}

fn ids(numbers: [u32; 4]) -> Vec<String> {
    numbers.into_iter().map(|number| number.to_string()).collect()
}

fn compare<T: std::fmt::Debug>(old: T, new: T) {
    assert_eq!(format!("{old:?}"), format!("{new:?}"));
}

fn main() {
    let sheet = XlsxSnapshot {
        name: r#"Čopy · "表""#.into(),
        shared_strings: vec!["共有\t\"shared\"".into()],
        groups: vec![Group { first_row: 2, first_col: 1, last_row: 3, last_col: 2 }],
        cells: [
            XlsxCellValue::Formula { expr: "ROW(A1:B2)".into(), cached: Some(Box::new(XlsxCellValue::Number(12.5))) },
            XlsxCellValue::Number(-0.0),
            XlsxCellValue::SharedString(0),
            XlsxCellValue::InlineString("a\r\n\t\"🙂".into()),
            XlsxCellValue::Error("#REF!".into()),
            XlsxCellValue::Boolean(true),
        ].into_iter().enumerate().map(|(i,value)| Entry { row: 2 + i as u32 / 3, col: 1 + i as u32 % 3, value }).collect(),
    };
    for range in [[2, 1, 3, 3], [2, 1, 2, 1], [6, 6, 6, 6]] {
        let selection = ids(range);
        for locale in [None, Some(Locale::En), Some(Locale::De)] {
            compare(local_before::copy(&sheet, &selection, "app", locale), local_after::copy(&sheet, &selection, "app", locale));
        }
        compare(peer_before::copy(&sheet, &selection, "app"), peer_after::copy(&sheet, &selection, "app"));
    }
    let dense = XlsxSnapshot {
        name: "Numbers".into(),
        shared_strings: Vec::new(), groups: Vec::new(),
        cells: (0..16_384).map(|i| Entry { row: 1 + i / 128, col: i % 128, value: XlsxCellValue::Number(f64::from(i) / 3.0) }).collect(),
    };
    let selection = ids([1, 0, 128, 127]);
    let (old, old_bytes) = measured(|| local_before::copy(&dense, &selection, "app", Some(Locale::En)));
    let (new, new_bytes) = measured(|| local_after::copy(&dense, &selection, "app", Some(Locale::En)));
    compare(old, new);
    assert!(new_bytes < old_bytes);
    let large = XlsxSnapshot {
        name: "Large".into(), shared_strings: Vec::new(), groups: Vec::new(),
        cells: vec![Entry { row: 1, col: 0, value: XlsxCellValue::Formula {
            expr: "x".repeat(CLIPBOARD_TEXT_MAX_BYTES + 1), cached: None,
        }}],
    };
    let selection = ids([1, 0, 1, 0]);
    let (old_error, old_limit_bytes) = measured(|| local_before::copy(&large, &selection, "app", None));
    let (new_error, new_limit_bytes) = measured(|| local_after::copy(&large, &selection, "app", None));
    assert!(old_error.is_err() && new_error.is_err());
    compare(old_error, new_error);
    assert!(new_limit_bytes < old_limit_bytes);
    println!("{{\"dense_before\":{old_bytes},\"dense_after\":{new_bytes},\"oversized_before\":{old_limit_bytes},\"oversized_after\":{new_limit_bytes}}}");
}
