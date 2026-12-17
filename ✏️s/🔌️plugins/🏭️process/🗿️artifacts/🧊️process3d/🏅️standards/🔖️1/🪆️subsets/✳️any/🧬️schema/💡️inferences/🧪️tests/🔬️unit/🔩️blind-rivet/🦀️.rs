use p3d_slot_boundaries::kernel_shapes::OpenBoreCertificate;
use semio_s_artifact_process_process3d_inferences::{blind_rivet::*, blind_rivet_plan_at, blind_rivet_preview_at, replay_tree, ProcessKernelReplay};
use semio_s_artifact_process_process3d_model::snapshot::{piece_id, Pose, ProcessMeasure, ProcessStep, ProcessWorkingScene, Stock, StockMaterial, WorkingSolid};

fn fixture() -> (serde_json::Value, BlindRivetTool) {
    let f: serde_json::Value = serde_json::from_str(include_str!("../../🧫️cases/blind-rivet.json")).unwrap();
    let n = |part: &str, key: &str| f[part][key].as_f64().unwrap();
    let t = |key| n("tool", key);
    let tool = BlindRivetTool {
        shank_radius: t("shankRadius"), body_length: t("bodyLength"), mandrel_radius: t("mandrelRadius"), min_grip: t("minGrip"), max_grip: t("maxGrip"),
        min_radial_clearance: t("minRadialClearance"), max_radial_clearance: t("maxRadialClearance"),
        head_radius: t("headRadius"), head_height: t("headHeight"), upset_radius: t("upsetRadius"), upset_height: t("upsetHeight"),
        nose_radius: t("noseRadius"), nose_length: t("noseLength"),
    };
    (f, tool)
}

