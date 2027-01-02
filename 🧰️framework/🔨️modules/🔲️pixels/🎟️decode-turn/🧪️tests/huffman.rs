//! 🧪️ Canonical code construction stays within its quoted table writes and work.
use super::*;

#[test]
fn code_construction_respects_its_paid_bounds() {
    for row in include_str!("huffman.csv").lines().skip(1) {
        let mut fields = row.split(',');
        let lengths = fields.next().unwrap().split_whitespace().map(|value| value.parse::<u8>().unwrap()).collect::<Vec<_>>();
        let accepted = fields.next().unwrap().parse::<bool>().unwrap();
        let population = fields.next().unwrap().parse::<usize>().unwrap();
        let mut lookup = [u16::MAX; LOOKUP_LENGTH + 2];
        let mut symbols = vec![u16::MAX; lengths.len() + 2];
        let result = Code::build(&lengths, &mut symbols, 1, &mut lookup, 1);
        assert_eq!(result.is_ok(), accepted, "{row}");
        assert_eq!((symbols[0], symbols[lengths.len() + 1]), (u16::MAX, u16::MAX), "{row}");
        assert_eq!((lookup[0], lookup[LOOKUP_LENGTH + 1]), (u16::MAX, u16::MAX), "{row}");
        if accepted {
            assert_eq!(lookup[1..=LOOKUP_LENGTH].iter().filter(|entry| **entry != 0).count(), population, "{row}");
            let symbols_written = symbols[1..=lengths.len()].iter().filter(|entry| **entry != u16::MAX).count();
            assert!(Code::build_copy_demand(lengths.len()) >= (symbols_written + LOOKUP_LENGTH + population) * size_of::<u16>() + size_of::<Code>(), "{row}");
            assert!(Code::build_work_demand(lengths.len()) >= (lengths.len() * 2 + MAX_CODE_BITS * 2 + LOOKUP_LENGTH + population) as u64, "{row}");
        }
    }
    assert_eq!(Code::build_copy_demand(usize::MAX), usize::MAX);
    assert_eq!(Code::build_work_demand(usize::MAX), (usize::MAX as u64).saturating_mul(2).saturating_add((LOOKUP_LENGTH * 2 + MAX_CODE_BITS * 2) as u64));
}
