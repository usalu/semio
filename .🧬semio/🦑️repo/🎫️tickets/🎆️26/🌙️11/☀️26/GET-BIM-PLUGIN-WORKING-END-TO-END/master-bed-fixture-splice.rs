// 🛏️ Splice after the two #2186 child override assertions and before the
// existing child receipt retirement. Uses the planned reuse_furniture_family_issued
// API and generic family-proof support for existing component writer wrappers.
{
    let mut master_place = OriginalHostedComponentSource::default();
    assert!((0..(1 << 19)).any(|_| caller.turn(one, |cx| Ok(master_place.step(&read, revision, 2, &levels, &child_bands, cx))).expect("Master Bed placement turn").expect("Master Bed placement")));
    let placement = sweep_turns!(cx, master_place.placement_step(&read, revision, 2, cx)).expect("Master Bed placement");
    assert!(!placement.mirrored);
    for (a,b) in placement.position.into_iter().zip([3.7025,2.8,0.0]) { assert!((a-b).abs()<1e-10); }
    assert!((placement.yaw+std::f64::consts::FRAC_PI_2).abs()<1e-12);
    let mut master_source = OriginalFamilyCuboidSource::default();
    assert!((0..(1 << 19)).any(|_| caller.turn(one, |cx| Ok(master_source.step(&read, revision, 2, cx))).expect("Master Bed evaluator turn").expect("Master Bed evaluator")));
    assert_eq!(sweep_turns!(cx, master_source.count_step(&read, revision, 2, cx)), Some(3));
    let expected = [
        ([-0.9,0.0,0.1],[1.8,2.0,0.25]),
        ([-0.9,0.0,0.1],[1.8,0.06,0.9]),
        ([-0.86,0.06,0.35],[1.72,1.9,0.22]),
    ];
    for (index,(corner,size)) in expected.into_iter().enumerate() {
        let cuboid = sweep_turns!(cx, master_source.cuboid_at_step(&read, revision, 2, index, cx)).expect("Master Bed cuboid");
        for (a,b) in cuboid.corner.into_iter().zip(corner) { assert!((a-b).abs()<1e-10); }
        for (a,b) in cuboid.size.into_iter().zip(size) { assert!((a-b).abs()<1e-10); }
        assert_eq!(cuboid.offset,[0.0;3]);
    }
    let mut master_weld = Some(sweep_turns!(cx, OriginalMultiCuboidComponentWeld::new(&master_source, &master_place, &read, revision, 2, cx)).expect("Master Bed weld"));
    assert!((0..(1 << 20)).any(|_| caller.turn(one, |cx| Ok(master_weld.as_mut().unwrap().step(&master_source, &master_place, &read, revision, 2, cx))).expect("Master Bed weld turn").expect("Master Bed weld")));
    assert_eq!(caller.turn(one, |cx| Ok(master_weld.as_ref().unwrap().extent(&read, revision, 2, cx))).expect("Master Bed extent turn").expect("Master Bed extent"), Some([22,36]));
    for (index, expected) in [(0,[-0.9,2.0,0.1]),(21,[0.86,1.96,0.57])] {
        let actual=sweep_turns!(cx,master_weld.as_ref().unwrap().point_step(&read,revision,2,index,cx)).expect("Master Bed mesh point");
        for (a,b) in actual.into_iter().zip(expected) {assert!((a-b).abs()<1e-9);}
    }
    let mut master_family = None;
    assert_eq!(basin_turns!(cx, held.original_mut().unwrap().reuse_furniture_family_issued(
        &read, 2, family, bed_body_ref, bed_product_ref, bed_overrides.as_ref().unwrap(), &mut master_family, cx)), Some(2174));
    let family_use=master_family.as_ref().expect("Master Bed family use");
    let mut master_storey=None;
    assert_eq!(basin_turns!(cx, held.original_mut().unwrap().component_storey_issued(&read,2,&mut master_storey,cx)),Some(492));
    let mut master_mesh=None;
    assert_eq!(basin_turns!(cx, held.original_mut().unwrap().hosted_multi_component_mesh_issued(
        &read,revision,2,family_use,&master_place,master_weld.as_ref().unwrap(),&mut master_mesh,cx)),Some([2187,2188]));
    let mut master_body=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().hosted_component_body_issued(
        &read,revision,2,family_use,master_storey.as_ref().unwrap(),&master_place,master_mesh.as_ref().unwrap(),&mut master_body,cx)),Some([2189,2190,2193]));
    let mut master_product=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().furniture_component_product_issued(
        &read,2,family_use,master_body.as_ref().unwrap(),&mut master_product,cx)),Some(2194));
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().furniture_component_product_issued(
        &read,2,family_use,master_body.as_ref().unwrap(),&mut master_product,cx)),Some(2194));
    retire_sweep_states!(master_product,master_body,master_mesh,master_storey,master_family);
    while master_weld.is_some() {
        caller.retirement_turn(grant,|cx| Ok(OriginalMultiCuboidComponentWeld::close_slot(&mut master_weld,&read,cx))).expect("Master Bed weld close turn").expect("Master Bed weld close");
    }
    retire_sweep_states!(master_source,master_place);
}
