#[test]
fn exact_path_cursor_retires_partial_conversion() {
    use semio_framework_value::{AuthoringWallet,RetainedCloneGrant};
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    let mut commands=vec![PathCommand::MoveTo{x:0.0,y:0.0,relative:false}];
    for i in 0..1024 {commands.push(PathCommand::LineTo{x:i as f64,y:1.0,relative:false});}
    let mut cursor=EditableSvgPathCursor::new(commands);assert!(!cursor.advance(53).unwrap());cursor.cancel();
    let stock=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:4096};
    let mut wallet=AuthoringWallet::new(stock,1<<28);let mut retirement=ControlledRetirement::retain(cursor);let mut turns=0;
    while !retirement.terminal_is_empty(){let d=retirement.next_demand(4096).unwrap();let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};let (t,_)=wallet.run_settled(g,1<<20,|e|retirement.step(4096,e)).unwrap().unwrap();t.result.unwrap();turns+=1;assert!(turns<100000);}
    assert!(turns>0); println!("partial cursor retirement turns={turns}");
}

#[test]
fn real_draw_group_and_snapshot_support_controlled_retirement() {
    use semio_framework_value::retirement::RetireOwned;
    assert!(semio_s_artifact_draw_drawing_model::DrawingGroupBody::controlled_retirement_supported());
    assert!(semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot::controlled_retirement_supported());
}
