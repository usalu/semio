//! 🌙️ Local and translated native replay of the calibrated edge crescent.
use p3d_slot_boundaries::kernel_shapes::ProcessKernel;
use semio_s_artifact_process_process3d_inferences::{ProcessKernelReplay,biscuit_joiner_plan_at,replay_tree};
use semio_s_artifact_process_process3d_model::snapshot::{Pose,ProcessMeasure,ProcessStep,ProcessWorkingScene,Stock,StockMaterial,WorkingSolid};

#[test]
fn biscuit_joiner_replay_round_edge_and_retained_web(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🧫️cases/biscuit-joiner-crescent.json")).unwrap();
    let [min,max]:[[f64;3];2]=serde_json::from_value(fixture["stock"].clone()).unwrap();
    let datum:[f64;3]=serde_json::from_value(fixture["datum"].clone()).unwrap();
    let dims:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);
    let read=|field:&str|fixture["settings"][field].as_f64().unwrap();
    for shift in [[0.0;3],[5.5,-4.7,2.0]] {
        let shifted=|point:[f64;3]|std::array::from_fn(|i|point[i]+shift[i]);
        let stock=Stock{id:"timber".into(),label:"Timber".into(),solid:WorkingSolid::Box {width:dims[0],depth:dims[1],height:dims[2]},
            pose:Pose {position:shifted(std::array::from_fn(|i|(min[i]+max[i])*0.5)),..Pose::default()},material:Some(StockMaterial::Timber)};
        let mut scene=ProcessWorkingScene{stock,steps:Vec::new()};
        let measure=ProcessMeasure::BiscuitJoinerSlot {
            radius:read("radius"),thickness:read("thickness"),depth:read("depth"),travel:read("travel"),approach:read("approach"),
            edge_web:read("edgeWeb"),bottom_web:read("bottomWeb"),guard_width:read("guardWidth"),guard_depth:read("guardDepth"),
            guard_height:read("guardHeight"),fence_width:read("fenceWidth"),fence_depth:read("fenceDepth"),fence_height:read("fenceHeight"),
            datum:shifted(datum),
        };
        let plan=biscuit_joiner_plan_at(&scene,0,"timber",&measure).unwrap();
        scene.steps.push(ProcessStep{id:"slot".into(),label:"Biscuit slot".into(),input:"timber".into(),enabled:true,origin:None,measure});
        let mut replay=ProcessKernelReplay::new();
        let tree=replay_tree(&mut replay,&scene,None).unwrap();
        tree.require_no_failure().unwrap();
        let leaf=tree.leaves().next().unwrap();
        assert_eq!(tree.leaves().count(),1);
        assert_eq!(leaf.declared_material(),Some(StockMaterial::Timber));
        replay.kernel().validate_gate_sync(&leaf.handle).expect("closed joiner remainder");
        for (point,kind) in [
            ([datum[0],min[1]+0.006,datum[2]],"Outside"),
            ([datum[0]+0.031,min[1]+0.004,datum[2]],"Inside"),
            ([datum[0],min[1]+read("depth")+0.0002,datum[2]],"Inside"),
            ([datum[0],min[1]+0.006,datum[2]+read("thickness")*0.5+0.001],"Inside"),
        ] {
            assert_eq!(format!("{:?}",replay.kernel().classify_point_sync(&leaf.handle,shifted(point)).unwrap()),kind);
        }
        let volume:f64=dims.into_iter().product();
        assert!((leaf.volume-volume+plan.volume).abs()<2e-10);
        let mut foil=scene.steps.pop().unwrap();
        let ProcessMeasure::BiscuitJoinerSlot {datum,..}=&mut foil.measure else{panic!("typed biscuit measure")};
        datum[0]=shift[0]+0.01;
        assert!(biscuit_joiner_plan_at(&scene,0,"timber",&foil.measure).is_err());
        scene.steps.push(foil);
        let tree=replay_tree(&mut replay,&scene,None).unwrap();
        assert!(tree.require_no_failure().is_err());
    }
}

