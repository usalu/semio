// 🚰 Insert before Dining Table receipts retire in table-component-fixture-splice.rs.
{
    let mut wc_authoring=None;
    let mut wc_labels=None;
    let labels=(0..(1<<20)).find_map(|_| {
        family_epoch+=1;
        caller.turn(one,|cx| {
            basin_turn_budget(cx)?;
            cx.bind_original_source_epoch(family_epoch)?;
            Ok(held.original_mut().unwrap().next_sanitary_after_furniture_authoring_issued(
                &read,revision,table_family.as_ref().unwrap(),body.as_ref().unwrap(),product.as_ref().unwrap(),
                overrides.as_ref().unwrap(),&mut wc_authoring,&mut wc_labels,cx))
        }).expect("WC labels turn").expect("WC labels")
    });
    assert_eq!(labels,Some([2295,2296,2297]));
    let mut wc_family=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().first_sanitary_family_type_issued(
        &read,wc_labels.as_ref().unwrap(),&mut wc_family,cx)),Some(2299));
    let family=wc_family.as_ref().unwrap();
    let mut place=OriginalHostedComponentSource::default();
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {
        basin_turn_budget(cx)?; Ok(place.step(&read,revision,11,&levels,&child_bands,cx))
    }).expect("WC placement turn").expect("WC placement")));
    let frame=basin_turns!(cx,place.placement_step(&read,revision,11,cx)).expect("WC frame");
    for (a,b) in frame.position.into_iter().zip([0.185,7.0,0.0]) {assert!((a-b).abs()<1e-10);}
    assert!(frame.yaw.cos().abs()<1e-12 && (frame.yaw.sin()+1.0).abs()<1e-12);assert!(!frame.mirrored);
    let mut source=OriginalFamilyCuboidSource::default();
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {
        basin_turn_budget(cx)?; Ok(source.step(&read,revision,11,cx))
    }).expect("WC source turn").expect("WC source")));
    assert_eq!(basin_turns!(cx,source.count_step(&read,revision,11,cx)),Some(2));
    for (index,(corner,size)) in [
        ([-0.19,0.2,0.0],[0.38,0.48,0.4]),
        ([-0.19,0.0,0.0],[0.38,0.2,0.8]),
    ].into_iter().enumerate() {
        let cuboid=basin_turns!(cx,source.cuboid_at_step(&read,revision,11,index,cx)).expect("WC cuboid");
        for (a,b) in cuboid.corner.into_iter().zip(corner) {assert!((a-b).abs()<1e-10);}
        for (a,b) in cuboid.size.into_iter().zip(size) {assert!((a-b).abs()<1e-10);}
        assert_eq!(cuboid.offset,[0.0;3]);
    }
    let mut weld=Some(basin_turns!(cx,OriginalMultiCuboidComponentWeld::new(
        &source,&place,&read,revision,11,cx)).expect("WC weld"));
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {
        basin_turn_budget(cx)?; Ok(weld.as_mut().unwrap().step(&source,&place,&read,revision,11,cx))
    }).expect("WC weld turn").expect("WC weld")));
    assert_eq!(caller.turn(one,|cx| Ok(weld.as_ref().unwrap().extent(&read,revision,11,cx)))
        .expect("WC extent turn").expect("WC extent"),Some([14,24]));
    let mut storey=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().component_storey_issued(&read,11,&mut storey,cx)),Some(488));
    let mut mesh=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().hosted_multi_component_mesh_issued(
        &read,revision,11,family,&place,weld.as_ref().unwrap(),&mut mesh,cx)),Some([2300,2301]));
    let mut body=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().hosted_component_body_issued(
        &read,revision,11,family,storey.as_ref().unwrap(),&place,mesh.as_ref().unwrap(),&mut body,cx)),Some([2302,2303,2306]));
    let mut product=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().sanitary_component_product_issued(
        &read,11,family,body.as_ref().unwrap(),&mut product,cx)),Some(2307));
    // Continue the graph after WC here before retiring its receipts.
    retire_sweep_states!(product,body,mesh,storey,wc_family,wc_labels);
    while weld.is_some() {
        caller.retirement_turn(grant,|cx| Ok(OriginalMultiCuboidComponentWeld::close_slot(&mut weld,&read,cx)))
            .expect("WC weld close turn").expect("WC weld close");
    }
    assert!((0..(1<<19)).any(|_| caller.retirement_turn(grant,|cx| Ok(
        super::OriginalFamilyAuthoringSource::close_slot(&mut wc_authoring,&read,revision,11,cx)
    )).expect("WC authoring close turn").expect("WC authoring close")));
    retire_sweep_states!(source,place);
}
