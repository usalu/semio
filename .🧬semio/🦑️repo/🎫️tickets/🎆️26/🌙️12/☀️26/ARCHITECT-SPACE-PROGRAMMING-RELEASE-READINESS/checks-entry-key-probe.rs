use std::collections::BTreeMap;

fn window_section<T>(values: &[T], render: impl FnMut(&T)) {
    values.iter().for_each(render);
}

fn main() {
    let findings = BTreeMap::from([("space-1", vec![0])]);
    let places = BTreeMap::from([("space-1", ("elements", "Reception"))]);
    let entries: Vec<_> = findings.iter().collect();
    window_section(&entries, |(key, indices)| {
        let id: &str = key;
        assert_eq!(places.get(id), Some(&("elements", "Reception")));
        assert_eq!(indices.as_slice(), [0]);
    });
}
