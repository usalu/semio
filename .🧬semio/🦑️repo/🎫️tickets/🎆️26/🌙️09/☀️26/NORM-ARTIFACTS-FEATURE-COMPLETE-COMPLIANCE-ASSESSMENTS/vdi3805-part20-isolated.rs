#[path = "../../../../../../../✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/📑️corrected-fields/🦀️.rs"]
mod corrected_fields;
#[test]
fn fixture() {
    for line in include_str!("../../../../../../../✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/🧫️fixtures/part20-corrected-fields.tsv").lines().skip(1) {
        let row: Vec<_> = line.split('\t').collect();
        let mut fields = vec![String::new(); row[3].parse().unwrap()];
        fields[0] = row[1].into(); fields[1] = "1".into();
        for edit in row[4].split(';').filter(|edit| !edit.is_empty()) {
            let (position, value) = edit.split_once('=').unwrap();
            fields[position.parse::<usize>().unwrap() - 1] = value.into();
        }
        let actual = corrected_fields::published_record_fields(20, row[1], &fields, row[2].parse().unwrap());
        let bad = match actual { None => "scope".into(), Some(result) if result.invalid.is_empty() => "-".into(), Some(result) => result.invalid.iter().map(usize::to_string).collect::<Vec<_>>().join(",") };
        assert_eq!(bad, row[5], "{}", row[0]);
    }
}
