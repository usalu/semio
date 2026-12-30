use super::partition_native_reload;
use std::collections::BTreeSet;

fn set(s: &str) -> BTreeSet<String> { s.split(',').filter(|x| !x.is_empty()).map(str::to_owned).collect() }

#[test]
fn fixture() {
    for line in include_str!("cases.txt").lines() {
        let fields: Vec<_> = line.split('|').collect();
        let edges: Vec<(String, Vec<String>)> = fields[2].split(';').filter(|x| !x.is_empty()).map(|x| { let (a,b) = x.split_once('>').unwrap(); (a.to_owned(), vec![b.to_owned()]) }).collect();
        let actual = partition_native_reload(&set(fields[1]), &edges, &set(fields[3]));
        assert_eq!(actual, (set(fields[4]), set(fields[5])), "{}", fields[0]);
    }
}
