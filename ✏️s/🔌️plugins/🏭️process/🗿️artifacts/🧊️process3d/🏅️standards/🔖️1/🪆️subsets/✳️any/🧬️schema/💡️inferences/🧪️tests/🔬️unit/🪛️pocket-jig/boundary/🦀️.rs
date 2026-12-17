//! 🪚️ Ticket-only native boundary experiment for a two-diameter pocket bore.
use semio_framework_3d_brep_engine::{Brep, BrepError, GeometryHandle};

fn tool(kernel: &mut Brep, from: [f64;3], to: [f64;3], radius: f64, angle: f64) -> Result<GeometryHandle, BrepError> {
    let distance = (to[0]-from[0]).hypot(to[1]-from[1]).hypot(to[2]-from[2]);
    let cylinder = kernel.cylinder_prim_sync(radius, distance)?;
    let rotated = kernel.rotate_sync(&cylinder, [1.0,0.0,0.0], -std::f64::consts::FRAC_PI_2-angle);
    kernel.dispose_sync(&cylinder);
    let rotated = rotated?;
    let placed = kernel.translate_sync(&rotated, from);
    kernel.dispose_sync(&rotated);
    placed
}

/// 🔬️ Tests a capped main/pilot union by sequential exact cuts with a live shoulder.
#[test]
fn stepped_pocket_hole_native_boundary() {
    let angle=15_f64.to_radians();let (sin,cos)=angle.sin_cos();
    let axis=[0.0,cos,-sin];let lead=(0.005*cos+0.002)/sin;
    let mut nominal_removal: Option<f64> = None;
    for offset in [[0.0,0.0,0.0],[4.0,-3.0,2.0]] {
        let mut kernel=Brep::new();let box0=kernel.box_prim_sync(0.2,0.15,0.019).unwrap();
        let old=kernel.bounds_sync(&box0).unwrap();let stock=kernel.translate_sync(&box0,[offset[0]-old.min[0],offset[1]-old.min[1],offset[2]-old.min[2]]).unwrap();kernel.dispose_sync(&box0);
        let entry=[offset[0]+0.1,offset[1]+0.119,offset[2]+0.019];
        let point=|s:f64|std::array::from_fn(|i|entry[i]+s*axis[i]);
        let main=tool(&mut kernel,point(-lead),point(0.027),0.005,angle).unwrap();
        let pilot=tool(&mut kernel,point(0.025),point(0.038),0.002,angle).unwrap();
        let first=kernel.cut_sync(&stock,&main).expect("main bore Boolean");
        let result=kernel.cut_sync(&first,&pilot).expect("pilot bore Boolean");
        kernel.validate_gate_sync(&result).expect("closed pocket-hole boundary");
        let original=0.2*0.15*0.019;
        let reference=0.0000021845826238942495;
        let centered = kernel.translate_sync(&result, offset.map(|coordinate| -coordinate)).unwrap();
        let centered_remaining = kernel.volume_sync(&centered).unwrap();
        let removed = original - centered_remaining;
        if let Some(baseline) = nominal_removal { assert!((removed - baseline).abs() < 1e-14); }
        nominal_removal = Some(removed);
        assert!(((original - centered_remaining) - reference).abs() < 2.2e-9,
            "centered removal {} vs {}", original - centered_remaining, reference);
        kernel.dispose_sync(&centered);
        for (t,dx,expected) in [(0.015,0.0,"Outside"),(0.030,0.0,"Outside"),(0.030,0.003,"Inside"),(0.020,0.006,"Inside")] {
            let mut p=point(t);p[0]+=dx;assert_eq!(format!("{:?}",kernel.classify_point_sync(&result,p).unwrap()),expected);
        }
        let bounds=kernel.bounds_sync(&result).unwrap();for i in 0..3 {assert!((bounds.min[i]-offset[i]).abs()<1e-8);assert!((bounds.max[i]-offset[i]-[0.2,0.15,0.019][i]).abs()<1e-8);}
        for (t,radius) in [(0.023,0.005),(0.031,0.002)] {
            for (dx,expected) in [(radius-0.00002,"Outside"),(radius+0.00002,"Inside")] {
                let mut sample=point(t);sample[0]+=dx;
                assert_eq!(format!("{:?}",kernel.classify_point_sync(&result,sample).unwrap()),expected,"t={t} dx={dx} offset={offset:?}");
            }
        }
        for handle in [&result,&first,&pilot,&main,&stock] {kernel.dispose_sync(handle);}
    }
}

