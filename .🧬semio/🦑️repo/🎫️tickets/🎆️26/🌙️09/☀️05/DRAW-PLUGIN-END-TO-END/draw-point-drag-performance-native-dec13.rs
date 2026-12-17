use semio_s_artifact_draw_drawing_geometry::editing::PathPoint;
use semio_s_artifact_draw_drawing_model::{DrawingLayerNode, PathSegment, create_drawing_path_layer, identity::DrawingIdentity, snapshot::DrawingSnapshot};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_transform::drag_path_points as baseline;
use semio_framework_value_persistent::list::PagedList;
use serde_json::Value;

extern crate semio_os_kernel as protocol;
mod update_path_geometry { pub use semio_s_artifact_draw_drawing_transform::update_path_geometry::*; }

fn target(value: &Value) -> baseline::mutation::DrawingPathPointTarget {
    let point=match value[2].as_str().unwrap() {
        "anchor"=>PathPoint::Anchor,
        "control1"=>PathPoint::Control1,
        "control2"=>PathPoint::Control2,
        _=>panic!("Unknown target"),
    };
    baseline::mutation::DrawingPathPointTarget {
        layer_id:value[0].as_str().unwrap().into(),index:value[1].as_u64().unwrap() as usize,point,
    }
}

fn layer(id: &str, locked: bool) -> DrawingLayerNode {
    let mut node=create_drawing_path_layer(DrawingIdentity::admit(id.into()).unwrap(),id,vec![
        PathSegment::Move{to:[0.0,0.0]},
        PathSegment::Cubic{ctrl1:[1.0,2.0],ctrl2:[3.0,4.0],to:[5.0,6.0]},
        PathSegment::Quad{ctrl:[6.0,7.0],to:[9.0,10.0]},
        PathSegment::Line{to:[10.0,10.0]},
        PathSegment::Cubic{ctrl1:[11.0,12.0],ctrl2:[13.0,14.0],to:[15.0,16.0]},
    ].into());
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut node).locked=locked;
    node
}

fn ordered_groups(fixture: &Value) {
    use staged::mutation::{drag_path_points_layers,group_drag_path_points};
    let document=DrawingSnapshot{layers:vec![layer("x",false),layer("z",false),layer("a",true),layer("é:子",false)].into(),..Default::default()};
    for case in fixture["targets"].as_array().unwrap() {
        let authored=case["targets"].as_array().unwrap();
        let inputs=authored.iter().map(target).collect::<Vec<_>>();
        let targets=PagedList::from(inputs.clone());
        let (groups,duplicate)=group_drag_path_points(&targets);
        let order=case["order"].as_array().unwrap().iter().map(|value|value.as_str().unwrap()).collect::<Vec<_>>();
        let observed=groups.iter().map(|group|group.id.to_string_owner()).collect::<Vec<_>>();
        assert_eq!(observed,order,"{}",case["name"]);
        assert_eq!(duplicate,case["duplicate"].as_bool().unwrap());
        assert_eq!(drag_path_points_layers(&targets),baseline::mutation::drag_path_points_layers(&targets));
        if !duplicate {
            for group in groups {
                let filtered=inputs.iter().filter(|value|&value.layer_id==group.id).map(|value|(value.index,value.point)).collect::<Vec<_>>();
                assert_eq!(group.points.iter().map(|point|(point.index,point.point)).collect::<Vec<_>>(),filtered);
            }
        }
        for [dx,dy] in [[20.0,10.0],[0.0,0.0],[f64::INFINITY,0.0]] {
            let payload=baseline::mutation::DragPathPoints {targets:targets.clone(),dx,dy};
            let old=baseline::diff::diff(&payload,&document);
            let new=staged::diff::diff(&payload,&document);
            assert_eq!(format!("{:?}",old.messages()),format!("{:?}",new.messages()),"{}",case["name"]);
            assert_eq!(format!("{:?}",old.diff()),format!("{:?}",new.diff()),"{}",case["name"]);
            assert_eq!(baseline::inverse::inverse::<DrawingMutation>(&payload,&document).unwrap(),
                       staged::inverse::inverse::<DrawingMutation>(&payload,&document).unwrap());
        }
    }
}

