// 💡️ Insert at the continuation point in lamp-family-source-fixture-splice.rs.
{
    let family=light_family.as_ref().expect("lamp family");
    let mut storey=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().component_storey_issued(&read,8,&mut storey,cx)),Some(488));
    let mut mesh=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().free_multi_component_mesh_issued(
        &read,revision,8,family,&lamp_place,lamp_weld.as_ref().unwrap(),&mut mesh,cx)),Some([2259,2260]));
    let mut body=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().free_component_body_issued(
        &read,revision,8,family,storey.as_ref().unwrap(),&lamp_place,mesh.as_ref().unwrap(),&mut body,cx)),Some([2261,2262,2265]));
    let mut product=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().light_component_product_issued(
        &read,8,family,body.as_ref().unwrap(),&mut product,cx)),Some(2266));
    let mut empty=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().light_no_overrides_issued(
        &read,family,body.as_ref().unwrap(),product.as_ref().unwrap(),&mut empty,cx)),Some(2266));
    let mut reuse=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().reuse_light_family_issued(
        &read,9,family,body.as_ref().unwrap(),product.as_ref().unwrap(),empty.as_ref().unwrap(),&mut reuse,cx)),Some(2258));
    let family2=reuse.as_ref().expect("reused lamp family");
    let mut place2=OriginalFreeComponentSource::default();
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {
        basin_turn_budget(cx)?;
        Ok(place2.step(&read,revision,9,&levels,cx))
    }).expect("Lamp 2 placement turn").expect("Lamp 2 placement")));
    let frame=basin_turns!(cx,place2.placement_step(&read,revision,9,cx)).expect("Lamp 2 frame");
    assert_eq!(frame.position,[8.0,2.5,2.6]); assert_eq!(frame.yaw,0.0); assert!(!frame.mirrored);
    let mut source2=OriginalFamilyCuboidSource::default();
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {
        basin_turn_budget(cx)?;
        Ok(source2.step(&read,revision,9,cx))
    }).expect("Lamp 2 source turn").expect("Lamp 2 source")));
    assert_eq!(basin_turns!(cx,source2.count_step(&read,revision,9,cx)),Some(2));
    for (index,(corner,size)) in [
        ([-0.006,-0.006,-0.7],[0.012,0.012,0.7]),
        ([-0.2,-0.2,-0.88],[0.4,0.4,0.18]),
    ].into_iter().enumerate() {
        let cuboid=basin_turns!(cx,source2.cuboid_at_step(&read,revision,9,index,cx)).expect("Lamp 2 cuboid");
        for (a,b) in cuboid.corner.into_iter().zip(corner) {assert!((a-b).abs()<1e-10);}
        for (a,b) in cuboid.size.into_iter().zip(size) {assert!((a-b).abs()<1e-10);}
        assert_eq!(cuboid.offset,[0.0;3]);
    }
    let mut weld2=Some(basin_turns!(cx,OriginalMultiCuboidComponentWeld::new(
        &source2,&place2,&read,revision,9,cx)).expect("Lamp 2 weld"));
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {
        basin_turn_budget(cx)?;
        Ok(weld2.as_mut().unwrap().step(&source2,&place2,&read,revision,9,cx))
    }).expect("Lamp 2 weld turn").expect("Lamp 2 weld")));
    assert_eq!(caller.turn(one,|cx| Ok(weld2.as_ref().unwrap().extent(&read,revision,9,cx)))
        .expect("Lamp 2 extent turn").expect("Lamp 2 extent"),Some([16,24]));
    let mut storey2=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().component_storey_issued(&read,9,&mut storey2,cx)),Some(488));
    let mut mesh2=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().free_multi_component_mesh_issued(
        &read,revision,9,family2,&place2,weld2.as_ref().unwrap(),&mut mesh2,cx)),Some([2267,2268]));
    let mut body2=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().free_component_body_issued(
        &read,revision,9,family2,storey2.as_ref().unwrap(),&place2,mesh2.as_ref().unwrap(),&mut body2,cx)),Some([2269,2270,2273]));
    let mut product2=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().light_component_product_issued(
        &read,9,family2,body2.as_ref().unwrap(),&mut product2,cx)),Some(2274));
    let mut override2=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().light_drop_override_issued(
        &read,family2,body2.as_ref().unwrap(),product2.as_ref().unwrap(),&mut override2,cx)),Some(2277));
    // Continue the component chain here before retiring lamp 2 receipts.
    retire_sweep_states!(override2,product2,body2,mesh2,storey2,reuse,empty,product,body,mesh,storey);
    while weld2.is_some() {
        caller.retirement_turn(grant,|cx| Ok(OriginalMultiCuboidComponentWeld::close_slot(&mut weld2,&read,cx)))
            .expect("Lamp 2 weld close turn").expect("Lamp 2 weld close");
    }
    retire_sweep_states!(source2,place2);
}
