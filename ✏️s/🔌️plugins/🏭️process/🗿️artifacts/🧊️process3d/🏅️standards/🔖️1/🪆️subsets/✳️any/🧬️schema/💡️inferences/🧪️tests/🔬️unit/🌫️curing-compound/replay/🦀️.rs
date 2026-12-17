//! 🧪️ Concrete spray adds durable surface state without making an attached solid.

use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay, curing_compound_plan_at, replay_tree};
use semio_s_artifact_process_process3d_model::snapshot::{Pose, ProcessMeasure, ProcessStep, ProcessWorkingScene, Stock, StockMaterial, WorkingSolid};

#[test]
fn metered_concrete_membrane_keeps_geometry_and_refuses_a_second_overlapping_pass() {
    let source: serde_json::Value = serde_json::from_str(include_str!("../../../🧫️cases/curing-compound-spray.json")).unwrap();
    let bounds: [[f64; 3]; 2] = serde_json::from_value(source["stock"].clone()).unwrap();
    let start: [f64; 3] = serde_json::from_value(source["start"].clone()).unwrap();
    let extent: [f64; 3] = std::array::from_fn(|axis| bounds[1][axis] - bounds[0][axis]);
    let read = |key| source["setup"][key].as_f64().unwrap();
    for shift in [[0.0; 3], [5.5, -4.7, 2.0]] {
        let placed = |point: [f64; 3]| std::array::from_fn(|axis| point[axis] + shift[axis]);
        let stock = Stock {
            id: "slab".into(), label: "Slab".into(),
            solid: WorkingSolid::Box { width: extent[0], depth: extent[1], height: extent[2] },
            pose: Pose { position: placed(std::array::from_fn(|axis| bounds[0][axis] + extent[axis] / 2.0)), ..Pose::default() },
            material: Some(StockMaterial::FreshConcrete),
        };
        let mut scene = ProcessWorkingScene { stock, steps: Vec::new() };
        let step = ProcessStep {
            id: "spray".into(), input: "slab".into(), label: "Spray".into(), enabled: true, origin: None,
            measure: ProcessMeasure::CuringCompoundSpray {
                width: read("width"), length: read("length"), film: read("film"), delay: read("delay"),
                standoff: read("standoff"), fan: read("fan"), flow: read("flow"), speed: read("speed"),
                efficiency: read("efficiency"), nozzle_radius: read("nozzleRadius"),
                chassis_size: serde_json::from_value(source["setup"]["chassisSize"].clone()).unwrap(),
                traverse: read("traverse"), datum: placed(start), surface_ready: true,
            },
        };
        let plan = curing_compound_plan_at(&scene, 0, "slab", &step.measure).unwrap();
        let mut replay = ProcessKernelReplay::new();
        let initial = replay_tree(&mut replay, &scene, None).unwrap();
        let before = initial.leaves().next().unwrap();
        let original = before.handle.clone();
        let volume = before.volume.to_bits();
        scene.steps.push(step.clone());
        let next = replay_tree(&mut replay, &scene, None).unwrap();
        next.require_no_failure().unwrap();
        assert_eq!(next.leaves().count(), 1);
        let after = next.leaves().next().unwrap();
        assert_eq!(after.handle, original);
        assert_eq!(after.volume.to_bits(), volume);
        assert_eq!(after.declared_material(), Some(StockMaterial::FreshConcrete));
        assert_eq!(after.membrane_coats.len(), 1);
        assert_eq!(after.membrane_coats[0].footprint, plan.footprint);
        assert_eq!(after.membrane_coats[0].wet_volume.to_bits(), plan.wet_volume.to_bits());
        let source_id = after.id.clone();
        assert!(curing_compound_plan_at(&scene, 1, &source_id, &step.measure).is_err());
        scene.steps.push(ProcessStep { id: "respray".into(), input: source_id, ..step.clone() });
        let rejected = replay_tree(&mut replay, &scene, None).unwrap();
        assert!(rejected.require_no_failure().is_err());
        assert_eq!(rejected.leaves().next().unwrap().membrane_coats.len(), 1);
    }
}
