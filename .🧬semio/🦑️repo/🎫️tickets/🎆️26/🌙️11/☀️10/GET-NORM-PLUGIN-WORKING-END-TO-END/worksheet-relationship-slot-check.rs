const R_NS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const R_NS_STRICT: &str = "http://purl.oclc.org/ooxml/officeDocument/relationships";
const SML_NS_STRICT: &str = "http://purl.oclc.org/ooxml/spreadsheetml/main";
#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/worksheet-relationship-slot.rs"]
mod slot;
use slot::{WorksheetRelationshipAllocator as Allocator, WorksheetRelationshipDialect as Dialect};

#[test]
fn budgeted_identity() {
    let edges = [("rId01", "other"), ("rId1", "http://purl.oclc.org/ooxml/officeDocument/relationships/worksheet"), ("rId3", "http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet")];
    for grant in [1, 2, 7, 64, usize::MAX] {
        let mut cursor = Allocator::default();
        let mut words = vec![u64::MAX; Allocator::required_words(edges.len()).unwrap()];
        let result = loop {
            let (work, result) = cursor.advance(edges.len(), |i| edges.get(i).copied(), Dialect::Transitional, &mut words, grant).unwrap();
            assert!(work <= grant);
            if let Some(result) = result { break result; }
        };
        assert_eq!(result.ordinal, 2);
        assert_eq!(result.dialect, Dialect::Strict);
        assert_eq!(cursor.advance(edges.len(), |i| edges.get(i).copied(), Dialect::Transitional, &mut words, 0).unwrap().1, Some(result));
        assert_eq!(result.dialect.namespace(), R_NS_STRICT);
        assert_eq!(Dialect::from_workbook(SML_NS_STRICT), Dialect::Strict);
    }
}
