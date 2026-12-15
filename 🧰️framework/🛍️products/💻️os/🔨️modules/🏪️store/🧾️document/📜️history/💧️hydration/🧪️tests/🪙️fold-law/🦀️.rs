//! 🪙️ Language-agnostic fold quote laws: the fixtures beside this target are validated by an independent TypeScript oracle (Ajv schema plus a reimplemented reducer).
use semio_framework_value::retained_clone::RetainedCloneGrant;

fn fold_quote_grant(row: &serde_json::Value) -> RetainedCloneGrant {
    let axis = |name: &str| row[name].as_u64().unwrap() as usize;
    RetainedCloneGrant { maximum_items: axis("items"), maximum_copy_bytes: axis("copy"), maximum_capacity_bytes: axis("capacity"), maximum_release_bytes: axis("release"), maximum_depth: axis("depth") }
}

/// 🪙️ A fold quote above the issued turn grant is a typed terminal refusal naming its axis, never a silent wait that repeats forever.
#[test]
fn a_fold_quote_beyond_the_step_grant_is_unfundable_instead_of_waiting_forever() {
    use semio_os_store_document::persisted_document_hydration::{fold_quote_verdict, FoldQuoteVerdict};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪙️fold-quote/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let verdict = fold_quote_verdict(fold_quote_grant(&row["need"]), row["fuelNeed"].as_u64().unwrap(), row["stepItems"].as_u64().unwrap() as usize, fold_quote_grant(&row["remaining"]), row["fuel"].as_u64().unwrap(), fold_quote_grant(&row["ceiling"]), row["ceilingFuel"].as_u64().unwrap());
        let name = match verdict { FoldQuoteVerdict::Funded => "funded".to_string(), FoldQuoteVerdict::Wait => "wait".to_string(), FoldQuoteVerdict::Unfundable(axis) => format!("unfundable:{}", axis.name()) };
        assert_eq!(name, row["expect"].as_str().unwrap(), "{}", row["name"]);
        if let FoldQuoteVerdict::Unfundable(axis) = verdict { let error = axis.error(); assert_eq!(error.kind, semio_framework_value::ValueRefusalKind::OwnershipLimit); assert!(!error.message.is_empty()); }
    }
}


/// 🚧️ A funded fold quote that its original receiving scope keeps declining is refused with a typed error after the limit instead of being retried while it burns the item loan.
#[test]
fn a_funded_fold_quote_declined_by_its_scope_is_refused_after_the_limit_instead_of_retried_forever() {
    use semio_os_store_document::persisted_document_hydration::{fold_decline_step, fold_declined_error, FOLD_DECLINE_LIMIT};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🚧️fold-decline/🔣️.json")).unwrap();
    assert_eq!(u64::from(FOLD_DECLINE_LIMIT), fixture["limit"].as_u64().unwrap());
    for row in fixture["cases"].as_array().unwrap() {
        let (mut declined, mut refused_at) = (0u8, None);
        for (turn, admitted) in row["turns"].as_array().unwrap().iter().enumerate() {
            let (next, refused) = fold_decline_step(declined, admitted.as_bool().unwrap());
            declined = next;
            if refused && refused_at.is_none() { refused_at = Some(turn as u64); }
        }
        assert_eq!(refused_at, row["refusedAt"].as_u64(), "{}", row["name"]);
    }
    let error = fold_declined_error();
    assert_eq!(error.kind, semio_framework_value::ValueRefusalKind::OwnershipLimit);
    assert!(!error.message.is_empty());
}

/// 📈️ Steps of the open-ended phases (fold turns, envelope admission) move the reported progress and keep `total` above `completed` while admitting, so a load that is admitting is never mistaken for a stalled one.
#[test]
fn open_phase_steps_move_the_reported_progress_and_never_read_as_finished() {
    use semio_os_store_document::persisted_document_hydration::hydration_progress;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📈️hydration-progress/🔣️.json")).unwrap();
    let axis = |row: &serde_json::Value, name: &str| row[name].as_u64().unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let got = hydration_progress(axis(row, "highWater"), axis(row, "fold"), axis(row, "record"), axis(row, "steps"), axis(row, "history"), row["openEnded"].as_bool().unwrap());
        assert_eq!(got, (axis(row, "completed"), axis(row, "total")), "{}", row["name"]);
    }
    for row in fixture["ran"].as_array().unwrap() {
        let ran = semio_os_store_document::persisted_document_hydration::hydration_step_ran(axis(row, "itemsBefore") as usize, axis(row, "itemsAfter") as usize, axis(row, "fuelBefore"), axis(row, "fuelAfter"));
        assert_eq!(ran, row["ran"].as_bool().unwrap(), "{}", row["name"]);
    }
    use semio_os_store_document::persisted_document_hydration::HYDRATION_STEP_MAXIMUM_ITEMS;
    assert_eq!(HYDRATION_STEP_MAXIMUM_ITEMS as u64, fixture["maximumItems"].as_u64().unwrap());
    let (first, _) = hydration_progress(0, 1, 0, 0, 1, true);
    let (second, total) = hydration_progress(first, 1, 0, 1, 1, true);
    assert!(second > first && total > second);
}

