// 🗄️ Insert after Chair 4 source-proved no-override receipt is sealed,
// before retiring chair4_family, chair4_body, chair4_product and chair4_empty.
{
    let mut kitchen_authoring=None;
    let mut kitchen_labels=None;
    let labels=(0..(1<<20)).find_map(|_| {
        family_epoch+=1;
        caller.turn(one,|cx| {
            basin_turn_budget(cx)?;
            cx.bind_original_source_epoch(family_epoch)?;
            Ok(held.original_mut().unwrap().next_casework_family_authoring_issued(
                &read,revision,family4,chair4_body.as_ref().unwrap(),chair4_product.as_ref().unwrap(),chair4_empty.as_ref().unwrap(),
                &mut kitchen_authoring,&mut kitchen_labels,cx))
        }).expect("Kitchen family labels turn").expect("Kitchen family labels")
    });
    assert_eq!(labels,Some([2238,2239,2240]));
    let mut kitchen_family=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().casework_family_type_issued(
        &read,kitchen_labels.as_ref().unwrap(),&mut kitchen_family,cx)),Some(2242));
    let mut kitchen_place=OriginalHostedComponentSource::default();
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {
        basin_turn_budget(cx)?;
        Ok(kitchen_place.step(&read,revision,7,&levels,&child_bands,cx))
    }).expect("Kitchen placement turn").expect("Kitchen placement")));
    let frame=basin_turns!(cx,kitchen_place.placement_step(&read,revision,7,cx)).expect("Kitchen frame");
    for (a,b) in frame.position.into_iter().zip([7.6,7.815,0.0]) {assert!((a-b).abs()<1e-10);}
    assert!((frame.yaw.cos()+1.0).abs()<1e-12 && frame.yaw.sin().abs()<1e-12);assert!(!frame.mirrored);
    let mut kitchen_source=OriginalFamilyCuboidSource::default();
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {
        basin_turn_budget(cx)?;
        Ok(kitchen_source.step(&read,revision,7,cx))
    }).expect("Kitchen family turn").expect("Kitchen family")));
    assert_eq!(basin_turns!(cx,kitchen_source.count_step(&read,revision,7,cx)),Some(2));
    for (index,(corner,size)) in [
        ([-1.05,0.0,0.1],[2.1,0.6,0.76]),([-1.05,0.0,0.86],[2.1,0.62,0.04]),
    ].into_iter().enumerate() {
        let cuboid=basin_turns!(cx,kitchen_source.cuboid_at_step(&read,revision,7,index,cx)).expect("Kitchen cuboid");
        for (a,b) in cuboid.corner.into_iter().zip(corner) {assert!((a-b).abs()<1e-10);}
        for (a,b) in cuboid.size.into_iter().zip(size) {assert!((a-b).abs()<1e-10);}
        assert_eq!(cuboid.offset,[0.0;3]);
    }
    let mut kitchen_weld=Some(basin_turns!(cx,OriginalMultiCuboidComponentWeld::new(
        &kitchen_source,&kitchen_place,&read,revision,7,cx)).expect("Kitchen weld"));
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {
        basin_turn_budget(cx)?;
        Ok(kitchen_weld.as_mut().unwrap().step(&kitchen_source,&kitchen_place,&read,revision,7,cx))
    }).expect("Kitchen weld turn").expect("Kitchen weld")));
    assert_eq!(caller.turn(one,|cx| Ok(kitchen_weld.as_ref().unwrap().extent(&read,revision,7,cx))).expect("Kitchen extent turn").expect("Kitchen extent"),Some([14,24]));
    // Insert the proxy mesh/body/occurrence and override continuation here
    // while kitchen_family, kitchen_weld, kitchen_place and source are retained.
    assert!((0..(1<<19)).any(|_| caller.retirement_turn(grant,|cx| Ok(
        super::OriginalFamilyAuthoringSource::close_slot(&mut kitchen_authoring,&read,revision,7,cx)
    )).expect("Kitchen authoring close turn").expect("Kitchen authoring close")));
    retire_sweep_states!(kitchen_family,kitchen_labels);
    while kitchen_weld.is_some() {
        caller.retirement_turn(grant,|cx| Ok(OriginalMultiCuboidComponentWeld::close_slot(&mut kitchen_weld,&read,cx))).expect("Kitchen weld close turn").expect("Kitchen weld close");
    }
    retire_sweep_states!(kitchen_source,kitchen_place);
}
