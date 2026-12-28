use super::{character, JsonReadSource};
use std::cell::Cell;

struct Counted<'a> {
    bytes: &'a [u8],
    reads: Cell<usize>,
}

impl JsonReadSource for Counted<'_> {
    fn byte_len(&self) -> usize { self.bytes.len() }
    fn byte_at(&self, index: usize) -> Option<u8> {
        self.reads.set(self.reads.get() + 1);
        self.bytes.get(index).copied()
    }
}

#[test]
fn unicode_scalars_read_each_original_byte_once() {
    let inputs: Vec<String> = serde_json::from_str(include_str!("🧫️utf8.json")).unwrap();
    for input in &inputs {
        let source = Counted { bytes: input.as_bytes(), reads: Cell::new(0) };
        for (offset, expected) in input.char_indices() {
            assert_eq!(character(&source, offset).unwrap(), expected);
        }
        assert_eq!(source.reads.get(), input.len());
    }
    for invalid in [b"\x80".as_slice(), b"\xc0\xaf", b"\xe2\x82", b"\xed\xa0\x80", b"\xf4\x90\x80\x80"] {
        assert!(character(invalid, 0).is_err());
    }
}


#[test]
fn retained_byte_source_quotes_one_leaf_and_borrows_its_original_suffix() {
    use semio_framework_value_persistent::list::PagedList;
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️page-spans.json")).unwrap();
    let mut source = PagedList::<u8, 4096>::with_page_items(law["pageItems"].as_u64().unwrap() as usize);
    for byte in law["contents"].as_str().unwrap().bytes() {
        source.try_push(byte).unwrap();
    }
    for case in law["cases"].as_array().unwrap() {
        let offset = case["offset"].as_u64().unwrap() as usize;
        let quote = source.byte_span_work_demand(offset).unwrap();
        let span = source.byte_span_at(offset);
        if let Some(expected) = case["suffix"].as_str() {
            let quote = quote.unwrap();
            assert!(quote > 0);
            let actual = source.byte_span_source_step(offset, usize::MAX, quote);
            assert_eq!(u128::from(quote), actual.work);
            assert_eq!(span, Some(expected.as_bytes()));
            assert_eq!(span.unwrap().as_ptr(), source.get(offset).unwrap() as *const u8);
            assert_eq!(actual.result.unwrap(), span);
        } else {
            assert!(quote.is_none());
            assert!(span.is_none());
        }
    }
}