/// 🧪️ Matches the neutral rivet sections and rejects unsupported installations.
#[test]
fn blind_rivet_matches_the_neutral_fixture() {
    let (f, tool) = fixture();
    let n = |part: &str, key: &str| f[part][key].as_f64().unwrap();
    let bore = |key| OpenBoreCertificate {
        origin: serde_json::from_value(f[key]["origin"].clone()).unwrap(),
        dimensions: serde_json::from_value(f[key]["dimensions"].clone()).unwrap(),
        center: serde_json::from_value(f[key]["center"].clone()).unwrap(),
        radius: n(key, "radius"),
    };
    let (low, high) = (bore("lower"), bore("upper"));
    let material = StockMaterial::MildSteel;
    let (lower, upper) = (RivetSheet { id: "lower-sheet", material, bore: &low }, RivetSheet { id: "upper-sheet", material, bore: &high });
    let access = RivetAccess { above: n("access", "above"), below: n("access", "below") };
    let pose = Pose { position: serde_json::from_value(f["pose"].clone()).unwrap(), ..Pose::default() };
    let blocker = |key: &str| -> [[f64; 3]; 2] { serde_json::from_value(f["occupied"][key].clone()).unwrap() };
    let levels = [low.origin[2], high.origin[2] + high.dimensions[2]];
    let free = rivet_access(low.center, levels, tool, [blocker("away")]).unwrap();
    let blocked = rivet_access(low.center, levels, tool, [blocker("obstruction")]).unwrap();
    assert!(rivet_access(low.center, levels, tool, [blocker("shaft")]).is_none());
    assert!(resolve_blind_rivet(lower, upper, tool, free, &pose).is_some());
    assert!(resolve_blind_rivet(lower, upper, tool, blocked, &pose).is_none());
    let plan = resolve_blind_rivet(lower, upper, tool, access, &pose).unwrap();
    assert_eq!(plan.members, [lower.id, upper.id]);
    assert_eq!(plan.center, low.center);
    assert_eq!(plan.lumen_radius,n("expected", "lumenRadius"));
    assert_eq!(plan.contact_z, n("expected", "contact"));
    assert!((plan.grip - n("expected", "grip")).abs() < 1e-12);
    for (section, expected) in [(plan.factory_head, "factory"), (plan.shank, "shank"), (plan.blind_upset, "blind"), (plan.nose, "nose")] {
        let z: [f64; 2] = serde_json::from_value(f["expected"][expected].clone()).unwrap();
        assert!(section.z.into_iter().zip(z).all(|(actual, expected)| (actual - expected).abs() < 1e-12));
    }
    let with_upper = |bore: &OpenBoreCertificate| resolve_blind_rivet(lower, RivetSheet { bore, ..upper }, tool, access, &pose).is_none();
    let mut kernel = semio_framework_3d_brep_engine::Brep::new();
    let sleeve = installed_sleeve(&mut kernel, &plan).expect("revolved sleeve");
    kernel.validate_gate_sync(&sleeve).expect("valid native hollow sleeve");
    let volume = kernel.volume_sync(&sleeve).expect("native sleeve volume");
    assert!((volume - n("expected", "sleeveVolume")).abs() < n("expected", "sleeveVolume") * 0.005);
    assert_eq!(format!("{:?}", kernel.classify_point_sync(&sleeve, [0.0, 0.0, 0.0]).unwrap()), "Outside");
    assert_eq!(format!("{:?}", kernel.classify_point_sync(&sleeve, [0.0018, 0.0, 0.0]).unwrap()), "Inside");
    let translated_plan = BlindRivetPlan { center: [0.02, -0.01], ..plan };
    let translated = installed_sleeve(&mut kernel, &translated_plan).expect("translated revolved sleeve");
    kernel.validate_gate_sync(&translated).expect("valid translated sleeve");
    let translated_volume = kernel.volume_sync(&translated).expect("translated sleeve volume");
    let expected_volume = n("expected", "sleeveVolume");
    assert!((translated_volume - expected_volume).abs() < expected_volume * 0.005);
    for point in [[0.0, 0.0, 0.0], [0.0018, 0.0, 0.0], [-0.0018, 0.0, 0.0], [0.0, 0.0018, 0.0], [0.0, -0.0018, 0.0], [0.01, 0.0, 0.0]] {
        let moved = [point[0] + 0.02, point[1] - 0.01, point[2]];
        assert_eq!(format!("{:?}", kernel.classify_point_sync(&sleeve, point).unwrap()), format!("{:?}", kernel.classify_point_sync(&translated, moved).unwrap()));
    }
    assert_eq!(format!("{:?}", kernel.classify_point_sync(&translated, [0.02, -0.01, 0.0]).unwrap()), "Outside");
    assert_eq!(format!("{:?}", kernel.classify_point_sync(&translated, [0.0218, -0.01, 0.0]).unwrap()), "Inside");
    assert!(resolve_blind_rivet(lower, lower, tool, access, &pose).is_none());
    assert!(resolve_blind_rivet(lower, RivetSheet { material: StockMaterial::Timber, ..upper }, tool, access, &pose).is_none());
    assert!(with_upper(&OpenBoreCertificate { origin: [high.origin[0], high.origin[1], 0.0001], ..high }));
    assert!(with_upper(&OpenBoreCertificate { origin: [high.origin[0], high.origin[1], -0.0001], ..high }));
    assert!(with_upper(&OpenBoreCertificate { center: [0.0001, 0.0], ..high }));
    assert!(with_upper(&OpenBoreCertificate { radius: 0.0024, ..high }));
    assert!(with_upper(&OpenBoreCertificate { radius: 0.0028, ..high }));
    assert!(resolve_blind_rivet(lower, upper, BlindRivetTool { min_grip: 0.003, ..tool }, access, &pose).is_none());
    assert!(resolve_blind_rivet(lower, upper, tool, RivetAccess { above: 0.015, ..access }, &pose).is_none());
    assert!(resolve_blind_rivet(lower, upper, tool, RivetAccess { below: 0.003, ..access }, &pose).is_none());
    assert!(with_upper(&OpenBoreCertificate { origin: [-0.005, high.origin[1], high.origin[2]], ..high }));
    assert!(resolve_blind_rivet(lower, upper, BlindRivetTool { mandrel_radius: tool.shank_radius, ..tool }, access, &pose).is_none());
    assert!(resolve_blind_rivet(lower, upper, BlindRivetTool { head_radius: 0.00245, ..tool }, access, &pose).is_none());
}
/// 🧱️ Plans only two live drilled members and refuses a third member in the nose approach.
#[test]
fn blind_rivet_resolves_the_replay_pair_and_checks_other_members() {
    let (f, tool) = fixture();
    let n = |part: &str, key: &str| f[part][key].as_f64().unwrap();
    let pose = Pose { position: serde_json::from_value(f["pose"].clone()).unwrap(), ..Pose::default() };
    let stock = "rivet-stock";
    let [lower, upper] = ["lower", "upper"].map(|key| {
        let origin: [f64; 3] = serde_json::from_value(f[key]["origin"].clone()).unwrap();
        let size: [f64; 3] = serde_json::from_value(f[key]["dimensions"].clone()).unwrap();
        (origin, size)
    });
    let ([x, y, z], [width, depth, height]) = lower;
    let material = StockMaterial::MildSteel;
    let mut scene = ProcessWorkingScene {
        stock: Stock { id: stock.into(), material: Some(material), solid: WorkingSolid::Box { width, depth, height },
            pose: Pose { position: [x + width * 0.5, y + depth * 0.5, z + height * 0.5], ..Pose::default() }, ..Stock::default() },
        steps: Vec::new(),
    };
    let step = |id: &str, input: &str, measure| ProcessStep { id: id.into(), label: id.into(), input: input.into(), enabled: true, origin: None, measure };
    let place = |(origin, [width, depth, height]): ([f64; 3], [f64; 3])| ProcessMeasure::PlaceMember {
        width, depth, height, material, pose: Pose { position: origin, ..Pose::default() },
    };
    let spacing = 0.2;
    let (mut separate, upper_size) = upper;
    separate[0] += spacing;
    scene.steps.push(step("place-upper", stock, place((separate, upper_size))));
    let unbored_lower = piece_id("place-upper", 0);
    let unbored_upper = piece_id("place-upper", 1);
    assert!(blind_rivet_plan_at(&scene, 1, [&unbored_lower, &unbored_upper], tool, &pose).is_err());
    let drilled = |part, x, z| ProcessMeasure::TwistDrill {
        radius: n(part, "radius"), point_angle: 118_f64.to_radians(), fluted_depth: 0.035, stroke: 0.04,
        bore_depth: 0.006, remaining_web: 0.003, clearance: 0.0005, through: true, required_material: material,
        pose: Pose { position: [pose.position[0] + x, pose.position[1], z], ..Pose::default() },
    };
    scene.steps.push(step("drill-low", &unbored_lower, drilled("lower", 0.0, lower.0[2] + lower.1[2])));
    scene.steps.push(step("drill-high", &unbored_upper, drilled("upper", spacing, upper.0[2] + upper.1[2])));
    let lower_id = piece_id("drill-low", 0);
    let drilled_upper = piece_id("drill-high", 0);
    assert!(blind_rivet_plan_at(&scene, 3, [&lower_id, &drilled_upper], tool, &pose).is_err());
    let offset = [-spacing, 0.0, 0.0];
    assert!(semio_s_artifact_process_process3d_inferences::move_member_bounds_at(&scene, 3, &drilled_upper, offset).is_ok());
    scene.steps.push(step("move-upper", &drilled_upper, ProcessMeasure::MoveMember { offset }));
    let upper_id = piece_id("move-upper", 0);
    let plan = blind_rivet_plan_at(&scene, 4, [&upper_id, &lower_id], tool, &pose).unwrap();
    assert_eq!(plan.members, [lower_id.as_str(), upper_id.as_str()]);
    let click = Pose { position: [0.001, -0.001, -0.0007], ..pose.clone() };
    let (snapped_plan, snapped_pose) = blind_rivet_preview_at(&scene, 4, [&lower_id, &upper_id], tool, &click).unwrap();
    assert_eq!(snapped_plan.center, [0.0, 0.0]);
    assert!((snapped_pose.position[2] - pose.position[2]).abs() < 1e-12);
    let far = Pose { position: [0.02, 0.02, 0.0015], ..pose.clone() };
    assert!(blind_rivet_preview_at(&scene, 4, [&lower_id, &upper_id], tool, &far).is_err());
    assert!((plan.grip - n("expected", "grip")).abs() < 1e-12);
    assert!(blind_rivet_plan_at(&scene, 4, [&lower_id, &lower_id], tool, &pose).is_err());
    scene.steps.push(step("obstruction", &lower_id, place(([-0.002, -0.002, 0.004], [0.004, 0.004, 0.001]))));
    let after_obstruction = piece_id("obstruction", 0);
    assert!(blind_rivet_plan_at(&scene, 5, [&after_obstruction, &upper_id], tool, &pose).is_err());
    scene.steps.pop();
    let mut replay = ProcessKernelReplay::new();
    let before = replay_tree(&mut replay, &scene, None).unwrap();
    before.require_no_failure().unwrap();
    let measure = ProcessMeasure::BlindRivet { lower_input: lower_id.clone(), pose,
        shank_radius: tool.shank_radius,
        body_length: tool.body_length,
        mandrel_radius: tool.mandrel_radius,
        min_grip: tool.min_grip,
        max_grip: tool.max_grip,
        min_radial_clearance: tool.min_radial_clearance,
        max_radial_clearance: tool.max_radial_clearance,
        head_radius: tool.head_radius,
        head_height: tool.head_height,
        upset_radius: tool.upset_radius,
        upset_height: tool.upset_height,
        nose_radius: tool.nose_radius,
        nose_length: tool.nose_length,
    };
    scene.steps.push(step("install-rivet", &upper_id, measure));
    let after = replay_tree(&mut replay, &scene, None).unwrap();
    after.require_no_failure().unwrap();
    assert_eq!(after.rivet_joints.len(), 1);
    let joint = &after.rivet_joints[0];
    assert_eq!(joint.sleeve_member, piece_id("install-rivet", 1));
    let upper_after = piece_id("install-rivet", 0);
    for (prior, next) in [(&lower_id, &lower_id), (&upper_id, &upper_after)] {
        let prior = before.leaves().find(|piece| &piece.id == prior).unwrap();
        let next = after.leaves().find(|piece| &piece.id == next).unwrap();
        assert_eq!(prior.member_id(), next.member_id());
        assert_eq!(prior.volume, next.volume);
    }
    let rivet = after.leaves().find(|piece| piece.id == joint.sleeve_member).unwrap();
    assert!((rivet.volume - n("expected", "sleeveVolume")).abs() < n("expected", "sleeveVolume") * 0.005);
    assert_eq!(after.leaves().count(), 3);
    assert!(semio_s_artifact_process_process3d_inferences::move_member_bounds_at(&scene,5,&upper_after,[spacing,0.0,0.0]).is_err());
    scene.steps[4].enabled = false;
    let disabled = replay_tree(&mut replay, &scene, None).unwrap();
    disabled.require_no_failure().unwrap();
    assert_eq!(disabled.leaves().count(), 2);
    assert!(disabled.rivet_joints.is_empty());
}