/// 🪛 Exercises fitted jig replay and rejects a live obstruction in the collar and guide sweep.
#[test]
fn installed_pocket_jig_plan_replays_and_refuses_guide_obstruction() {
    use semio_s_artifact_process_process3d_inferences::{
        ProcessKernelReplay, pocket_jig_placement_at, replay_tree,
    };
    use semio_s_artifact_process_process3d_model::snapshot::{
        Pose, ProcessMeasure, ProcessStep, ProcessWorkingScene, Stock, StockMaterial, WorkingSolid,
    };

    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("../../../🧫️cases/pocket-hole-jig.json")).unwrap();
    let rows = fixture["cases"].as_array().unwrap();
    let case = rows.iter().find(|row| row["id"] == "nominal").unwrap();
    let [minimum, maximum]: [[f64; 3]; 2] =
        serde_json::from_value(case["stock"].clone()).unwrap();
    let [width, depth, height] = std::array::from_fn(|i| maximum[i] - minimum[i]);
    let center = std::array::from_fn(|i| (maximum[i] + minimum[i]) * 0.5);
    let position: [f64; 3] = serde_json::from_value(case["entry"].clone()).unwrap();
    let mut scene = ProcessWorkingScene {
        stock: Stock {
            id: "board".into(),
            material: Some(StockMaterial::Timber),
            solid: WorkingSolid::Box { width, depth, height },
            pose: Pose { position: center, ..Pose::default() },
            ..Stock::default()
        },
        steps: Vec::new(),
    };
    let get = |field| case["tool"][field].as_f64().unwrap();
    let draft = ProcessMeasure::PocketJigDrill {
        angle: get("angle"),
        pocket_radius: get("pocketRadius"),
        pilot_radius: get("pilotRadius"),
        shoulder_depth: get("shoulderDepth"),
        stop_depth: get("stopDepth"),
        web: get("web"),
        minimum_stock: get("minimumStock"),
        guide_inside: get("guideInside"),
        guide_outside: get("guideOutside"),
        guide_near: get("guideNear"),
        guide_length: get("guideLength"),
        collar_radius: get("collarRadius"),
        collar_length: get("collarLength"),
        pad_spacing: get("padSpacing"),
        pad_half_width: get("padHalfWidth"),
        pad_half_length: get("padHalfLength"),
        pad_offset: get("padOffset"),
        pad_height: get("padHeight"),
        entry: [0.0; 3],
    };
    let mut blind = position;
    blind[1] -= 0.009;
    assert!(pocket_jig_placement_at(&scene, 0, "board", draft.clone(), blind).is_err());
    let (measure, _) = pocket_jig_placement_at(&scene, 0, "board", draft.clone(), position)
        .expect("certified stepped pilot");
    let step = ProcessStep {
        id: "pocket".into(),
        label: "Pocket Jig".into(),
        input: "board".into(),
        enabled: true,
        origin: None,
        measure,
    };
    scene.steps.push(step.clone());
    let mut session = ProcessKernelReplay::new();
    let tree = replay_tree(&mut session, &scene, None).unwrap();
    tree.require_no_failure().unwrap();
    assert_eq!(tree.leaves().count(), 1);
    let remaining = tree.leaves().next().unwrap().volume;
    let removed = width * depth * height - remaining;
    assert!((removed - 2.1845826238942495e-6).abs() < 2.2e-9);

    let obstruction = rows.iter().find(|row| row["id"] == "guide-only-obstruction").unwrap();
    let [lo, hi]: [[f64; 3]; 2] = serde_json::from_value(obstruction["occupied"][0].clone()).unwrap();
    let [width, depth, height] = std::array::from_fn(|i| hi[i] - lo[i]);
    scene.steps[0] = ProcessStep {
        id: "obstacle".into(),
        label: "Guide obstruction".into(),
        input: "board".into(),
        enabled: true,
        origin: None,
        measure: ProcessMeasure::PlaceMember {
            width, depth, height, material: StockMaterial::MildSteel,
            pose: Pose { position: lo, ..Pose::default() },
        },
    };
    let retained = semio_s_artifact_process_process3d_model::snapshot::piece_id("obstacle", 0);
    let error = pocket_jig_placement_at(&scene, 1, &retained, draft, position).unwrap_err();
    assert!(error.to_string().contains("guide"), "{error}");
    scene.steps.push(ProcessStep { input: retained, ..step });
    let tree = replay_tree(&mut session, &scene, None).unwrap();
    assert!(tree.require_no_failure().is_err(), "persisted pocket must refuse the same obstruction");
}
