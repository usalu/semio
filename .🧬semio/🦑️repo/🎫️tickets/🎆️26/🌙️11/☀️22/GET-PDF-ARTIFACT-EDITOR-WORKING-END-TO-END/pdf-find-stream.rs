//! 🔍 Streaming PDF text matcher with complete source-scalar boundaries.

fn folded_scalar(character: char, match_case: bool) -> impl Iterator<Item = char> {
    let exact = match_case.then_some(character);
    let lower = (!match_case).then(|| character.to_lowercase());
    exact.into_iter().chain(lower.into_iter().flatten())
}

pub struct FindPattern {
    needle: Vec<char>,
    prefix: Vec<usize>,
    match_case: bool,
}

impl FindPattern {
    /// 📐 Compiles the folded query and its longest matching prefixes.
    pub fn new(query: &str, match_case: bool) -> Option<Self> {
        let needle: Vec<_> = query.chars().flat_map(|character| folded_scalar(character, match_case)).collect();
        if needle.is_empty() { return None; }
        let mut prefix = vec![0; needle.len()];
        let mut matched = 0;
        for at in 1..needle.len() {
            while matched > 0 && needle[at] != needle[matched] {
                matched = prefix[matched - 1];
            }
            if needle[at] == needle[matched] { matched += 1; }
            prefix[at] = matched;
        }
        Some(Self { needle, prefix, match_case })
    }

    /// 🎯 Visits overlapping matches in folded-character order while retaining only query-sized state.
    pub fn visit(&self, text: &str, mut hit: impl FnMut(usize)) {
        let length = self.needle.len();
        let mut starts = vec![false; length];
        let (mut matched, mut offset) = (0, 0);
        for scalar in text.chars() {
            let mut expansion = folded_scalar(scalar, self.match_case).peekable();
            let mut first = true;
            while let Some(character) = expansion.next() {
                starts[offset % length] = first;
                first = false;
                while matched > 0 && character != self.needle[matched] {
                    matched = self.prefix[matched - 1];
                }
                if character == self.needle[matched] { matched += 1; }
                offset += 1;
                if matched == length {
                    let start = offset - length;
                    if starts[start % length] && expansion.peek().is_none() { hit(start); }
                    matched = self.prefix[matched - 1];
                }
            }
        }
    }
}

#[test]
fn overlapping_and_expanding_matches_keep_folded_offsets() {
    for (text, query, expected) in [
        ("aaaa", "aa", &[0, 1, 2][..]),
        ("Aİiİ", "i", &[3][..]),
        ("Aİiİ", "i̇", &[1, 4][..]),
        ("Aİiİ", "̇i", &[][..]),
        ("aaaaab", "aaaab", &[1][..]),
    ] {
        let mut hits = Vec::new();
        FindPattern::new(query, false).unwrap().visit(text, |offset| hits.push(offset));
        assert_eq!(hits, expected);
    }
}
