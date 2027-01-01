use super::*;

#[test]
fn actor_membership_waits_for_both_returns_and_the_current_document() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("🧪️native-range-membership.json")).unwrap();
    for row in contract["cases"].as_array().unwrap() {
        let field = |key: &str| row[key].as_bool().unwrap();
        assert_eq!(
            can_begin_membership(field("actorReturned"), field("checkoutReturned"), field("otherCheckout"), field("current")),
            field("admitted"), "{row}",
        );
    }
}

#[test]
fn revalidation_requires_the_exact_original_actor_identity() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("🧪️native-range-revalidation.json")).unwrap();
    let identity = |row: &serde_json::Value| NativeCurrentByteIdentity {
        generation: row["generation"].as_u64().unwrap(),
        incarnation: row["incarnation"].as_u64().unwrap(),
        revision: [row["revision"].as_u64().unwrap() as u8; 32],
    };
    for row in contract["cases"].as_array().unwrap() {
        let observed = identity(&row["observed"]);
        assert!(matches_original_identity(None, observed));
        assert_eq!(matches_original_identity(Some(identity(&row["original"])), observed), row["accepted"].as_bool().unwrap(), "{row}");
    }
}

#[test]
fn revalidation_requires_the_same_completed_exact_body() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("🧪️native-range-revalidation.json")).unwrap();
    for row in contract["bodyCases"].as_array().unwrap() {
        let field = |key: &str| row[key].as_bool().unwrap();
        assert_eq!(matches_completed_body(field("urlAndRange"), field("length"), field("identity")), field("accepted"), "{row}");
    }
}

#[test]
fn publication_candidate_requires_all_live_bindings_and_never_issues_a_permit() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("🧪️native-range-publication-candidate.json")).unwrap();
    for row in contract["cases"].as_array().unwrap() {
        let field = |key: &str| row[key].as_bool().unwrap();
        assert_eq!(
            can_form_publication_candidate(field("current"), field("live"), field("actorReturned"), field("checkoutReturned"), field("owner"), field("actorIdentity"), field("body")),
            field("candidate"), "{row}",
        );
        assert!(!field("permit"));
    }
}

#[test]
fn captured_shell_sources_implement_the_bounded_native_reader_contract() {
    fn accepts<T: semio_renderer_wgpu_native_archive::range_read_job::NativeRangeReadSources>() {}
    accepts::<ShellNativeRangeSources>();
}

#[test]
fn host_bound_body_requires_both_actual_source_checks() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("🧪️native-range-publication-candidate.json")).unwrap();
    for row in contract["hostCases"].as_array().unwrap() {
        assert_eq!(matches_host_lineage(row["lease"].as_bool().unwrap(), row["body"].as_bool().unwrap()), row["matches"].as_bool().unwrap(), "{row}");
    }
}

#[test]
fn one_shot_redemption_requires_authority_vacancy_and_funding() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("🧪️native-range-redemption.json")).unwrap();
    for row in contract["cases"].as_array().unwrap() {
        let field = |key: &str| row[key].as_bool().unwrap();
        assert_eq!(can_redeem(field("redeemed"), field("authorized"), field("empty"), field("funded")), field("move"), "{row}");
    }
}