/// 🪵️ Confirms a stock-top blind box subtraction retains the floor and exterior at local and translated positions.
#[test]
fn mortiser_box_boundary_is_closed_and_conserves_material(){
 use semio_framework_3d_brep_engine::Brep;
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🧫️cases/hollow-chisel-mortiser.json")).unwrap();
 let [min,max]:[[f64;3];2]=serde_json::from_value(fixture["stock"].clone()).unwrap();let datum:[f64;3]=serde_json::from_value(fixture["datum"].clone()).unwrap();let dims:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);let width=fixture["cut"]["width"].as_f64().unwrap();let length=fixture["cut"]["length"].as_f64().unwrap();let depth=fixture["cut"]["depth"].as_f64().unwrap();let volume=width*length*depth;
 for shift in [[0.0;3],[4.1,-3.2,1.3]] {
  let mut kernel=Brep::new();let blank=kernel.box_prim_sync(dims[0],dims[1],dims[2]).unwrap();let extra=fixture["machine"]["approach"].as_f64().unwrap();
  let tool=kernel.box_prim_sync(length,width,depth+extra).unwrap();let low=[datum[0]-min[0],datum[1]-min[1]-width*0.5,dims[2]-depth];let tool=kernel.translate_sync(&tool,low).unwrap();let cut=kernel.compound_cut_sync(&blank,&[tool]).expect("exact blind mortise Boolean");kernel.validate_gate_sync(&cut).expect("closed blind mortise");let actual=kernel.precise_volume_sync(&blank).unwrap()-kernel.precise_volume_sync(&cut).unwrap();assert!((actual-volume).abs()<1e-12_f64.max(volume*1e-5),"removed {actual:e}, expected {volume:e}");
  let moved=kernel.translate_sync(&cut,std::array::from_fn(|i|min[i]+shift[i])).unwrap();kernel.validate_gate_sync(&moved).unwrap();let classify=|p:[f64;3]|format!("{:?}",kernel.classify_point_sync(&moved,std::array::from_fn(|i|p[i]+shift[i])).unwrap());let x=datum[0]+length*0.5;let y=datum[1];assert_eq!(classify([x,y,datum[2]-depth*0.5]),"Outside");assert_eq!(classify([x,y,datum[2]-depth-0.01]),"Inside");assert_eq!(classify([x,y+width*0.5+0.01,datum[2]-depth*0.5]),"Inside");assert_eq!(classify([datum[0]-0.01,y,datum[2]-depth*0.5]),"Inside");
 }
}

