use semio_s_artifact_process_process3d_inferences::{
    ProcessKernelReplay, drum_planer_placement_at, replay_tree,
};
use semio_s_artifact_process_process3d_model::snapshot::{
    Pose, ProcessMeasure, ProcessStep, ProcessWorkingScene, Stock, StockMaterial, WorkingSolid,
};

/// 🔬️ Checks top and bottom planing as different exact native remainder geometries.
#[test]
fn the_two_drum_installations_plane_opposite_faces() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("../../../🧫️cases/drum-planer-pass.json")).unwrap();
    for row in contract["cases"].as_array().unwrap().iter().take(2) {
        let contour: [[f64; 3]; 2] = serde_json::from_value(row["stock"].clone()).unwrap();
        let [lo, hi] = contour;
        let [width, depth, height] = std::array::from_fn(|axis| hi[axis] - lo[axis]);
        let tool = &row["tool"];
        let value = |key| tool[key].as_f64().unwrap();
        let pair = |key| serde_json::from_value::<[f64; 2]>(tool[key].clone()).unwrap();
        let timber = StockMaterial::Timber;
        let mut scene = ProcessWorkingScene {
            stock: Stock {
                id: "board".into(), material: Some(timber), solid: WorkingSolid::Box { width, depth, height },
                pose: Pose { position: std::array::from_fn(|axis| (lo[axis] + hi[axis]) * 0.5), ..Pose::default() },
                ..Stock::default()
            },
            steps: vec![],
        };
        let top = row["kind"] == "thicknesser";
        let request = if top {
            ProcessMeasure::ThicknesserPass {
                radius: value("radius"), width: value("width"), depth: value("depth"), travel: value("travel"),
                remaining_web: value("remainingWeb"), maximum_depth: value("maximumDepth"), axis_x: 0.0,
                bed_half_width: value("bedHalfWidth"), base_support: value("baseSupport"),
                roller_offsets: pair("rollerOffsets"), roller_radius: value("rollerRadius"),
                roller_width: value("rollerWidth"), roller_travel: value("rollerTravel"),
                hood_clearance: value("hoodClearance"), hood_height: value("hoodHeight"),
                hood_width: value("hoodWidth"), hood_length: value("hoodLength"), feed: [0.0; 2],
            }
        } else {
            ProcessMeasure::JointerPass {
                radius: value("radius"), width: value("width"), depth: value("depth"), travel: value("travel"),
                remaining_web: value("remainingWeb"), maximum_depth: value("maximumDepth"), axis_x: 0.0,
                bed_half_width: value("bedHalfWidth"), table_clearance: value("tableClearance"),
                table_lengths: pair("tableLengths"), minimum_support: value("minimumSupport"), fence_x: 0.0,
                fence_thickness: value("fenceThickness"), fence_height: value("fenceHeight"),
                guard_overhang: value("guardOverhang"), guard_height: value("guardHeight"),
                guard_length: value("guardLength"), feed: [0.0; 2],
            }
        };
        let point = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5, hi[2]];
        let (measure, plan) = drum_planer_placement_at(&scene, 0, "board", request.clone(), point).unwrap();
        assert!((plan.finished_z - row["expected"]["faceZ"].as_f64().unwrap()).abs() < 1e-12);
        scene.steps.push(ProcessStep { id: "plane".into(), input: "board".into(), enabled: true, label: "Plane".into(), origin: None, measure });
        let mut session = ProcessKernelReplay::new();
        let result = replay_tree(&mut session, &scene, None).unwrap();
        result.require_no_failure().unwrap();
        let remainders = result.leaves().collect::<Vec<_>>();
        assert_eq!(remainders.len(), 1);
        let piece = remainders[0];
        assert_eq!(piece.declared_material(), Some(timber));
        assert!((piece.volume - row["expected"]["remaining"].as_f64().unwrap()).abs() < 1e-12);
        let bounds = session.kernel_mut().bounds_sync(&piece.handle).unwrap();
        let actual_face = if top { bounds.max[2] } else { bounds.min[2] };
        assert!((actual_face - plan.finished_z).abs() < 1e-12);
        scene.steps.clear();
        scene.stock.material = Some(StockMaterial::Concrete);
        assert!(drum_planer_placement_at(&scene, 0, "board", request, point).is_err());
    }
}

