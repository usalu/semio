// 🪑️ Private geometry fixture splice: run while read, revision, levels,
// caller, one, grant, basin_turn_budget and basin_turns are still in scope.
{
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::{
        OriginalFamilyCuboidSource,OriginalFreeComponentSource,OriginalMultiCuboidComponentWeld,
    };
    let mut chair_place=OriginalFreeComponentSource::default();
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {
        basin_turn_budget(cx)?;
        Ok(chair_place.step(&read,revision,3,&levels,cx))
    }).expect("Chair placement turn").expect("Chair placement")));
    let placement=basin_turns!(cx,chair_place.placement_step(&read,revision,3,cx)).expect("Chair frame");
    assert_eq!(placement.position,[5.3,5.2,0.0]);
    assert_eq!(placement.yaw,0.0);
    assert!(!placement.mirrored);
    let mut chair_source=OriginalFamilyCuboidSource::default();
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {
        basin_turn_budget(cx)?;
        Ok(chair_source.step(&read,revision,3,cx))
    }).expect("Chair family turn").expect("Chair family")));
    assert_eq!(basin_turns!(cx,chair_source.count_step(&read,revision,3,cx)),Some(6));
    let expected=[
        ([0.0,0.0,0.47],[0.45,0.04,0.45]),
        ([0.0,0.0,0.0],[0.04,0.04,0.43]),
        ([0.41,0.0,0.0],[0.04,0.04,0.43]),
        ([0.41,0.41,0.0],[0.04,0.04,0.43]),
        ([0.0,0.41,0.0],[0.04,0.04,0.43]),
        ([0.0,0.0,0.43],[0.45,0.45,0.04]),
    ];
    for (index,(corner,size)) in expected.into_iter().enumerate() {
        let cuboid=basin_turns!(cx,chair_source.cuboid_at_step(&read,revision,3,index,cx)).expect("Chair cuboid");
        for (a,b) in cuboid.corner.into_iter().zip(corner) {assert!((a-b).abs()<1e-10);}
        for (a,b) in cuboid.size.into_iter().zip(size) {assert!((a-b).abs()<1e-10);}
        assert_eq!(cuboid.offset,[0.0;3]);
    }
    let mut chair_weld=Some(basin_turns!(cx,OriginalMultiCuboidComponentWeld::new(&chair_source,&chair_place,&read,revision,3,cx)).expect("Chair weld"));
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {
        basin_turn_budget(cx)?;
        Ok(chair_weld.as_mut().unwrap().step(&chair_source,&chair_place,&read,revision,3,cx))
    }).expect("Chair weld turn").expect("Chair weld")));
    assert_eq!(caller.turn(one,|cx| Ok(chair_weld.as_ref().unwrap().extent(&read,revision,3,cx))).expect("Chair extent turn").expect("Chair extent"),Some([42,72]));
    for (index,expected) in [(0,[0.0,0.04,0.47]),(41,[0.45,0.45,0.47])] {
        let point=basin_turns!(cx,chair_weld.as_ref().unwrap().point_step(&read,revision,3,index,cx)).expect("Chair point");
        for (a,b) in point.into_iter().zip(expected) {assert!((a-b).abs()<1e-9);}
    }
    while chair_weld.is_some() {
        caller.retirement_turn(grant,|cx| Ok(OriginalMultiCuboidComponentWeld::close_slot(&mut chair_weld,&read,cx))).expect("Chair weld close turn").expect("Chair weld close");
    }
    retire_sweep_states!(chair_source,chair_place);
}