/// 🪵️ Replays the certified timber mortise and refuses changed fixture contact.
#[test]
fn hollow_mortiser_replays_selected_timber_and_refuses_bad_fixture(){
 use semio_s_artifact_process_process3d_inferences::hollow_chisel_mortise_placement_at;
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🧫️cases/hollow-chisel-mortiser.json")).unwrap();let [min,max]:[[f64;3];2]=serde_json::from_value(fixture["stock"].clone()).unwrap();let datum:[f64;3]=serde_json::from_value(fixture["datum"].clone()).unwrap();let [table,fence,clamp]:[[[f64;3];2];3]=["table","fence","clamp"].map(|key|serde_json::from_value(fixture["machine"][key].clone()).unwrap());let dims:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);let cut=|key:&str|fixture["cut"][key].as_f64().unwrap();let tool=|key:&str|fixture["machine"][key].as_f64().unwrap();
 for shift in [[0.0;3],[4.1,-3.2,1.3]] {let shifted=|p:[f64;3]|std::array::from_fn(|i|p[i]+shift[i]);let bounds=|b:[[f64;3];2]|b.map(shifted);let table=bounds(table);let fence=bounds(fence);let clamp=bounds(clamp);
  let stock=Stock{id:"timber".into(),label:"Timber".into(),solid:WorkingSolid::Box{width:dims[0],depth:dims[1],height:dims[2]},pose:Pose{position:shifted(std::array::from_fn(|i|(min[i]+max[i])*0.5)),..Pose::default()},material:Some(StockMaterial::Timber)};let mut scene=ProcessWorkingScene{stock,steps:Vec::new()};
  let measure=ProcessMeasure::HollowChiselMortise{width:cut("width"),length:cut("length"),depth:cut("depth"),chisel_side:tool("chiselSide"),chisel_inner:tool("chiselInner"),chisel_length:tool("chiselLength"),auger_diameter:tool("augerDiameter"),auger_length:tool("augerLength"),pilot_inset:tool("pilotInset"),tip_height:tool("tipHeight"),stroke:tool("stroke"),approach:tool("approach"),index_travel:tool("indexTravel"),min_web:tool("minWeb"),min_edge:tool("minEdge"),head_size:serde_json::from_value(fixture["machine"]["headSize"].clone()).unwrap(),head_bottom_offset:tool("headBottomOffset"),datum:shifted(datum),table_min:table[0],table_max:table[1],fence_min:fence[0],fence_max:fence[1],clamp_min:clamp[0],clamp_max:clamp[1]};
  let (measure,plan)=hollow_chisel_mortise_placement_at(&scene,0,"timber",measure,shifted(datum)).unwrap();let mut bad=measure.clone();let ProcessMeasure::HollowChiselMortise{fence_max,..}=&mut bad else{unreachable!()};fence_max[1]-=0.01;assert!(hollow_chisel_mortise_placement_at(&scene,0,"timber",bad,shifted(datum)).is_err());
  scene.steps.push(ProcessStep{id:"mortise".into(),label:"Mortise".into(),input:"timber".into(),enabled:true,origin:None,measure});let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&scene,None).unwrap();tree.require_no_failure().unwrap();let leaf=tree.leaves().next().unwrap();assert_eq!(tree.leaves().count(),1);assert_eq!(leaf.declared_material(),Some(StockMaterial::Timber));replay.kernel().validate_gate_sync(&leaf.handle).expect("closed mortise remainder");assert!((leaf.volume-dims.into_iter().product::<f64>()+plan.removed_volume).abs()<2e-10);
  let p=[datum[0]+cut("length")*0.5,datum[1],datum[2]-cut("depth")*0.5];assert_eq!(format!("{:?}",replay.kernel().classify_point_sync(&leaf.handle,shifted(p)).unwrap()),"Outside");let p=[p[0],p[1],datum[2]-cut("depth")-0.01];assert_eq!(format!("{:?}",replay.kernel().classify_point_sync(&leaf.handle,shifted(p)).unwrap()),"Inside");
 }
}