fn coordinate(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

fn delta_laws(fixture: &Value) {
    for case in fixture["move"].as_array().unwrap() {
        let read=|field:&str|[coordinate(&case[field][0]),coordinate(&case[field][1])];
        let expected=case["delta"].is_array().then(||read("delta"));
        assert_eq!(drawing_point_drag_delta(read("start"),read("cursor"),case["constrained"].as_bool().unwrap()),expected,"{}",case["name"]);
    }
}

fn main() {
    let fixture:Value=serde_json::from_slice(&std::fs::read(std::env::args().nth(1).unwrap()).unwrap()).unwrap();
    ordered_groups(&fixture);
    delta_laws(&fixture);
    let list=PagedList::from((0..4096).map(|index| baseline::mutation::DrawingPathPointTarget{layer_id:"x".into(),index,point:PathPoint::Anchor}).collect::<Vec<_>>());
    let time=|mut run:Box<dyn FnMut() + '_>| (0..5).map(|_|{let start=std::time::Instant::now();run();start.elapsed().as_micros()}).min().unwrap();
    let old_us=time(Box::new(|| {
        let list=std::hint::black_box(&list);
        let duplicate=list.iter().enumerate().any(|(index, target)| list.iter().take(index).any(|previous| previous==target));
        assert!(!duplicate);
    }));
    let staged_us=time(Box::new(|| {
        let (groups,duplicate)=staged::mutation::group_drag_path_points(std::hint::black_box(&list));
        assert!(!duplicate && groups[0].points.len()==4096);
    }));
    println!("6 target cases and 6 motion cases passed; 4096 points, baseline duplicate scan {old_us} us, staged grouping and validation {staged_us} us");
    let mut segments=vec![PathSegment::Move{to:[0.0,0.0]}];
    segments.extend((1..32768).map(|index|PathSegment::Line{to:[f64::from(index),0.0]}));
    let path=create_drawing_path_layer(DrawingIdentity::admit("large".into()).unwrap(),"large",segments.into());
    let document=DrawingSnapshot{layers:vec![path].into(),..Default::default()};
    let targets=PagedList::from(vec![baseline::mutation::DrawingPathPointTarget{layer_id:"large".into(),index:32767,point:PathPoint::Anchor}]);
    for dx in [0.0,8.0] {
        let payload=baseline::mutation::DragPathPoints{targets:targets.clone(),dx,dy:0.0};
        let original=baseline::inverse::inverse::<DrawingMutation>(&payload,&document).unwrap();
        let candidate=staged::inverse::inverse::<DrawingMutation>(&payload,&document).unwrap();
        assert_eq!(original,candidate);
        assert_eq!(candidate.len(),usize::from(dx!=0.0));
        let baseline=time(Box::new(||{std::hint::black_box(baseline::inverse::inverse::<DrawingMutation>(&payload,&document).unwrap());}));
        let candidate=time(Box::new(||{std::hint::black_box(staged::inverse::inverse::<DrawingMutation>(&payload,&document).unwrap());}));
        println!("32768-segment inverse, dx={dx}: complete {baseline} us, candidate {candidate} us");
        let original_diff=baseline::diff::diff(&payload,&document);
        let candidate_diff=staged::diff::diff(&payload,&document);
        assert_eq!(original_diff.diff(),candidate_diff.diff());
        assert_eq!(format!("{:?}",original_diff.messages()),format!("{:?}",candidate_diff.messages()));
        let baseline_diff=time(Box::new(||{std::hint::black_box(baseline::diff::diff(&payload,&document));}));
        let candidate_diff=time(Box::new(||{std::hint::black_box(staged::diff::diff(&payload,&document));}));
        println!("32768-segment diff, dx={dx}: complete {baseline_diff} us, candidate {candidate_diff} us");

    }

}
