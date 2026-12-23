//! 🧪️ The per-pane config: it round-trips through its own envelope, every operation has a real
//! inverse, and the armed-tile fallback never names a tile the document does not declare.

use crate::editor::wfc3d::config::*;
use protocol::{ColdMutation, Mutation};

#[test]
fn the_config_round_trips_through_its_own_text_and_pack_envelopes() {
    let config = Wfc3dConfig { camera_x: 1.5, camera_y: -2.0, camera_zoom: 3.0, active_tile_id: "room".into(), orbit_target_x: 1.0, orbit_target_y: 2.0, orbit_target_z: 3.0, orbit_yaw: 0.5, orbit_pitch: 0.25, orbit_distance: 8.0, view_mode: "isolate".into(), neighbour_depth: 3 };
    let text = <Wfc3dConfig as pack::snapshot::ArtifactDsl>::print_dsl(&config);
    assert_eq!(<Wfc3dConfig as pack::snapshot::ArtifactDsl>::parse_dsl(&text).expect("config text parses"), config);
    let bytes = <Wfc3dConfig as pack::snapshot::ArtifactPack>::encode_pack(&config);
    assert_eq!(<Wfc3dConfig as pack::snapshot::ArtifactPack>::decode_pack(&bytes).expect("config pack decodes"), config);
}

#[test]
fn the_default_pane_looks_through_an_unzoomed_camera_with_nothing_armed() {
    let config = Wfc3dConfig::default();
    assert_eq!((config.camera_x, config.camera_y, config.camera_zoom), (0.0, 0.0, 1.0));
    assert!(config.active_tile_id.is_empty());
    assert_eq!(config.orbit_distance, 0.0, "no orbit is authored until the pane is orbited");
}

/// ↩️ Every config operation is VCS'd like document content, so each one has to restore the prior
/// pane state exactly.
#[test]
fn every_config_operation_inverts_back_to_the_prior_pane_state() {
    let base = Wfc3dConfig { camera_x: 1.0, camera_y: 2.0, camera_zoom: 3.0, active_tile_id: "room".into(), orbit_distance: 4.0, ..Default::default() };
    let cases = vec![
        (Wfc3dConfigMutation::ChangeCamera(ChangeCamera { x: 9.0, y: 8.0, zoom: 7.0 }), Wfc3dConfigMutation::ChangeCamera(ChangeCamera { x: 1.0, y: 2.0, zoom: 3.0 })),
        (Wfc3dConfigMutation::ChangeOrbit(ChangeOrbit { target_x: 1.0, target_y: 2.0, target_z: 3.0, yaw: 0.5, pitch: 0.25, distance: 9.0 }), Wfc3dConfigMutation::ChangeOrbit(ChangeOrbit { target_x: 0.0, target_y: 0.0, target_z: 0.0, yaw: 0.0, pitch: 0.0, distance: 4.0 })),
        (Wfc3dConfigMutation::ChangeActiveTile(ChangeActiveTile { tile_id: "corridor".into() }), Wfc3dConfigMutation::ChangeActiveTile(ChangeActiveTile { tile_id: "room".into() })),
        (Wfc3dConfigMutation::ChangeView(ChangeView { view_mode: "ghost".into(), neighbour_depth: 4 }), Wfc3dConfigMutation::ChangeView(ChangeView { view_mode: "all".into(), neighbour_depth: 1 })),
        (Wfc3dConfigMutation::ReplaceConfig(ReplaceConfig { config: Wfc3dConfig::default() }), Wfc3dConfigMutation::ReplaceConfig(ReplaceConfig { config: base.clone() })),
    ];
    for (operation, expected) in cases {
        assert_eq!(operation.inverse(&base).expect("valid retained mutation inverse fixture"), vec![expected], "{operation:?} must invert exactly");
    }
}

/// 🀄️ An armed id the document no longer declares must NOT be handed to `pin-slot`; the fallback is
/// the document's own first tile.
#[test]
fn a_stale_armed_tile_falls_back_to_the_documents_first_tile() {
    let document = crate::examples::two_room_corridor::snapshot();
    let stale = Wfc3dConfig { active_tile_id: "ghost".into(), ..Default::default() };
    assert_eq!(wfc3d_active_tile_id(&stale, &document).as_deref(), Some("corridor"));
    let armed = Wfc3dConfig { active_tile_id: "room".into(), ..Default::default() };
    assert_eq!(wfc3d_active_tile_id(&armed, &document).as_deref(), Some("room"));
    let mut empty = document;
    empty.tiles.clear();
    assert_eq!(wfc3d_active_tile_id(&armed, &empty), None, "an empty catalogue arms nothing rather than an id `pin-slot` would refuse");
}

#[test]
fn a_view_change_touches_only_what_differs_and_warns_when_nothing_does() {
    let base = Wfc3dConfig::default();
    let deeper = ChangeView { view_mode: base.view_mode.clone(), neighbour_depth: 3 };
    let outcome = Wfc3dConfigMutation::ChangeView(deeper).diff(&base);
    assert_eq!((outcome.diff().view_mode.clone(), outcome.diff().neighbour_depth), (None, Some(3)));
    let same = Wfc3dConfigMutation::ChangeView(ChangeView { view_mode: base.view_mode.clone(), neighbour_depth: base.neighbour_depth }).diff(&base);
    assert!(same.messages().iter().any(|message| message.code.as_str() == "mutation.no-op"));
}
