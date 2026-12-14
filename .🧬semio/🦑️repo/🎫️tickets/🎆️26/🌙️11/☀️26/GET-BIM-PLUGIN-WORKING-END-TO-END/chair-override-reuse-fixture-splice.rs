// 🪑️ Insert after the second Chair 1 #2207 verification and before
// closing chair_authoring and retiring chair_product/body/family.
{
    let mut chair_overrides=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().chair_furniture_overrides_issued(
        &read,family,chair_body.as_ref().unwrap(),chair_product.as_ref().unwrap(),&mut chair_overrides,cx)),Some(2210));
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().chair_furniture_overrides_issued(
        &read,family,chair_body.as_ref().unwrap(),chair_product.as_ref().unwrap(),&mut chair_overrides,cx)),Some(2210));

    let mut chair2_family=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().reuse_furniture_family_issued(
        &read,4,family,chair_body.as_ref().unwrap(),chair_product.as_ref().unwrap(),chair_overrides.as_ref().unwrap(),&mut chair2_family,cx)),Some(2199));
    let family2=chair2_family.as_ref().expect("Chair 2 family use");
    let mut chair2_place=OriginalFreeComponentSource::default();
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {basin_turn_budget(cx)?;Ok(chair2_place.step(&read,revision,4,&levels,cx))}).expect("Chair 2 placement turn").expect("Chair 2 placement")));
    let placement=basin_turns!(cx,chair2_place.placement_step(&read,revision,4,cx)).expect("Chair 2 frame");
    assert_eq!(placement.position,[6.0,5.2,0.0]);
    assert_eq!(placement.yaw,0.0);
    assert!(!placement.mirrored);
    let mut chair2_source=OriginalFamilyCuboidSource::default();
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {basin_turn_budget(cx)?;Ok(chair2_source.step(&read,revision,4,cx))}).expect("Chair 2 family turn").expect("Chair 2 family")));
    assert_eq!(basin_turns!(cx,chair2_source.count_step(&read,revision,4,cx)),Some(6));
    let expected=[
        ([0.0,0.0,0.45],[0.45,0.04,0.45]),([0.0,0.0,0.0],[0.04,0.04,0.41]),
        ([0.41,0.0,0.0],[0.04,0.04,0.41]),([0.41,0.41,0.0],[0.04,0.04,0.41]),
        ([0.0,0.41,0.0],[0.04,0.04,0.41]),([0.0,0.0,0.41],[0.45,0.45,0.04]),
    ];
    for (index,(corner,size)) in expected.into_iter().enumerate() {
        let cuboid=basin_turns!(cx,chair2_source.cuboid_at_step(&read,revision,4,index,cx)).expect("Chair 2 cuboid");
        for (a,b) in cuboid.corner.into_iter().zip(corner) {assert!((a-b).abs()<1e-10);}
        for (a,b) in cuboid.size.into_iter().zip(size) {assert!((a-b).abs()<1e-10);}
    }
    let mut chair2_weld=Some(basin_turns!(cx,OriginalMultiCuboidComponentWeld::new(&chair2_source,&chair2_place,&read,revision,4,cx)).expect("Chair 2 weld"));
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {basin_turn_budget(cx)?;Ok(chair2_weld.as_mut().unwrap().step(&chair2_source,&chair2_place,&read,revision,4,cx))}).expect("Chair 2 weld turn").expect("Chair 2 weld")));
    assert_eq!(caller.turn(one,|cx| Ok(chair2_weld.as_ref().unwrap().extent(&read,revision,4,cx))).expect("Chair 2 extent turn").expect("Chair 2 extent"),Some([42,72]));
    let mut chair2_storey=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().component_storey_issued(&read,4,&mut chair2_storey,cx)),Some(488));
    let mut chair2_mesh=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().free_multi_component_mesh_issued(
        &read,revision,4,family2,&chair2_place,chair2_weld.as_ref().unwrap(),&mut chair2_mesh,cx)),Some([2211,2212]));
    let mut chair2_body=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().free_component_body_issued(
        &read,revision,4,family2,chair2_storey.as_ref().unwrap(),&chair2_place,chair2_mesh.as_ref().unwrap(),&mut chair2_body,cx)),Some([2213,2214,2217]));
    let mut chair2_product=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().furniture_component_product_issued(
        &read,4,family2,chair2_body.as_ref().unwrap(),&mut chair2_product,cx)),Some(2218));
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().furniture_component_product_issued(
        &read,4,family2,chair2_body.as_ref().unwrap(),&mut chair2_product,cx)),Some(2218));
    // Insert future Chair 3 continuation here while Chair 2 and its family remain sealed.
    retire_sweep_states!(chair2_product,chair2_body,chair2_mesh,chair2_storey,chair2_family,chair_overrides);
    while chair2_weld.is_some() {
        caller.retirement_turn(grant,|cx| Ok(OriginalMultiCuboidComponentWeld::close_slot(&mut chair2_weld,&read,cx))).expect("Chair 2 weld close turn").expect("Chair 2 weld close");
    }
    retire_sweep_states!(chair2_source,chair2_place);
}