/// 🔩️ Builds a real pilot, displaced timber and distinct socketed screw, then checks conservation and separation.
#[test]
fn wood_screw_ideal_displacement_has_closed_separate_solids(){
 use semio_framework_3d_brep_engine::Brep;
 use semio_s_artifact_process_process3d_machine_planning::{cut_shapes::ideal_screw_solids,wood_screw_gun::Screw};
 let f:serde_json::Value=serde_json::from_str(include_str!("../../../🧫️cases/wood-screw-gun.json")).unwrap();let [min,max]:[[f64;3];2]=serde_json::from_value(f["stock"].clone()).unwrap();let datum:[f64;3]=serde_json::from_value(f["datum"].clone()).unwrap();let dims:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);let n=|section:&str,key:&str|f[section][key].as_f64().unwrap();let s=Screw{shaft_radius:n("screw","shaftRadius"),length:n("screw","length"),tip_length:n("screw","tipLength"),head_radius:n("screw","headRadius"),head_depth:n("screw","headDepth"),socket_radius:n("screw","socketRadius"),socket_depth:n("screw","socketDepth")};
 for shift in [[0.0;3],[4.1,-3.2,1.3]] {let mut kernel=Brep::new();let stock=kernel.box_prim_sync(dims[0],dims[1],dims[2]).unwrap();let entry=[datum[0]-min[0],datum[1]-min[1],dims[2]];let pilot=kernel.top_entry_bore_sync(&stock,entry,n("pilot","radius"),dims[2]-n("pilot","depth"),dims[2]-n("pilot","tipDepth")).expect("certified blind pilot boundary");kernel.validate_gate_sync(&pilot).expect("closed pilot");
  let (outer,screw)=ideal_screw_solids(&mut kernel,s).expect("ideal outer and socketed screw");kernel.validate_gate_sync(&outer).expect("closed screw envelope");kernel.validate_gate_sync(&screw).expect("closed socketed screw");let expected=|key:&str|f["expected"][key].as_f64().unwrap();let check=|actual:f64,expected:f64|assert!((actual-expected).abs()<1e-12_f64.max(expected*1e-5),"actual {actual:e}, expected {expected:e}");check(kernel.precise_volume_sync(&outer).unwrap(),expected("outerVolume"));check(kernel.precise_volume_sync(&screw).unwrap(),expected("screwVolume"));
  let place=[entry[0],entry[1],dims[2]-s.length];let cutter=kernel.translate_sync(&outer,place).unwrap();let fastener=kernel.translate_sync(&screw,place).unwrap();let wood=kernel.compound_cut_sync(&pilot,&[cutter]).expect("ideal wood displacement");kernel.validate_gate_sync(&wood).expect("closed displaced timber");let removed=kernel.precise_volume_sync(&pilot).unwrap()-kernel.precise_volume_sync(&wood).unwrap();check(removed,expected("displacedVolume"));
  let offset=std::array::from_fn(|i|min[i]+shift[i]);let wood=kernel.translate_sync(&wood,offset).unwrap();let fastener=kernel.translate_sync(&fastener,offset).unwrap();kernel.validate_gate_sync(&fastener).expect("translated screw retains outward closed shell");
  let point=|local:[f64;3]|std::array::from_fn(|i|local[i]+offset[i]);let classification=|shape:&_,p|format!("{:?}",kernel.classify_point_sync(shape,point(p)).unwrap());let head_mid=(s.head_radius+s.shaft_radius)*0.5;let probes=[(dims[2]-s.length+s.tip_length*0.5,s.shaft_radius*0.25,s.shaft_radius*0.9),(dims[2]-s.head_depth-0.01,s.shaft_radius*0.75,s.shaft_radius*1.3),(dims[2]-s.head_depth*0.5,(s.socket_radius+head_mid)*0.5,(head_mid+s.head_radius)*0.5)];for(z,inside,outside)in probes{let inner=[entry[0]+inside,entry[1],z];let outside_point=[entry[0]+outside,entry[1],z];let exterior=format!("{:?}",kernel.classify_point_sync(&outer,[inside,0.0,z-(dims[2]-s.length)]).unwrap());assert_eq!(classification(&fastener,inner),"Inside","z={z:e} radius={inside:e} shift={shift:?} original exterior={exterior}");assert_eq!(classification(&wood,inner),"Outside","inner z={z:e}");assert_eq!(classification(&fastener,outside_point),"Outside","outer z={z:e}");assert_eq!(classification(&wood,outside_point),"Inside","outer wood z={z:e}");}assert_eq!(classification(&fastener,[entry[0],entry[1],dims[2]-s.socket_depth*0.5]),"Outside");assert_eq!(classification(&fastener,[entry[0],entry[1],dims[2]-s.head_depth-0.01]),"Inside");assert_eq!(classification(&wood,[entry[0],entry[1],dims[2]-s.head_depth-0.01]),"Outside");assert_eq!(classification(&wood,[entry[0]+s.head_radius+0.01,entry[1],dims[2]-s.head_depth-0.01]),"Inside");
 }
}

