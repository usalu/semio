use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue;
use semio_s_artifact_stdio_xlsx_base_range_cache::{Admission, CacheError, CacheKind, Range, RangeCache};

fn fixture() -> Vec<(u32, u32, XlsxCellValue)> {
    include_str!("fixture.tsv").lines().map(|line| {
        let fields: Vec<_> = line.split('\t').collect();
        let value = match fields[2] {
            "number" => XlsxCellValue::Number(fields[3].parse().unwrap()),
            "empty" => XlsxCellValue::Empty,
            "string" => XlsxCellValue::InlineString(fields[3].to_owned()),
            "error" => XlsxCellValue::Error(fields[3].to_owned()),
            "boolean" => XlsxCellValue::Boolean(fields[3].parse().unwrap()),
            _ => panic!("unknown fixture value"),
        };
        (fields[0].parse().unwrap(), fields[1].parse().unwrap(), value)
    }).collect()
}

#[test]
fn retained_range_is_row_major_and_cancellable() {
    let rows = fixture();
    let values: Vec<_> = rows.iter().map(|(_, _, v)| v.clone()).collect();
    let range = Range { first_row: 2, first_col: 3, last_row: 3, last_col: 5 };
    let mut cache = RangeCache::new(range, Some(&values), CacheKind::Stored).unwrap();
    assert_eq!(cache.get(2, 3), None);
    assert_eq!(cache.advance(2, || false), Admission::Pending);
    assert_eq!(cache.progress(), (2, 6));
    assert_eq!(cache.advance(20, || true), Admission::Cancelled);
    assert_eq!(cache.progress(), (2, 6));
    assert_eq!(cache.advance(4, || false), Admission::Ready);
    for (row, col, value) in rows { assert_eq!(cache.get(row, col), Some(&value)); }
    assert_eq!(cache.get(1, 3), None);
    assert_eq!(cache.get(2, 6), None);
}

#[test]
fn array_cache_requires_complete_scalar_results() {
    let range = Range { first_row: 1, first_col: 0, last_row: 1, last_col: 1 };
    let mut absent = RangeCache::new(range, None, CacheKind::ArrayFormula).unwrap();
    assert_eq!(absent.advance(1, || false), Admission::Absent);
    let invalid = [XlsxCellValue::Number(0.0), XlsxCellValue::Empty];
    let mut cache = RangeCache::new(range, Some(&invalid), CacheKind::ArrayFormula).unwrap();
    assert_eq!(cache.advance(1, || false), Admission::Pending);
    assert_eq!(cache.advance(1, || false), Admission::Invalid(CacheError::InvalidArrayValue));
    assert!(matches!(RangeCache::new(range, Some(&invalid[..1]), CacheKind::ArrayFormula), Err(CacheError::WrongLength)));
    let valid = [XlsxCellValue::InlineString(String::new()), XlsxCellValue::Error("#N/A".into())];
    let mut cache = RangeCache::new(range, Some(&valid), CacheKind::ArrayFormula).unwrap();
    assert_eq!(cache.advance(2, || false), Admission::Ready);
    assert_eq!(cache.get(1, 0), Some(&valid[0]));
    assert_eq!(cache.get(1, 1), Some(&valid[1]));
    assert!(matches!(RangeCache::new(Range { first_row: 0, ..range }, None, CacheKind::Stored), Err(CacheError::InvalidRange)));
    assert!(matches!(RangeCache::new(Range { last_col: 16384, ..range }, None, CacheKind::Stored), Err(CacheError::InvalidRange)));
}
