// 🪑️ Insert before Lamp 2 receipts are retired in lamp-occurrence-reuse-fixture-splice.rs.
{
    let mut table_authoring=None;
    let mut table_labels=None;
    let labels=(0..(1<<20)).find_map(|_| {
        family_epoch+=1;
        caller.turn(one,|cx| {
            basin_turn_budget(cx)?;
            cx.bind_original_source_epoch(family_epoch)?;
            Ok(held.original_mut().unwrap().next_furniture_after_light_authoring_issued(
                &read,revision,family2,body2.as_ref().unwrap(),product2.as_ref().unwrap(),
                override2.as_ref().unwrap(),&mut table_authoring,&mut table_labels,cx))
        }).expect("Table labels turn").expect("Table labels")
    });
    assert_eq!(labels,Some([2278,2279,2280]));
    let mut table_family=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().first_furniture_family_type_issued(
        &read,table_labels.as_ref().unwrap(),&mut table_family,cx)),Some(2282));
    let family=table_family.as_ref().unwrap();
    let mut place=OriginalFreeComponentSource::default();
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {
        basin_turn_budget(cx)?; Ok(place.step(&read,revision,10,&levels,cx))
    }).expect("Table placement turn").expect("Table placement")));
    let frame=basin_turns!(cx,place.placement_step(&read,revision,10,cx)).expect("Table frame");
    assert_eq!(frame.position,[5.0,5.6,0.0]);assert_eq!(frame.yaw,0.0);assert!(!frame.mirrored);
    let mut source=OriginalFamilyCuboidSource::default();
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {
        basin_turn_budget(cx)?; Ok(source.step(&read,revision,10,cx))
    }).expect("Table source turn").expect("Table source")));
    assert_eq!(basin_turns!(cx,source.count_step(&read,revision,10,cx)),Some(5));
    for (index,(corner,size)) in [
        ([0.05,0.05,0.0],[0.06,0.06,0.71]),
        ([1.69,0.05,0.0],[0.06,0.06,0.71]),
        ([1.69,0.79,0.0],[0.06,0.06,0.71]),
        ([0.05,0.79,0.0],[0.06,0.06,0.71]),
        ([0.0,0.0,0.71],[1.8,0.9,0.03]),
    ].into_iter().enumerate() {
        let cuboid=basin_turns!(cx,source.cuboid_at_step(&read,revision,10,index,cx)).expect("Table cuboid");
        for (a,b) in cuboid.corner.into_iter().zip(corner) {assert!((a-b).abs()<1e-10);}
        for (a,b) in cuboid.size.into_iter().zip(size) {assert!((a-b).abs()<1e-10);}
        assert_eq!(cuboid.offset,[0.0;3]);
    }
    let mut weld=Some(basin_turns!(cx,OriginalMultiCuboidComponentWeld::new(
        &source,&place,&read,revision,10,cx)).expect("Table weld"));
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {
        basin_turn_budget(cx)?; Ok(weld.as_mut().unwrap().step(&source,&place,&read,revision,10,cx))
    }).expect("Table weld turn").expect("Table weld")));
    assert_eq!(caller.turn(one,|cx| Ok(weld.as_ref().unwrap().extent(&read,revision,10,cx)))
        .expect("Table extent turn").expect("Table extent"),Some([40,60]));
    let mut storey=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().component_storey_issued(&read,10,&mut storey,cx)),Some(488));
    let mut mesh=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().free_multi_component_mesh_issued(
        &read,revision,10,family,&place,weld.as_ref().unwrap(),&mut mesh,cx)),Some([2283,2284]));
    let mut body=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().free_component_body_issued(
        &read,revision,10,family,storey.as_ref().unwrap(),&place,mesh.as_ref().unwrap(),&mut body,cx)),Some([2285,2286,2289]));
    let mut product=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().furniture_component_product_issued(
        &read,10,family,body.as_ref().unwrap(),&mut product,cx)),Some(2290));
    let mut overrides=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().furniture_table_overrides_issued(
        &read,family,body.as_ref().unwrap(),product.as_ref().unwrap(),&mut overrides,cx)),Some(2294));
    // Continue with the next source component before retiring these receipts.
    retire_sweep_states!(overrides,product,body,mesh,storey,table_family,table_labels);
    while weld.is_some() {
        caller.retirement_turn(grant,|cx| Ok(OriginalMultiCuboidComponentWeld::close_slot(&mut weld,&read,cx)))
            .expect("Table weld close turn").expect("Table weld close");
    }
    assert!((0..(1<<19)).any(|_| caller.retirement_turn(grant,|cx| Ok(
        super::OriginalFamilyAuthoringSource::close_slot(&mut table_authoring,&read,revision,10,cx)
    )).expect("Table authoring close turn").expect("Table authoring close")));
    retire_sweep_states!(source,place);
}
