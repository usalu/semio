export const replayLaw = `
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
`;
