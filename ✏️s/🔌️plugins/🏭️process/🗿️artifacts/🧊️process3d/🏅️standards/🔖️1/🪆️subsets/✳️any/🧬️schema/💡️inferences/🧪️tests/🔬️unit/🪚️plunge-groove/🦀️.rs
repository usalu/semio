use p3d_slot_boundaries::kernel_shapes::annular_drill_tolerance;
use super::plunge_groove::*;
use semio_framework_3d_brep_engine::Brep;

/// 🧪️ Proves the rotated stopped cut has a closed remainder and an intact web.
#[test]
fn circular_plunge_cuts_both_curved_ends_without_breakthrough() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️cases/plunge-groove.json")).unwrap();
    let bounds:[[f64;3];2]=serde_json::from_value(fixture["stock"].clone()).unwrap();
    let number=|key|fixture["tool"][key].as_f64().unwrap();
    let tool=PlungeTool{radius:number("radius"),kerf:number("kerf"),depth:number("depth"),min_web:number("minWeb"),travel:number("travel")};
    let tolerance=annular_drill_tolerance();
    for row in fixture["tests"].as_array().unwrap() {
        let id=row["id"].as_str().unwrap();
        let picks:[[_;3];2]=["start","end"].map(|key|serde_json::from_value(row[key].clone()).unwrap());
        let expected=fixture["expected"]["fits"].as_array().unwrap().iter().any(|entry|entry.as_str()==Some(id));
        let plan=plan_plunge_groove(bounds,row["timber"].as_bool().unwrap(),tool,picks,tolerance);
        assert_eq!(plan.is_some(),expected,"{id}");
        let Some(plan)=plan else {continue;};
        let [lo,hi]=bounds;
        let mut kernel=Brep::new();
        let local=kernel.box_prim_sync(hi[0]-lo[0],hi[1]-lo[1],hi[2]-lo[2]).unwrap();
        let blank=kernel.translate_sync(&local,lo).unwrap();
        let cut=plunge_shape(&mut kernel,&blank,&plan,tool).expect("exact native stopped groove");
        let removed=kernel.volume_sync(&blank).unwrap()-kernel.volume_sync(&cut).unwrap();
        assert!((removed-plan.removed_volume).abs()<plan.removed_volume*0.005);
        let [x,y,z]=picks[0];
        let class=|p|format!("{:?}",kernel.classify_point_sync(&cut,p).unwrap());
        assert_eq!(class([x,y,z-tool.depth/2.0]),"Outside");
        assert_eq!(class([x,y,z-tool.depth*1.5]),"Inside");
        assert_eq!(class([x,y+tool.kerf*2.0,z-tool.depth/2.0]),"Inside");
        let [dx,dy]=[picks[1][0]-x,picks[1][1]-y];
        let length=dx.hypot(dy);
        for ([a,b,_],sense) in [(picks[0],-1.0),(picks[1],1.0)] {
            let corner=[a+sense*0.75*plan.chord*dx/length,b+sense*0.75*plan.chord*dy/length];
            assert_eq!(class([corner[0],corner[1],z-0.001]),"Outside");
            assert_eq!(class([corner[0],corner[1],z-0.006]),"Inside");
        }
    }
}

/// 🚧️ Separates horizontal blade feed from the upper plunge and retraction envelope.
#[test]
fn circular_plunge_checks_both_vertical_travels() {
    let contract:serde_json::Value=serde_json::from_str(include_str!("../../🧫️cases/plunge-groove.json")).unwrap();
    let bounds:[[f64;3];2]=serde_json::from_value(contract["stock"].clone()).unwrap();
    let setting=|key|contract["tool"][key].as_f64().unwrap();
    let tool=PlungeTool{radius:setting("radius"),kerf:setting("kerf"),depth:setting("depth"),min_web:setting("minWeb"),travel:setting("travel")};
    let setup=&contract["tests"][0];
    let picks=["start","end"].map(|key|serde_json::from_value(setup[key].clone()).unwrap());
    let plan=plan_plunge_groove(bounds,true,tool,picks,annular_drill_tolerance()).unwrap();
    for row in contract["clearance"].as_array().unwrap() {
        let obstacles:Vec<[[f64;3];2]>=serde_json::from_value(row["occupied"].clone()).unwrap();
        assert_eq!(plunge_travel_is_clear(&plan,tool,obstacles),row["clear"].as_bool().unwrap(),"{}",row["id"]);
    }
}
