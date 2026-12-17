use p3d_slot_boundaries::kernel_shapes::ProcessKernel;
use semio_s_artifact_process_process3d_inferences::twist_drill::*;
use semio_s_artifact_process_process3d_model::snapshot::{Pose, StockMaterial};

/// 🧪️ Matches the neutral through pilot and blind seat against their feed and removal geometry.
#[test]
fn twist_drill_separates_diameter_depth_from_tip_feed() {
    let f: serde_json::Value = serde_json::from_str(include_str!("../../🧫️cases/twist-drill.json")).unwrap();
    let number = |record: &serde_json::Value, key| record[key].as_f64().unwrap();
    let bit = &f["tool"];
    let steel = Some(StockMaterial::MildSteel);
    let tool = TwistDrillTool {
        radius: number(bit, "radius"), point_angle: number(bit, "pointAngle"),
        fluted_depth: number(bit, "flutedDepth"), stroke: number(bit, "stroke"),
        required_material: steel.unwrap(),
    };
    for case in f["tests"].as_array().unwrap() {
        let stock = serde_json::from_value(case["stock"].clone()).unwrap();
        let position = serde_json::from_value(case["entry"].clone()).unwrap();
        let pose = Pose { position, ..Pose::default() };
        let parameters = &case["stop"];
        let through = parameters["through"].as_bool().unwrap();
        let stop = if through {
            DrillStop::Through { clearance: number(parameters, "clearance") }
        } else {
            DrillStop::Blind { bore_depth: number(parameters, "boreDepth"), remaining_web: number(parameters, "remainingWeb") }
        };
        let result = resolve_twist_drill(stock, steel, tool, stop, &pose).unwrap();
        assert_eq!(result.through, through);
        assert_eq!(result.entry, position);
        for (actual, key) in [(result.point_length, "pointLength"), (result.feed, "feed"), (result.shoulder_z, "shoulderZ"),
            (result.tip_z, "tipZ"), (result.removed_volume, "removedVolume")] {
            assert!((actual - number(&case["expected"], key)).abs() < 1e-12);
        }
        assert!(resolve_twist_drill(stock, None, tool, stop, &pose).is_none());
        assert!(resolve_twist_drill(stock, steel, TwistDrillTool { stroke: result.feed - 0.0001, ..tool }, stop, &pose).is_none());
        assert!(resolve_twist_drill(stock, steel, TwistDrillTool { fluted_depth: 0.001, ..tool }, stop, &pose).is_none());
        assert!(resolve_twist_drill(stock, steel, TwistDrillTool { point_angle: std::f64::consts::PI, ..tool }, stop, &pose).is_none());
        let gap = Pose { position: [position[0], position[1], position[2] + 0.0001], ..pose.clone() };
        let edge = Pose { position: [stock[1][0], position[1], position[2]], ..pose.clone() };
        let tilted = Pose { angle: 0.1, ..pose.clone() };
        for invalid in [gap, edge, tilted] {
            assert!(resolve_twist_drill(stock, steel, tool, stop, &invalid).is_none());
        }
        let no_web = DrillStop::Blind { bore_depth: stock[1][2] - stock[0][2], remaining_web: 0.0001 };
        assert!(resolve_twist_drill(stock, steel, tool, no_web, &pose).is_none());
        assert!(resolve_twist_drill(stock, steel, tool, DrillStop::Through { clearance: 0.0 }, &pose).is_none());
        let concrete = StockMaterial::Concrete;
        assert!(resolve_twist_drill(stock, Some(concrete), TwistDrillTool { required_material: concrete, ..tool }, stop, &pose).is_none());
    }
}

