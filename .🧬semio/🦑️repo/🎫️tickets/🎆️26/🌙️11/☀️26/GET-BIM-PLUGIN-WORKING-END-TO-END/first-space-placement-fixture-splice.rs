// 🏠️ Insert at the Lighting continuation marker before retiring its receipt.
{
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::OriginalRectangularBoundedSpace;
    use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::OriginalWallShapes;
    let mut room_shapes=OriginalWallShapes::default();
    assert!((0..(1<<24)).any(|_| caller.turn(one,|cx| {
        basin_turn_budget(cx)?; Ok(room_shapes.step(&read,revision,cx))
    }).expect("Space wall shapes turn").expect("Space wall shapes")));
    let mut first_space=OriginalRectangularBoundedSpace::default();
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {
        basin_turn_budget(cx)?; Ok(first_space.step(&read,revision,0,&levels,&room_shapes,cx))
    }).expect("Space proof turn").expect("Space proof")));
    let planes=basin_turns!(cx,first_space.planes_step(&read,revision,0,cx)).expect("Space planes");
    for (a,b) in planes.into_iter().zip([5.5,2.4]) {assert!((a-b).abs()<1e-10);}
    for (index,expected) in [[0.17,7.83],[0.17,0.17],[9.83,0.17],[9.83,7.83]].into_iter().enumerate() {
        let point=basin_turns!(cx,first_space.point_step(&read,revision,0,index,cx)).expect("Space corner");
        for (a,b) in point.into_iter().zip(expected) {assert!((a-b).abs()<1e-9);}
    }
    let mut space_placement=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().first_space_placement_issued(
        &read,revision,lighting.as_ref().unwrap(),&first_space,&mut space_placement,cx)),Some(2322));
    // Continue space profile here before retiring first_space and space_placement.
    retire_sweep_states!(space_placement,first_space);
    while !room_shapes.terminal_is_empty() {caller.retirement_turn(grant,|cx| Ok(room_shapes.close_step(cx)))
        .expect("Space shapes close turn").expect("Space shapes close");}
}