/// 🔩️ Derives a blind pilot only from the closed replayed timber drill, then retains separate screw and displaced wood.
#[test]
fn wood_screw_replays_only_the_selected_certified_blind_pilot(){
 use semio_s_artifact_process_process3d_inferences::wood_screw_gun_placement_at;
 use semio_s_artifact_process_process3d_model::snapshot::piece_id;
 let f:serde_json::Value=serde_json::from_str(include_str!("../../../🧫️cases/wood-screw-gun.json")).unwrap();let [min,max]:[[f64;3];2]=serde_json::from_value(f["stock"].clone()).unwrap();let datum:[f64;3]=serde_json::from_value(f["datum"].clone()).unwrap();let dims:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);let n=|section:&str,key:&str|f[section][key].as_f64().unwrap();let vector=|key:&str|serde_json::from_value::<[f64;3]>(f["driver"][key].clone()).unwrap();let table:[[f64;3];2]=serde_json::from_value(f["driver"]["table"].clone()).unwrap();let clamp:[[f64;3];2]=serde_json::from_value(f["driver"]["clamp"].clone()).unwrap();
 for shift in [[0.0;3],[4.1,-3.2,1.3]] {let moved=|p:[f64;3]|std::array::from_fn(|i|p[i]+shift[i]);let table=table.map(moved);let clamp=clamp.map(moved);let stock=Stock{id:"timber".into(),label:"Timber".into(),solid:WorkingSolid::Box{width:dims[0],depth:dims[1],height:dims[2]},pose:Pose{position:moved(std::array::from_fn(|i|(min[i]+max[i])*0.5)),..Pose::default()},material:Some(StockMaterial::Timber)};let pilot=ProcessMeasure::TwistDrill{radius:n("pilot","radius"),point_angle:2.0*(n("pilot","radius")/(n("pilot","tipDepth")-n("pilot","depth"))).atan(),fluted_depth:0.07,stroke:0.08,bore_depth:n("pilot","depth"),remaining_web:0.01,clearance:0.001,through:false,required_material:StockMaterial::Timber,pose:Pose{position:moved(datum),..Pose::default()}};let mut scene=ProcessWorkingScene{stock,steps:vec![ProcessStep{id:"pilot".into(),label:"Pilot".into(),input:"timber".into(),enabled:true,origin:None,measure:pilot}]};let input=piece_id("pilot",0);
  let measure=ProcessMeasure::ScrewGunDrive{shaft_radius:n("screw","shaftRadius"),length:n("screw","length"),tip_length:n("screw","tipLength"),head_radius:n("screw","headRadius"),head_depth:n("screw","headDepth"),socket_radius:n("screw","socketRadius"),socket_depth:n("screw","socketDepth"),bit_radius:n("driver","bitRadius"),bit_engagement:n("driver","bitEngagement"),bit_length:n("driver","bitLength"),nose_radius:n("driver","noseRadius"),nose_length:n("driver","noseLength"),approach:n("driver","approach"),body_size:vector("bodySize"),body_offset:vector("bodyOffset"),handle_size:vector("handleSize"),handle_offset:vector("handleOffset"),min_web:n("driver","minWeb"),min_edge:n("driver","minEdge"),datum:moved(datum),table_min:table[0],table_max:table[1],clamp_min:clamp[0],clamp_max:clamp[1]};
  assert!(wood_screw_gun_placement_at(&scene,0,"timber",measure.clone(),moved(datum)).is_err());let(measure,plan)=wood_screw_gun_placement_at(&scene,1,&input,measure,moved(datum)).expect("closed replayed blind pilot");scene.steps.push(ProcessStep{id:"screw".into(),label:"Screw".into(),input:input.clone(),enabled:true,origin:None,measure:measure.clone()});let mut replay=ProcessKernelReplay::new();let tree=replay_tree(&mut replay,&scene,None).unwrap();tree.require_no_failure().unwrap();let leaves:Vec<_>=tree.leaves().collect();assert_eq!(leaves.len(),2);let wood=leaves.iter().find(|p|p.id==piece_id("screw",0)).unwrap();let screw=leaves.iter().find(|p|p.id==piece_id("screw",1)).unwrap();assert_eq!(wood.declared_material(),Some(StockMaterial::Timber));assert!((screw.volume-plan.screw_volume).abs()<1e-12);replay.kernel().validate_gate_sync(&wood.handle).unwrap();replay.kernel().validate_gate_sync(&screw.handle).unwrap();let prior=replay_tree(&mut replay,&scene,Some(1)).unwrap();prior.require_no_failure().unwrap();assert_eq!(prior.leaves().count(),1);let again=replay_tree(&mut replay,&scene,None).unwrap();again.require_no_failure().unwrap();assert_eq!(again.leaves().count(),2);
  scene.steps.pop();scene.steps.push(ProcessStep{id:"move".into(),label:"Move".into(),input:input.clone(),enabled:true,origin:None,measure:ProcessMeasure::MoveMember{offset:[0.01,0.0,0.0]}});assert!(wood_screw_gun_placement_at(&scene,2,&piece_id("move",0),measure.clone(),moved(datum)).is_err());scene.steps.pop();scene.steps[0].enabled=false;assert!(wood_screw_gun_placement_at(&scene,1,&input,measure,moved(datum)).is_err());
 }
}