/// 🧱️ Confirms closed topology, material removal and that only through drilling certifies an open bore.
#[test]
fn twist_drill_publishes_actual_pointed_and_open_bores() {
    use semio_framework_3d_brep_engine::Brep;
    let f: serde_json::Value = serde_json::from_str(include_str!("../../🧫️cases/twist-drill.json")).unwrap();
    let radius = f["tool"]["radius"].as_f64().unwrap();
    for case in f["tests"].as_array().unwrap() {
        let [min,max]: [[f64;3];2] = serde_json::from_value(case["stock"].clone()).unwrap();
        let entry: [f64;3] = serde_json::from_value(case["entry"].clone()).unwrap();
        let [width,depth,height] = std::array::from_fn(|i| max[i]-min[i]);
        let expected = |key| case["expected"][key].as_f64().unwrap();
        let shoulder = expected("shoulderZ");
        let tip = expected("tipZ");
        let through = case["stop"]["through"].as_bool().unwrap();
        let mut kernel = Brep::new();
        let local = kernel.box_prim_sync(width,depth,height).unwrap();
        let stock = kernel.translate_sync(&local,min).unwrap();
        let shape = kernel.top_entry_bore_sync(&stock,entry,radius,shoulder,tip).expect("exact native pilot");
        kernel.validate_gate_sync(&shape).expect("closed native pilot");
        let removed = kernel.volume_sync(&stock).unwrap() - kernel.volume_sync(&shape).unwrap();
        assert!((removed-expected("removedVolume")).abs()<expected("removedVolume")*0.005);
        let contains = |p| format!("{:?}",kernel.classify_point_sync(&shape,p).unwrap());
        if through {
            let certificate = kernel.topological_open_bore(shape.as_str()).expect("full diameter through");
            assert_eq!(certificate.center, [entry[0],entry[1]]);
            assert!((certificate.radius-radius).abs()<1e-12);
            let z=(min[2]+max[2])*0.5;
            assert_eq!(contains([entry[0],entry[1],z]),"Outside");
            assert_eq!(contains([entry[0]+radius*1.5,entry[1],z]),"Inside");
            let offset = [0.2, -0.07, 0.015];
            let moved = kernel.translate_sync(&shape,offset).expect("translated through sheet");
            kernel.validate_gate_sync(&moved).expect("translated through sheet remains closed");
            let translated = kernel.topological_open_bore(moved.as_str()).expect("translated bore remains certified");
            assert!(translated.origin.into_iter().zip(certificate.origin.into_iter().zip(offset)).all(|(moved,(before,delta))| (moved-before-delta).abs()<1e-12));
            assert!(translated.center.into_iter().zip(certificate.center.into_iter().zip(offset)).all(|(moved,(before,delta))| (moved-before-delta).abs()<1e-12));
            assert!((translated.radius-certificate.radius).abs()<1e-12);
        } else {
            assert!(kernel.topological_open_bore(shape.as_str()).is_none());
            let z=(shoulder+tip)*0.5;
            assert_eq!(contains([entry[0]+radius*0.25,entry[1],z]),"Outside");
            assert_eq!(contains([entry[0]+radius*0.75,entry[1],z]),"Inside");
            assert_eq!(contains([entry[0],entry[1],(tip+min[2])*0.5]),"Inside");
        }
        let partial_shoulder = min[2]+height*0.1;
        let partial_tip = min[2]-height*0.1;
        assert!(kernel.top_entry_bore_sync(&stock,entry,radius,partial_shoulder,partial_tip).is_err());
    }
}

/// 🪛️ Replays each certified drill setting and refuses live obstructions in the tool path.
#[test]
fn twist_drill_replays_a_certified_member_and_checks_obstructions() {
    use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay, replay_tree, twist_drill_plan_at};
    use semio_s_artifact_process_process3d_model::snapshot::{ProcessMeasure, ProcessStep, ProcessWorkingScene, Stock, WorkingSolid, piece_id};

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️cases/twist-drill.json")).unwrap();
    let value = |record: &serde_json::Value, key| record[key].as_f64().unwrap();
    let tool = &fixture["tool"];
    let required_material = StockMaterial::MildSteel;
    let step = |id: &str, input: &str, measure| ProcessStep {
        id: id.into(), input: input.into(), label: id.into(), enabled: true, origin: None, measure,
    };
    for case in fixture["tests"].as_array().unwrap() {
        let [min, max]: [[f64; 3]; 2] = serde_json::from_value(case["stock"].clone()).unwrap();
        let [width, depth, height] = std::array::from_fn(|i| max[i] - min[i]);
        let entry: [f64; 3] = serde_json::from_value(case["entry"].clone()).unwrap();
        let stop = &case["stop"];
        let through = stop["through"].as_bool().unwrap();
        let measure = ProcessMeasure::TwistDrill {
            radius: value(tool, "radius"), point_angle: value(tool, "pointAngle"),
            fluted_depth: value(tool, "flutedDepth"), stroke: value(tool, "stroke"),
            bore_depth: stop["boreDepth"].as_f64().unwrap_or(height),
            remaining_web: stop["remainingWeb"].as_f64().unwrap_or(0.0001),
            clearance: stop["clearance"].as_f64().unwrap_or(0.0005),
            through, required_material, pose: Pose { position: entry, ..Pose::default() },
        };
        let mut scene = ProcessWorkingScene {
            stock: Stock {
                id: "blank".into(), material: Some(required_material),
                solid: WorkingSolid::Box { width, depth, height },
                pose: Pose { position: std::array::from_fn(|i| (min[i] + max[i]) * 0.5), ..Pose::default() },
                ..Stock::default()
            },
            steps: vec![step("pilot", "blank", measure.clone())],
        };
        let plan = twist_drill_plan_at(&scene, 0, "blank", &measure).expect("certified drill");
        assert_eq!(plan.through, through);
        let mut replay = ProcessKernelReplay::new();
        replay_tree(&mut replay, &scene, None).unwrap().require_no_failure().unwrap();

        let obstructing_z = if through { min[2] - 0.001 } else { max[2] + 0.001 };
        scene.steps = vec![step("place-obstruction", "blank", ProcessMeasure::PlaceMember {
            width: 0.004, depth: 0.004, height: 0.001, material: required_material,
            pose: Pose { position: [entry[0] - 0.002, entry[1] - 0.002, obstructing_z], ..Pose::default() },
        })];
        let revised_blank = piece_id("place-obstruction", 0);
        assert!(twist_drill_plan_at(&scene, 1, &revised_blank, &measure).is_err());
    }
}

