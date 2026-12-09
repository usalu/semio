use semio_framework_value::retained_clone::RetainedCloneGrant;

fn fold_quote_grant(row: &serde_json::Value) -> RetainedCloneGrant {
    let axis = |name: &str| row[name].as_u64().unwrap() as usize;
    RetainedCloneGrant { maximum_items: axis("items"), maximum_copy_bytes: axis("copy"), maximum_capacity_bytes: axis("capacity"), maximum_release_bytes: axis("release"), maximum_depth: axis("depth") }
}

/// 🪙️ A fold quote above the issued turn grant is a typed terminal refusal naming its axis, never a silent wait that repeats forever.
#[test]
fn a_fold_quote_beyond_the_step_grant_is_unfundable_instead_of_waiting_forever() {
    use semio_os_store_document::persisted_document_hydration::{fold_quote_verdict, FoldQuoteVerdict};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../📜️history/💧️hydration/🧪️tests/🧫️fixtures/🪙️fold-quote/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let verdict = fold_quote_verdict(fold_quote_grant(&row["need"]), row["fuelNeed"].as_u64().unwrap(), row["stepItems"].as_u64().unwrap() as usize, fold_quote_grant(&row["remaining"]), row["fuel"].as_u64().unwrap(), fold_quote_grant(&row["ceiling"]), row["ceilingFuel"].as_u64().unwrap());
        let name = match verdict { FoldQuoteVerdict::Funded => "funded".to_string(), FoldQuoteVerdict::Wait => "wait".to_string(), FoldQuoteVerdict::Unfundable(axis) => format!("unfundable:{}", axis.name()) };
        assert_eq!(name, row["expect"].as_str().unwrap(), "{}", row["name"]);
        if let FoldQuoteVerdict::Unfundable(axis) = verdict { let error = axis.error(); assert_eq!(error.kind, semio_framework_value::ValueRefusalKind::OwnershipLimit); assert!(!error.message.is_empty()); }
    }
}
