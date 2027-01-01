use super::*;

#[test]
fn explicit_price_presence_round_trips_and_proves_only_identical_nonempty_basis() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!("cases.json")).unwrap();
 let mut values=Vec::new();for row in fixture["cases"].as_array().unwrap(){let rates=std::array::from_fn(|i|row["rates"][i].as_f64());let basis=CostBasis::new(row["currency"].as_str().unwrap(),rates).unwrap();assert_eq!(basis.to_text(),row["text"].as_str().unwrap());assert_eq!(CostBasis::from_text(&basis.to_text()),Some(basis.clone()));values.push(basis)}
 assert!(values[0].compatible(&values[0]));assert!(!values[0].compatible(&values[1]));assert!(!values[2].compatible(&values[2]));
 let free=CostBasis::new("CHF",[Some(0.0),None,None,None,None,None,None,None]).unwrap();let absent=CostBasis::new("CHF",[None;8]).unwrap();assert!(!free.compatible(&absent));assert!(free.rate_is_present(0));assert!(!absent.rate_is_present(0));assert_eq!(CostBasis::from_text(&free.to_text()),Some(free));assert!(CostBasis::new("12345678901234567",[None;8]).is_none());
 for invalid in ["xyz/0,-,-,-,-,-,-,-","434846/NaN,-,-,-,-,-,-,-","434846/-1,-,-,-,-,-,-,-","434846/0,-","+1/0,-,-,-,-,-,-,-","434846/0,-,-,-,-,-,-,-,-"] {assert!(CostBasis::from_text(invalid).is_none());}
}