/// 🕳️ Measures the same pointed pilot in its original and translated stock frames.
#[test]
fn blind_pilot_volume_is_translation_invariant(){
 use semio_framework_3d_brep_engine::Brep;
 let f:serde_json::Value=serde_json::from_str(include_str!("../../../🧫️cases/wood-screw-gun.json")).unwrap();
 let [min,max]:[[f64;3];2]=serde_json::from_value(f["stock"].clone()).unwrap();let datum:[f64;3]=serde_json::from_value(f["datum"].clone()).unwrap();
 let d:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);let r=f["pilot"]["radius"].as_f64().unwrap();let depth=f["pilot"]["depth"].as_f64().unwrap();let tip=f["pilot"]["tipDepth"].as_f64().unwrap();
 let expected=std::f64::consts::PI*r*r*(depth+(tip-depth)/3.0);let tolerance=1e-12_f64.max(expected*1e-5);let mut observations=Vec::new();
 for shift in [[0.0;3],[4.1,-3.2,1.3]]{
  let origin=std::array::from_fn(|i|min[i]+shift[i]);let entry=std::array::from_fn(|i|datum[i]+shift[i]);let mut kernel=Brep::new();
  let blank=kernel.box_prim_sync(d[0],d[1],d[2]).unwrap();let world=kernel.translate_sync(&blank,origin).unwrap();
  let cut=kernel.top_entry_bore_sync(&world,entry,r,entry[2]-depth,entry[2]-tip).unwrap();kernel.validate_gate_sync(&cut).unwrap();
  let world_removed=kernel.precise_volume_sync(&world).unwrap()-kernel.precise_volume_sync(&cut).unwrap();
  let local_blank=kernel.translate_sync(&world,origin.map(|x|-x)).unwrap();let local_cut=kernel.translate_sync(&cut,origin.map(|x|-x)).unwrap();
  let local_removed=kernel.precise_volume_sync(&local_blank).unwrap()-kernel.precise_volume_sync(&local_cut).unwrap();
  observations.push((shift,world_removed,local_removed));
 }
 assert!(observations.iter().all(|(_,_,local)|(*local-expected).abs()<=tolerance),"expected {expected:e}, tolerance {tolerance:e}, observations {observations:?}");
}


