#[cfg(test)]
mod tests {
    use value::{DslValue, ToValue};

    #[test]
    fn energy_owner_retains_all_canonical_epw_fields() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌦️epw/🏅️standards/🔖️energyplus/🪆️subsets/✳️any/🚪️io/🧪️tests/🔬️unit/🧫️fixtures/semantic-retention.json")).unwrap();
        let headers = fixture["headers"].as_array().unwrap();
        let records = fixture["records"].as_array().unwrap();
        assert_eq!(headers.len(), 8);
        let mut lines: Vec<String> = headers.iter().map(|line| line.as_str().unwrap().to_owned()).collect();
        for record in records {
            let fields = record.as_array().unwrap();
            assert_eq!(fields.len(), 35);
            lines.push(fields.iter().map(|field| field.as_str().unwrap()).collect::<Vec<_>>().join(","));
        }
        let epw = format!("{}\r\n", lines.join("\r\n"));
        let mut document = energy::EnergyModelSnapshot::document_value(&model::Model::default());
        let DslValue::Object(fields) = &mut document else { panic!("Energy document must be an object") };
        fields.push(("weatherSource".into(), DslValue::String(epw.clone())));
        let owner = energy::EnergyModelSnapshot::from_document(document).expect("Energy owner must accept the complete canonical EPW source");
        let projected = owner.to_value();
        assert_eq!(projected.get("weatherSource"), Some(&DslValue::String(epw)));
        owner.retire().unwrap();
    }
}
