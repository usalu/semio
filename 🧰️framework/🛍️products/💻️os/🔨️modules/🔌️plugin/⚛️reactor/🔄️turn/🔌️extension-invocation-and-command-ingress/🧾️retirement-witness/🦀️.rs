//! 🧾️ Exact ingress retirement identity and its internal close observation.

pub struct RetirementWitness<K, C> {
    key: K,
    cursor: C,
    closed: bool,
}

impl<K: PartialEq, C: PartialEq> RetirementWitness<K, C> {
    pub fn new(key: K, cursor: C) -> Self { Self { key, cursor, closed: false } }
    pub fn matches(&self, key: &K, cursor: &C) -> bool { self.key == *key && self.cursor == *cursor }
    pub fn observe_closed(&mut self, empty: bool) { if empty { self.closed = true; } }
    pub fn closed(&self) -> bool { self.closed }
}

#[cfg(test)]
mod tests {
    use super::RetirementWitness;
    #[test]
    fn identity_and_close_follow_neutral_vectors() {
        for line in include_str!("../🧾️retirement-vectors.tsv").lines() {
            let fields: Vec<_> = line.split('\t').collect();
            let n = |index: usize| fields[index].parse::<u64>().unwrap();
            let mut witness = RetirementWitness::new(n(1), n(2));
            let matches = witness.matches(&n(3), &n(4));
            if matches && n(8) == 0 { witness.observe_closed(n(5) == 1); }
            assert_eq!(matches, n(6) == 1, "{}", fields[0]);
            assert_eq!(witness.closed(), n(7) == 1, "{}", fields[0]);
        }
    }
}
