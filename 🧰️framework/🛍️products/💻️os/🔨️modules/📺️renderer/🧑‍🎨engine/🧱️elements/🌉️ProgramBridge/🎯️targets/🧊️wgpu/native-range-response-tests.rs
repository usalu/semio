use super::*;

#[test]
fn resident_reservation_requires_every_exact_authority() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("native-range-response.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let field = |key: &str| row[key].as_bool().unwrap();
        assert_eq!(can_reserve(field("membership"), field("host"), field("body"), field("interval"), field("challenged")), field("reserve"));
    }
}

#[test]
fn paid_page_reservation_requires_live_authority_and_credit() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("native-range-page-reservation.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let field = |key: &str| row[key].as_bool().unwrap();
        assert_eq!(can_reserve_page(field("current"), field("funded"), field("cancelled")), field("enter"));
    }
}

#[test]
fn paid_copy_cursor_cannot_pass_the_verified_body() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("native-range-page-copy.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let n = |key: &str| row[key].as_u64().unwrap() as usize;
        assert_eq!(copied_end(n("offset"), n("copied"), n("total")), row["next"].as_u64().map(|n| n as usize));
    }
}

#[test]
fn transaction_copy_needs_original_source_and_open_owner() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("native-range-transaction.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let field = |key: &str| row[key].as_bool().unwrap();
        assert_eq!(can_advance_transaction(field("sameSource"), field("closing"), field("failed")), field("advance"));
    }
}

#[test]
fn reservation_adoption_requires_sealed_same_source_owner() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("native-range-page-adoption.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let field = |key: &str| row[key].as_bool().unwrap();
        assert_eq!(can_adopt_reservation(field("sameSource"), field("open"), field("sealed")), field("adopt"));
    }
}

#[test]
fn host_page_publication_requires_every_live_owner() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("native-range-page-publication.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let field = |key: &str| row[key].as_bool().unwrap();
        assert_eq!(can_publish_host_page(field("sameSource"), field("current"), field("sealed"), field("reserved"), field("open")), field("publish"));
    }
}

#[test]
fn single_page_checkpoint_requires_exact_live_owned_page() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("native-range-page-checkpoint.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let field = |key: &str| row[key].as_bool().unwrap();
        assert_eq!(can_checkpoint_single(field("live"), field("sameBody"), field("firstPage"), field("exactLength"), field("solePage")), field("accept"));
    }
}

#[test]
fn exact_page_geometry_rejects_empty_or_out_of_range_extents() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("native-range-page-geometry.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let n = |key: &str| row[key].as_u64().unwrap() as usize;
        assert_eq!(page_extent_end(n("offset"), n("length"), n("total")), row["end"].as_u64().map(|n| n as usize));
    }
}
