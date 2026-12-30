#[derive(Debug)]
pub enum PdfToUnicodeMapping { Char { code: u32, text: String }, Range { low: u32, high: u32, text: String } }
pub struct PdfToUnicode { pub mappings: Vec<PdfToUnicodeMapping> }
mod stage { use super::*; include!("cmap_lookup_stage.rs"); }
use stage::*;
#[test]
fn lookup() {
 let map = PdfToUnicode { mappings: vec![PdfToUnicodeMapping::Range { low: 2, high: 4, text: "xyA".into() }, PdfToUnicodeMapping::Char { code: 3, text: "Z".into() }] };
 let mut cursor = UnicodeLookup::new(&map, 3);
 assert_eq!(cursor.step(false, false), UnicodeLookupStep::Pending);
 assert_eq!(cursor.step(true, true), UnicodeLookupStep::Pending);
 let hit = UnicodeLookupStep::Complete(Some(UnicodeFragment::Shifted { source: "xyA", prefix_end: 2, suffix: 'B' }));
 assert_eq!(cursor.step(true, false), hit);
 assert_eq!(cursor.step(false, true), hit);
 let mut missing = UnicodeLookup::new(&map, 5);
 assert_eq!(missing.step(true, false), UnicodeLookupStep::Pending);
 assert_eq!(missing.step(true, false), UnicodeLookupStep::Pending);
 assert_eq!(missing.step(true, false), UnicodeLookupStep::Complete(None));
}
