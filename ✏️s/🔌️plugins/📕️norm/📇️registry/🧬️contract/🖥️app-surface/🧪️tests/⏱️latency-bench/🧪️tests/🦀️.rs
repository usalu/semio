//! 🧪️ Verdict tests of the latency bench: a live scene that differs from the full one fails whatever the timings and the build.

use super::*;
use semio_s_plugin_norm_structural_scene::{Aabb, Appearance, EntityKind, Geometry, LocalizedCopy, MaterialRole, PickPolicy, SceneEntity, SceneRevision, Vec3, SCENE_SCHEMA_ID};

fn entity(kind: EntityKind, id: &str) -> SceneEntity {
    SceneEntity {
        entity: EntityRef::new(kind, id, format!("rows[id={id}]")),
        geometry: Geometry::Group { members: Vec::new() },
        appearance: Appearance::role(MaterialRole::Steel),
        utilisation: None,
        label: None,
        accessible_name: LocalizedCopy::new(id, id),
        accessible_detail: LocalizedCopy::new("", ""),
        layer: "rows".into(),
        pick: PickPolicy::Whole,
        handles: Vec::new(),
        content_hash: String::new(),
    }
    .sealed()
}

fn scene(rows: &[(EntityKind, &str)]) -> StructuralScene {
    StructuralScene {
        schema: SCENE_SCHEMA_ID.into(),
        revision: SceneRevision { document_seq: 1, report_seq: 1 },
        bounds: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)),
        entities: rows.iter().map(|(kind, id)| entity(*kind, id)).collect(),
        annotations: Vec::new(),
        legends: Vec::new(),
        layers: Vec::new(),
        tracks: Vec::new(),
        owners: Vec::new(),
        description: LocalizedCopy::new("scene", "Szene"),
    }
}

fn verdict(live: &StructuralScene, full: &StructuralScene, release: bool) -> LatencyReport {
    let still = Stats::of(vec![0.0]);
    LatencyReport {
        variant: "mock".into(),
        release,
        entities: full.entities.len(),
        drag_preview: still.clone(),
        commit_resolve: still.clone(),
        commit_checks: still.clone(),
        touch_drag: still.clone(),
        touch_nudge: still.clone(),
        scene_incremental: still.clone(),
        scene_full: still,
        scene_difference: scene_difference(live, full),
        cold_drag_ms: 0.0,
        cold_checks_ms: 0.0,
        cold_scene_ms: 0.0,
    }
}

#[test]
fn a_live_scene_with_a_wrong_entity_fails_in_every_build_and_names_it() {
    let full = scene(&[(EntityKind::Member, "a"), (EntityKind::Load, "b"), (EntityKind::Member, "c")]);
    let reordered = scene(&[(EntityKind::Member, "c"), (EntityKind::Member, "a"), (EntityKind::Load, "b")]);
    let wrong: [(&[(EntityKind, &str)], &[&str]); 4] = [
        (&[(EntityKind::Member, "a"), (EntityKind::Load, "b"), (EntityKind::Member, "x")], &["missing member:c", "extra member:x"]),
        (&[(EntityKind::Member, "a"), (EntityKind::Load, "b")], &["missing member:c", "extra none"]),
        (&[(EntityKind::Member, "a"), (EntityKind::Member, "b"), (EntityKind::Member, "c")], &["missing load:b", "extra member:b"]),
        (&[(EntityKind::Member, "a"), (EntityKind::Load, "b"), (EntityKind::Member, "c"), (EntityKind::Member, "c")], &["missing none", "extra member:c"]),
    ];
    for release in [false, true] {
        assert_eq!(verdict(&reordered, &full, release).blocking(), Vec::<String>::new());
        for (rows, named) in wrong {
            let failures = verdict(&scene(rows), &full, release).blocking();
            assert_eq!(failures.len(), 1, "{failures:?}");
            assert!(named.iter().all(|name| failures[0].contains(name)), "{failures:?}");
        }
    }
}

#[test]
fn a_missed_time_budget_blocks_only_a_release_build() {
    let full = scene(&[(EntityKind::Member, "a")]);
    let slow = |release| LatencyReport { cold_drag_ms: COLD_MS, ..verdict(&full, &full, release) };
    assert_eq!([slow(false).failures().len(), slow(false).blocking().len(), slow(true).blocking().len()], [1, 0, 1]);
}
