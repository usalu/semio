use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay,dado_placement_at,replay_tree};
use semio_s_artifact_process_process3d_model::snapshot::{Pose,ProcessMeasure,ProcessStep,ProcessWorkingScene,Stock,StockMaterial,WorkingSolid,piece_id};

/// 🪚️ Fits a full table feed, removes the underside groove and keeps the selected member identity.
#[test]
fn dado_replay_follows_the_certified_selected_stock_and_clear_sweep() {
    let f: serde_json::Value = serde_json::from_str(include_str!("../../../🧫️cases/dado.json")).unwrap();
    let [min,max]: [[f64;3];2] = serde_json::from_value(f["stock"].clone()).unwrap();
    let [width,depth,height] = std::array::from_fn(|axis| max[axis]-min[axis]);
    let timber = StockMaterial::Timber;
    let mut scene = ProcessWorkingScene {
        stock: Stock { id:"board".into(),material:Some(timber),solid:WorkingSolid::Box { width,depth,height },
            pose:Pose { position:std::array::from_fn(|axis| 0.5*(min[axis]+max[axis])),..Pose::default() },..Stock::default() },
        steps:vec![],
    };
    let tool = |key| f["tool"][key].as_f64().unwrap();
    let measure = ProcessMeasure::DadoCut { radius:tool("radius"),width:tool("width"),exposure:tool("exposure"),
        remaining_web:tool("remainingWeb"),travel:tool("travel"),feed:[0.0,0.0],fence:0.0 };
    let pick = [0.2,0.07,max[2]];
    let (placed,plan) = dado_placement_at(&scene,0,"board",measure.clone(),pick).expect("dado placement");
    let step = |id:&str,input:&str,measure| ProcessStep {
        id:id.into(),label:id.into(),input:input.into(),measure,enabled:true,origin:None,
    };
    scene.steps.push(step("groove","board",placed));
    let mut replay = ProcessKernelReplay::new();
    let tree = replay_tree(&mut replay,&scene,None).unwrap();
    tree.require_no_failure().unwrap();
    let leaf = tree.leaves().next().unwrap();
    assert_eq!(tree.leaves().count(),1);
    assert_eq!(leaf.member_id(),Some("board"));
    assert_eq!(leaf.declared_material(),Some(timber));
    assert!((leaf.volume-(width*depth*height-plan.removed_volume)).abs()<1e-12);

    let obstruction = ProcessMeasure::PlaceMember {
        width:0.02,depth:0.004,height:0.004,material:timber,
        pose:Pose { position:[0.15,0.068,-0.008],..Pose::default() },
    };
    scene.steps = vec![step("stop","board",obstruction)];
    assert!(dado_placement_at(&scene,1,&piece_id("stop",0),measure,pick).is_err());
}
