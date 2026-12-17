use super::*;

#[test]
fn claimed_completion_transition_matches_neutral_vectors() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("claimed-completion.json")).unwrap();
    for row in rows {
        let actual = claimed_completion_decision(row["opted"].as_bool().unwrap(), row["published"].as_bool().unwrap(), row["ordinaryComplete"].as_bool().unwrap());
        assert_eq!(actual, row["decision"].as_str().unwrap());
    }
}