/// 🔨 Checks exact board/backing displacement and a distinct seated nail in two world frames.
#[test]
fn nail_gun_displaces_two_distinct_timber_members() {
    use semio_framework_3d_brep_engine::Brep;
    use semio_s_artifact_process_process3d_machine_planning::{cut_shapes::ideal_nail_displacement, wood_nail_gun_contact::{self, Nail, Tool, Hold}};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧫️cases/wood-nail-gun-contact.json")).unwrap();
    let bounds = |section:&str, key:&str| -> [[f64;3];2] { serde_json::from_value(fixture[section][key].clone()).unwrap() };
    let v = |section:&str, key:&str| fixture[section][key].as_f64().unwrap();
    let arr = |section:&str, key:&str| -> [f64;3] { serde_json::from_value(fixture[section][key].clone()).unwrap() };
    let nail = Nail { radius:v("nail","radius"), length:v("nail","length"), tip_length:v("nail","tipLength"), head_radius:v("nail","headRadius"), head_height:v("nail","headHeight") };
    let tool = Tool { nose_radius:v("machine","noseRadius"), nose_opening_radius:v("machine","noseOpeningRadius"), nose_height:v("machine","noseHeight"), contact_travel:v("machine","contactTravel"), approach:v("machine","approach"), minimum_edge:v("machine","minimumEdge"), minimum_bottom_web:v("machine","minimumBottomWeb"), body_size:arr("machine","bodySize"), body_offset:arr("machine","bodyOffset"), handle_size:arr("machine","handleSize"), handle_offset:arr("machine","handleOffset"), magazine_size:arr("machine","magazineSize"), magazine_offset:arr("machine","magazineOffset") };
    let source_board=bounds("board","bounds"); let source_back=bounds("backing","bounds");
    let source_datum: [f64;3] = serde_json::from_value(fixture["datum"].clone()).unwrap();
    for shift in [[0.0;3], [4.1,-3.3,1.3]] {
        let move_point=|p:[f64;3]| std::array::from_fn(|i| p[i]+shift[i]);
        let move_bounds=|b:[[f64;3];2]| [move_point(b[0]),move_point(b[1])];
        let board=move_bounds(source_board); let back=move_bounds(source_back); let datum=move_point(source_datum);
        let hold=Hold { table:move_bounds(bounds("fixture","table")), clamp:move_bounds(bounds("fixture","clamp")), contact_depressed:true, trigger_intent:true };
        let plan=wood_nail_gun_contact::plan(board,back,true,true,datum,nail,tool,hold,&[]).unwrap();
        let mut kernel=Brep::new();
        let box_at=|kernel:&mut Brep,b:[[f64;3];2]| {
            let d=std::array::from_fn::<_,3,_>(|i|b[1][i]-b[0][i]);
            let primitive=kernel.box_prim_sync(d[0],d[1],d[2]).unwrap();
            let placed=kernel.translate_sync(&primitive,b[0]).unwrap();
            kernel.dispose_sync(&primitive); placed
        };
        let board_shape=box_at(&mut kernel,board); let back_shape=box_at(&mut kernel,back);
        let (board_cut,back_cut,nail_shape)=ideal_nail_displacement(&mut kernel,&board_shape,&back_shape,board,back,datum,nail,&plan).expect("exact displaced members");
        for shape in [&board_cut,&back_cut,&nail_shape] { kernel.validate_gate_sync(shape).unwrap(); }
        let close=|a:f64,b:f64| assert!((a-b).abs()<=1e-12_f64.max(b.abs()*1e-5),"{a:e} != {b:e}");
        close(kernel.precise_volume_sync(&board_shape).unwrap()-kernel.precise_volume_sync(&board_cut).unwrap(),plan.board_cavity);
        close(kernel.precise_volume_sync(&back_shape).unwrap()-kernel.precise_volume_sync(&back_cut).unwrap(),plan.backing_cavity);
        close(kernel.precise_volume_sync(&nail_shape).unwrap(),plan.nail_volume);
        let classify=|shape:&_,p:[f64;3]|format!("{:?}",kernel.classify_point_sync(shape,move_point(p)).unwrap());
        let probe=[(source_datum[2]-(source_board[1][2]-source_board[0][2])*0.5,nail.radius*0.5,nail.radius*1.5,&board_cut),
                   (source_board[0][2]-0.01,nail.radius*0.5,nail.radius*1.5,&back_cut),
                   (source_datum[2]-nail.length+nail.tip_length*0.5,nail.radius*0.25,nail.radius*0.75,&back_cut)];
        for(z,inner,outer,timber)in probe {
            let inside=[source_datum[0]+inner,source_datum[1],z];let outside=[source_datum[0]+outer,source_datum[1],z];
            assert_eq!(classify(&nail_shape,inside),"Inside");assert_eq!(classify(timber,inside),"Outside");
            assert_eq!(classify(&nail_shape,outside),"Outside");assert_eq!(classify(timber,outside),"Inside");
        }
        assert_eq!(classify(&nail_shape,[source_datum[0],source_datum[1],source_datum[2]-nail.length*0.5]),"Inside");
        assert_eq!(classify(&board_cut,[source_datum[0],source_datum[1],source_datum[2]-0.01]),"Outside");
        assert_eq!(classify(&back_cut,[source_datum[0],source_datum[1],source_board[0][2]-0.01]),"Outside");
    }
}


