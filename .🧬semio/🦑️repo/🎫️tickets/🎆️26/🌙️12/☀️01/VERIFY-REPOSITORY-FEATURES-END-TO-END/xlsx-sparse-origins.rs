//! 🌿️ Standalone sparse child-origin remapping candidate, exercised against the neutral oracle.

#[derive(Debug, PartialEq, Eq)]
enum Origin { Original(usize), Added(usize) }

struct SparseOrigins<'a> { base: usize, final_len: usize, removed: &'a [usize], added: &'a [usize] }

impl<'a> SparseOrigins<'a> {
    fn new(base: usize, removed: &'a [usize], added: &'a [usize]) -> Result<Self, &'static str> {
        if removed.windows(2).any(|pair| pair[0] >= pair[1]) || removed.last().is_some_and(|index| *index >= base) { return Err("invalid removed indices"); }
        let final_len = base.checked_sub(removed.len()).and_then(|length| length.checked_add(added.len())).ok_or("invalid final length")?;
        if added.windows(2).any(|pair| pair[0] >= pair[1]) || added.last().is_some_and(|index| *index >= final_len) { return Err("invalid added indices"); }
        Ok(Self { base, final_len, removed, added })
    }

    fn final_to_origin(&self, index: usize) -> Option<Origin> {
        if index >= self.final_len { return None; }
        match self.added.binary_search(&index) {
            Ok(ordinal) => Some(Origin::Added(ordinal)),
            Err(before) => {
                let rank = index - before;
                Some(Origin::Original(rank + edits_before_survivor(self.removed, rank)))
            },
        }
    }

    fn original_to_final(&self, index: usize) -> Option<usize> {
        if index >= self.base { return None; }
        let before = match self.removed.binary_search(&index) { Ok(_) => return None, Err(before) => before };
        let rank = index - before;
        Some(rank + edits_before_survivor(self.added, rank))
    }
}

fn edits_before_survivor(indices: &[usize], rank: usize) -> usize {
    let mut low = 0;
    let mut high = indices.len();
    while low < high {
        let middle = low + (high - low) / 2;
        if indices[middle] - middle <= rank {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    low
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(value: &str) -> Vec<usize> { if value == "-" { vec![] } else { value.split(',').map(|value| value.parse().unwrap()).collect() } }
    fn origin(value: &str) -> Origin { let (kind, index) = value.split_at(1); match kind { "o" => Origin::Original(index.parse().unwrap()), "a" => Origin::Added(index.parse().unwrap()), _ => panic!("invalid oracle origin") } }
    fn position(value: &str) -> Option<usize> { if value == "x" { None } else { Some(value.parse().unwrap()) } }

    #[test]
    fn matches_independent_neutral_and_exhaustive_oracle() {
        let records = include_str!("🗑️generated/origin-oracle.tsv");
        for (line, record) in records.lines().enumerate() {
            let fields: Vec<_> = record.split('\t').collect();
            let base = fields[1].parse().unwrap();
            let removed = numbers(fields[2]);
            let added = numbers(fields[3]);
            let candidate = SparseOrigins::new(base, &removed, &added);
            if fields[0] == "I" { assert!(candidate.is_err(), "record {}", line + 1); continue; }
            let candidate = candidate.unwrap();
            match fields[0] {
                "V" => {
                    let expected: Vec<_> = if fields[4] == "-" { vec![] } else { fields[4].split(',').map(origin).collect() };
                    let positions: Vec<_> = if fields[5] == "-" { vec![] } else { fields[5].split(',').map(position).collect() };
                    assert_eq!(candidate.final_len, expected.len(), "record {}", line + 1);
                    for (index, expected) in expected.iter().enumerate() { assert_eq!(candidate.final_to_origin(index).as_ref(), Some(expected), "record {}", line + 1); }
                    for (index, expected) in positions.iter().enumerate() { assert_eq!(candidate.original_to_final(index), *expected, "record {}", line + 1); }
                    assert_eq!(candidate.final_to_origin(candidate.final_len), None);
                    assert_eq!(candidate.original_to_final(candidate.base), None);
                },
                "F" => assert_eq!(candidate.final_to_origin(fields[4].parse().unwrap()), Some(origin(fields[5])), "record {}", line + 1),
                "O" => assert_eq!(candidate.original_to_final(fields[4].parse().unwrap()), position(fields[5]), "record {}", line + 1),
                _ => panic!("invalid oracle record"),
            }
        }
        assert!(SparseOrigins::new(usize::MAX, &[], &[0]).is_err());
    }

    #[test]
    fn remaps_at_platform_maximum_length() {
        let end = usize::MAX;
        let removed = [0, end - 2];
        let added = [0, end - 1];
        let candidate = SparseOrigins::new(end, &removed, &added).unwrap();
        assert_eq!(candidate.final_to_origin(1), Some(Origin::Original(1)));
        assert_eq!(candidate.final_to_origin(end - 2), Some(Origin::Original(end - 1)));
        assert_eq!(candidate.final_to_origin(end - 1), Some(Origin::Added(1)));
        assert_eq!(candidate.original_to_final(end - 1), Some(end - 2));
    }
}
