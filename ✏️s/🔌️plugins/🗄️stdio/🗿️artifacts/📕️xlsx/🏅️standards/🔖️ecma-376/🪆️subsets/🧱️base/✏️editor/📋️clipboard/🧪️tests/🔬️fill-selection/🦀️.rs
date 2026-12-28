use super::{fill_selection, FillDirection};

#[test]
fn fill_selection_uses_only_one_complete_rectangle() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/fill-selection.json")).unwrap();
    for case in fixture.as_array().unwrap() {
        let cells = case["cells"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_string()).collect::<Vec<_>>();
        let direction = if case["direction"] == "right" { FillDirection::Right } else { FillDirection::Down };
        let result = fill_selection(&cells, direction);
        if case["refused"] == true { assert!(result.is_err(), "{case}"); continue; }
        let selection = result.unwrap();
        if case["empty"] == true { assert!(selection.is_none(), "{case}"); continue; }
        let selection = selection.unwrap();
        let expected = |key| case[key].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u32).collect::<Vec<_>>();
        assert_eq!(selection.sheet(&cells), case["sheet"].as_str(), "{case}");
        let (_, source, destination) = selection.bounds();
        assert_eq!(source.to_vec(), expected("source"), "{case}");
        assert_eq!(destination.to_vec(), expected("destination"), "{case}");
    }
}