/// 🔨️ Replays and undoes an atomic two-timber nail operation without duplicate leaves.
#[test]
fn nail_gun_replay_consumes_both_inputs_and_undo_restores_them() {
    use semio_s_artifact_process_process3d_model::snapshot::piece_id;
    let f:serde_json::Value=serde_json::from_str(include_str!("../../../🧫️cases/wood-nail-gun-contact.json")).unwrap();
    let bounds=|section:&str,key:&str|serde_json::from_value::<[[f64;3];2]>(f[section][key].clone()).unwrap();
    let n=|section:&str,key:&str|f[section][key].as_f64().unwrap();
    let v=|section:&str,key:&str|serde_json::from_value::<[f64;3]>(f[section][key].clone()).unwrap();
    let back=bounds("backing","bounds");let board=bounds("board","bounds");let datum: [f64;3]=serde_json::from_value(f["datum"].clone()).unwrap();
    let table=bounds("fixture","table");let clamp=bounds("fixture","clamp");
    let dims=|b:[[f64;3];2]|std::array::from_fn::<_,3,_>(|i|b[1][i]-b[0][i]);
    for shift in [[0.0;3],[4.1,-3.3,1.3]] {
        let move_point=|p:[f64;3]|std::array::from_fn(|i|p[i]+shift[i]);
        let d=dims(back);let bd=dims(board);
        let stock=Stock {id:"back".into(),label:"Backing".into(),solid:WorkingSolid::Box {width:d[0],depth:d[1],height:d[2]},pose:Pose {position:move_point(std::array::from_fn(|i|(back[0][i]+back[1][i])*0.5)),..Pose::default()},material:Some(StockMaterial::Timber)};
        let place=ProcessStep {id:"place".into(),label:"Board".into(),input:"back".into(),enabled:true,origin:None,measure:ProcessMeasure::PlaceMember {width:bd[0],depth:bd[1],height:bd[2],material:StockMaterial::Timber,pose:Pose {position:move_point(board[0]),..Pose::default()}}};
        let measure=ProcessMeasure::NailGunContact {
            radius:n("nail","radius"),length:n("nail","length"),tip_length:n("nail","tipLength"),head_radius:n("nail","headRadius"),head_height:n("nail","headHeight"),
            nose_radius:n("machine","noseRadius"),nose_opening_radius:n("machine","noseOpeningRadius"),nose_height:n("machine","noseHeight"),contact_travel:n("machine","contactTravel"),approach:n("machine","approach"),minimum_edge:n("machine","minimumEdge"),minimum_bottom_web:n("machine","minimumBottomWeb"),
            body_size:v("machine","bodySize"),body_offset:v("machine","bodyOffset"),handle_size:v("machine","handleSize"),handle_offset:v("machine","handleOffset"),magazine_size:v("machine","magazineSize"),magazine_offset:v("machine","magazineOffset"),
            backing_input:piece_id("place",0),datum:move_point(datum),table_min:move_point(table[0]),table_max:move_point(table[1]),clamp_min:move_point(clamp[0]),clamp_max:move_point(clamp[1]),contact_depressed:true,trigger_intent:true
        };
        let nail=ProcessStep {id:"nail".into(),label:"Nail".into(),input:piece_id("place",1),enabled:true,origin:None,measure};
        let mut scene=ProcessWorkingScene {stock,steps:vec![place,nail]};
        let mut replay=ProcessKernelReplay::new();
        let prior=replay_tree(&mut replay,&scene,Some(1)).unwrap();prior.require_no_failure().unwrap();
        let before:Vec<_>=prior.leaves().map(|p|p.id.clone()).collect();assert_eq!(before.len(),2);
        let done=replay_tree(&mut replay,&scene,None).unwrap();done.require_no_failure().unwrap();
        let leaves:Vec<_>=done.leaves().collect();assert_eq!(leaves.len(),3);
        for index in 0..3 {assert_eq!(leaves.iter().filter(|p|p.id==piece_id("nail",index)).count(),1);}
        let undone=replay_tree(&mut replay,&scene,Some(1)).unwrap();undone.require_no_failure().unwrap();
        let undo_ids:Vec<_>=undone.leaves().map(|p|p.id.clone()).collect();assert_eq!(undo_ids.len(),2);for id in before {assert!(undo_ids.contains(&id));}
        let ProcessMeasure::NailGunContact {trigger_intent,..}=&mut scene.steps[1].measure else {unreachable!()};
        *trigger_intent=false;
        let failed=replay_tree(&mut replay,&scene,None).unwrap();assert!(failed.require_no_failure().is_err());
        let remaining:Vec<_>=failed.leaves().map(|p|p.id.clone()).collect();assert_eq!(remaining.len(),2);
        assert!(remaining.contains(&piece_id("place",0)));assert!(remaining.contains(&piece_id("place",1)));
        scene.steps[1].enabled=false;
        let disabled=replay_tree(&mut replay,&scene,None).unwrap();disabled.require_no_failure().unwrap();assert_eq!(disabled.leaves().count(),2);
    }
}

