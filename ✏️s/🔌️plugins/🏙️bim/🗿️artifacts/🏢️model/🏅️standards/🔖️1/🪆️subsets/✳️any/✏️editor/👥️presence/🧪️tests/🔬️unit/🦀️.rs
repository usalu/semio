use crate::editor::bim::presence::*;
use protocol::os_spr::protocol_laws::{assert_mutation_inverse_sum_law};
use protocol::{ColdMutation, Mutation, OpBinary, OpText};
use store::{snapshot::ArtifactDsl, snapshot::ArtifactPack};

fn busy() -> BimPresence {
    BimPresence { engagement_input: "Kitchen".into(), storey: "st-first".into(), owned_worksets: vec!["architecture".into()], camera: store::Viewport2d { x: 4.0, y: 3.0, zoom: 2.0 } }
}

#[semio_framework_async_macros::async_test]
async fn the_mutation_changes_only_the_fields_that_differ() {
    let base = BimPresence::default();
    let outcome = BimPresenceMutation::MovedToStorey { storey: "st-ground".into() }.diff(&base);
    assert_eq!(outcome.diff().storey.as_deref(), Some("st-ground"));
    assert!(outcome.diff().engagement_input.is_none() && outcome.diff().camera.is_none());
}

#[semio_framework_async_macros::async_test]
async fn the_inverse_sums_to_the_negative_diff() {
    assert_mutation_inverse_sum_law(&BimPresenceMutation::LookedThrough { camera: store::Viewport2d { x: 0.0, y: 0.0, zoom: 1.0 } }, &busy()).await;
    assert_mutation_inverse_sum_law(&BimPresenceMutation::MovedToStorey { storey: "st-ground".into() }, &busy()).await;
}

#[semio_framework_async_macros::async_test]
async fn presence_round_trips_through_text_and_binary() {
    let presence = busy();
    assert_eq!(BimPresence::parse_dsl(&presence.print_dsl()).expect("text"), presence);
    let pack = presence.encode_pack();
    assert_eq!(BimPresence::decode_pack(&pack).expect("pack"), presence);
    assert_eq!(BimPresence::decode_pack(&[]).expect("empty is the default"), BimPresence::default());
    for mutation in [BimPresenceMutation::Typed { engagement_input: "3, 4".into() }, BimPresenceMutation::LookedThrough { camera: presence.camera }, BimPresenceMutation::MovedToStorey { storey: "st-ground".into() }, BimPresenceMutation::ClaimedWorkset { workset: "structure".into(), claimed: true }] {
        assert_eq!(BimPresenceMutation::parse_op(&mutation.print_op()).expect("op text"), mutation);
        assert_eq!(BimPresenceMutation::decode_op(&mutation.encode_op().expect("encode")).expect("op binary"), mutation);
    }
}

fn applied(base: &BimPresence, mutations: &[BimPresenceMutation]) -> BimPresence {
    mutations.iter().fold(base.clone(), |presence, mutation| protocol::apply_diff_cold(mutation.diff(&presence).diff(), &presence).expect("applies"))
}

#[semio_framework_async_macros::async_test]
async fn typed_text_and_camera_survive_each_other_in_every_order() {
    let camera = |x: f64| BimPresenceMutation::LookedThrough { camera: store::Viewport2d { x, y: 0.0, zoom: 1.0 } };
    let typed = |line: &str| BimPresenceMutation::Typed { engagement_input: line.into() };
    let expected = BimPresence { engagement_input: "3, 4".into(), camera: store::Viewport2d { x: 2.0, y: 0.0, zoom: 1.0 }, ..busy() };
    for order in [[typed("3"), typed("3, 4"), camera(1.0), camera(2.0)], [camera(1.0), camera(2.0), typed("3"), typed("3, 4")], [typed("3"), camera(1.0), typed("3, 4"), camera(2.0)], [camera(1.0), typed("3"), camera(2.0), typed("3, 4")]] {
        let presence = applied(&busy(), &order);
        assert_eq!(presence, expected);
        assert_eq!(BimPresence::decode_pack(&presence.encode_pack()).expect("a peer reads the same presence"), expected);
    }
}

#[semio_framework_async_macros::async_test]
async fn claims_of_different_worksets_keep_each_other() {
    let claim = |workset: &str, claimed: bool| BimPresenceMutation::ClaimedWorkset { workset: workset.into(), claimed };
    let both = vec!["architecture".to_string(), "services".to_string(), "structure".to_string()];
    assert_eq!(applied(&busy(), &[claim("structure", true), claim("services", true)]).owned_worksets, both);
    assert_eq!(applied(&busy(), &[claim("services", true), claim("structure", true)]).owned_worksets, both);
    assert_ne!(claim("structure", true).overtaking_key(), claim("services", true).overtaking_key(), "neither claim overtakes the other");
    assert_eq!(claim("structure", true).overtaking_key(), claim("structure", false).overtaking_key(), "the later of claim and release wins");
    assert_eq!(applied(&busy(), &[claim("structure", true), claim("structure", false)]).owned_worksets, busy().owned_worksets);
    assert_eq!(applied(&busy(), &[claim("structure", false), claim("structure", true)]).owned_worksets, vec!["architecture".to_string(), "structure".to_string()]);
    assert_mutation_inverse_sum_law(&claim("architecture", false), &busy()).await;
}
