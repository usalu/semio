//! 🧮️ Din4108 diff algebra: `inverse` and `absorb` hold their laws over scalars and removed, inserted, moved and patched rows, nested rows included.

use crate::*;
use protocol::os_spr::protocol_laws::{assert_diff_algebra_inverse_law, assert_mutation_diff_absorb_law};
use semio_s_artifact_norm_din4108_model::EnvelopeElement;

fn base() -> Din4108Snapshot {
    Din4108Snapshot::default()
}

fn layer_patch(base: &Din4108Snapshot, patch: Din4108LayerPatch) -> Din4108ElementDelta {
    let wall = &base.elements[0];
    Din4108ElementDelta::modification(&wall.id, Din4108ElementPatch { layers: Din4108LayerDelta::modification(&wall.layers[1].id, patch), ..Default::default() })
}

fn first(base: &Din4108Snapshot) -> Din4108Diff {
    let zone = &base.zones[0];
    Din4108Diff {
        usage: Some("office".into()),
        t_int_c: Some(base.t_int_c + 1.0),
        zones: Din4108ZoneDelta::modification(&zone.id, Din4108ZonePatch { windows: Din4108WindowDelta::removal(&zone.windows, 0), ..Default::default() }),
        elements: Din4108ElementDelta { removed: Din4108ElementDelta::removal(&base.elements, 2).removed, ..layer_patch(base, Din4108LayerPatch { thickness_m: Some(base.elements[0].layers[1].thickness_m + 0.01), ..Default::default() }) },
        thermal_bridges: Din4108ThermalBridgeDelta::relocation(&base.thermal_bridges, 0, 1),
        ..Default::default()
    }
}

fn second(base: &Din4108Snapshot) -> Din4108Diff {
    let zone = &base.zones[0];
    let window = &zone.windows[1];
    let bridge = &base.thermal_bridges[0];
    Din4108Diff {
        t_int_c: Some(base.t_int_c + 2.0),
        has_mechanical_ventilation: Some(!base.has_mechanical_ventilation),
        zones: Din4108ZoneDelta {
            removed: Din4108ZoneDelta::removal(&base.zones, 1).removed,
            ..Din4108ZoneDelta::modification(&zone.id, Din4108ZonePatch { windows: Din4108WindowDelta::modification(&window.id, Din4108WindowPatch { g_value: Some(window.g_value + 0.1), ..Default::default() }), ..Default::default() })
        },
        elements: Din4108ElementDelta {
            inserted: Din4108ElementDelta::insertion(0, EnvelopeElement { id: "wall-south".into(), ..base.elements[0].clone() }).inserted,
            ..layer_patch(base, Din4108LayerPatch { lambda: Some(base.elements[0].layers[1].lambda + 0.1), ..Default::default() })
        },
        thermal_bridges: Din4108ThermalBridgeDelta::modification(&bridge.id, Din4108ThermalBridgePatch { psi: Some(bridge.psi + 0.01), ..Default::default() }),
        ..Default::default()
    }
}

#[semio_framework_async_macros::async_test]
async fn the_inverse_of_a_diff_restores_the_base() {
    let base = base();
    for diff in [first(&base), second(&base)] {
        assert_diff_algebra_inverse_law(&base, &diff).await;
    }
}

#[semio_framework_async_macros::async_test]
async fn absorbing_two_diffs_equals_applying_them_in_sequence() {
    let base = base();
    assert_mutation_diff_absorb_law(&base, first(&base), second(&base)).await;
}

#[test]
fn only_a_diff_without_changes_is_empty() {
    let base = base();
    assert!(Din4108Diff::default().is_empty());
    assert!(!first(&base).is_empty() && !second(&base).is_empty());
}
