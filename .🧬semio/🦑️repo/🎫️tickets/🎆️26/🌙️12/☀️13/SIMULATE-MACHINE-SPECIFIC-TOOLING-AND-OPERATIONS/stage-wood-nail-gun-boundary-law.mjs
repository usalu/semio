// Candidate native fixture law; insert only with the boundary owner and mounted neutral case.
export const nativeLaw = `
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
`;
