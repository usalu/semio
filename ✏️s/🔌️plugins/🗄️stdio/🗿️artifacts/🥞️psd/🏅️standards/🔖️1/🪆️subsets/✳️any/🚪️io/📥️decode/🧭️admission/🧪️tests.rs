//! 🧪️ Borrowed PSD and PSB section admission law.
use super::*;

#[test]
fn neutral_sections_are_borrowed_and_truncations_refused_in_order() {
    for line in include_str!("../../🧪️tests/🧫️fixtures/section-admission.txt").lines() {
        let f: Vec<_> = line.split('|').collect();
        let bytes: Vec<_> = f[2].as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect();
        let mut admission = match PsdAdmission::new(&bytes, PsdLimits::default()) {
            Ok(value) => value, Err(_) => { assert_eq!(f[3], "header", "{}", f[0]); continue },
        };
        let mut spans = Vec::new(); let mut failure = None;
        for expected in ["colour", "resources", "layer", "composite"] {
            match admission.next_section() {
                Ok(Some(section)) => spans.push(section.bytes()),
                _ => { failure = Some(expected); break },
            }
        }
        assert_eq!(failure.unwrap_or("ok"), f[3], "{}", f[0]);
        if f[3] == "ok" {
            assert_eq!(spans, vec![b"ab".as_slice(), b"cde", b"fghi", b"xyz"], "{}", f[0]);
            for span in spans { let start = span.as_ptr() as usize; let base = bytes.as_ptr() as usize; assert!(start >= base && start + span.len() <= base + bytes.len()); }
            assert!(admission.next_section().unwrap().is_none());
        }
    }
}

#[test]
fn decoder_reports_resource_error_before_later_truncated_section() {
    let f: Vec<_> = include_str!("../../🧪️tests/🧫️fixtures/section-admission.txt").lines().find(|line| line.starts_with("layer-1|")).unwrap().split('|').collect();
    let bytes: Vec<_> = f[2].as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect();
    assert!(matches!(super::super::PsdDecoder::new(&bytes, PsdLimits::default()), Err(PsdError::Truncated("the image resources"))));
    let mut limits = PsdLimits::default(); limits.maximum_file_bytes = bytes.len() - 1;
    assert!(matches!(PsdAdmission::new(&bytes, limits), Err(PsdError::Limit { what: "file bytes", .. })));
}