/// 🔩️ Proves a piloted stepped bore as an actual closed boundary, including the retained through passage.
#[test]
fn pillar_counterbore_boolean_retains_the_pilot_and_exact_annular_removal() {
    use semio_framework_3d_brep_engine::Brep;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️cases/pillar-drill-counterbore.json")).unwrap();
    let radius = fixture["bore"]["radius"].as_f64().unwrap();
    let outer = fixture["cut"]["diameter"].as_f64().unwrap() * 0.5;
    let depth = fixture["cut"]["depth"].as_f64().unwrap();
    let stock: [[f64;3];2] = serde_json::from_value(fixture["stock"].clone()).unwrap();
    let station: [f64;3] = serde_json::from_value(fixture["station"].clone()).unwrap();
    for shift in [[0.0,0.0,0.0],[4.5,-3.2,1.1]] {
        let mut kernel = Brep::new();
        let [width,length,height] = std::array::from_fn(|i|stock[1][i]-stock[0][i]);
        let local = kernel.box_prim_sync(width,length,height).unwrap();
        let origin = std::array::from_fn(|i|stock[0][i]+shift[i]);
        let blank = kernel.translate_sync(&local,origin).unwrap();
        let entry = std::array::from_fn(|i|station[i]+shift[i]);
        let pilot = kernel.top_entry_bore_sync(&blank,entry,radius,origin[2]-0.001,origin[2]-0.002).unwrap();
        kernel.topological_open_bore(pilot.as_str()).expect("certified through pilot");
        let before = kernel.precise_volume_sync(&pilot).unwrap();
        let near_origin = origin.map(|x|-x);
        let work = kernel.translate_sync(&pilot,near_origin).unwrap();
        let approach = fixture["machine"]["approach"].as_f64().unwrap();
        let cutter = kernel.cylinder_prim_sync(outer, depth + approach).unwrap();
        let placed = kernel.translate_sync(&cutter,[entry[0]-origin[0],entry[1]-origin[1],height-depth]).unwrap();
        let result = kernel.compound_cut_sync(&work,&[placed]).expect("exact stepped Boolean");
        kernel.validate_gate_sync(&result).expect("closed stepped boundary");
        let removed = before-kernel.precise_volume_sync(&result).unwrap();
        let expected = std::f64::consts::PI*(outer*outer-radius*radius)*depth;
        assert!((removed-expected).abs()<=1e-12_f64.max(expected*1e-5),"removed {removed:e} expected {expected:e}");
        let x=entry[0]-origin[0]; let y=entry[1]-origin[1];
        let contains=|p|format!("{:?}",kernel.classify_point_sync(&result,p).unwrap());
        assert_eq!(contains([x+(outer+radius)*0.5,y,height-depth*0.5]),"Outside");
        assert_eq!(contains([x+(outer+radius)*0.5,y,height-depth*1.5]),"Inside");
        assert_eq!(contains([x,y,height-depth*1.5]),"Outside");
        assert_eq!(contains([x+outer*1.5,y,height-depth*0.5]),"Inside");
        assert!(kernel.topological_open_bore(result.as_str()).is_none(),"do not reuse an unstepped bore certificate");
    }
}
