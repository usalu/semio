// 🪑️ Insert after the second Master Bed #2194 verification, before
// retire_sweep_states!(master_product,master_body,master_mesh,master_storey,master_family).
// Remove the separate later Chair source-only block to avoid duplicate work.
{
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::OriginalFreeComponentSource;
    let mut chair_authoring=None;
    let mut chair_labels=None;
    let chair_label_ids=(0..(1<<20)).find_map(|_| {
        family_epoch+=1;
        caller.turn(one,|cx| {
            basin_turn_budget(cx)?;
            cx.bind_original_source_epoch(family_epoch)?;
            Ok(held.original_mut().unwrap().next_furniture_family_authoring_issued(
                &read,revision,master_family.as_ref().unwrap(),master_body.as_ref().unwrap(),master_product.as_ref().unwrap(),
                &mut chair_authoring,&mut chair_labels,cx))
        }).expect("Chair labels turn").expect("Chair labels")
    });
    assert_eq!(chair_label_ids,Some([2195,2196,2197]));
    let mut chair_family=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().first_furniture_family_type_issued(
        &read,chair_labels.as_ref().unwrap(),&mut chair_family,cx)),Some(2199));
    let family=chair_family.as_ref().expect("Chair family");
    let mut chair_storey=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().component_storey_issued(&read,3,&mut chair_storey,cx)),Some(488));
    let mut chair_place=OriginalFreeComponentSource::default();
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {basin_turn_budget(cx)?;Ok(chair_place.step(&read,revision,3,&levels,cx))}).expect("Chair placement turn").expect("Chair placement")));
    let placement=basin_turns!(cx,chair_place.placement_step(&read,revision,3,cx)).expect("Chair frame");
    assert_eq!(placement.position,[5.3,5.2,0.0]);
    assert_eq!(placement.yaw,0.0);
    assert!(!placement.mirrored);
    let mut chair_source=OriginalFamilyCuboidSource::default();
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {basin_turn_budget(cx)?;Ok(chair_source.step(&read,revision,3,cx))}).expect("Chair family turn").expect("Chair family")));
    assert_eq!(basin_turns!(cx,chair_source.count_step(&read,revision,3,cx)),Some(6));
    let expected=[
        ([0.0,0.0,0.47],[0.45,0.04,0.45]),([0.0,0.0,0.0],[0.04,0.04,0.43]),
        ([0.41,0.0,0.0],[0.04,0.04,0.43]),([0.41,0.41,0.0],[0.04,0.04,0.43]),
        ([0.0,0.41,0.0],[0.04,0.04,0.43]),([0.0,0.0,0.43],[0.45,0.45,0.04]),
    ];
    for (index,(corner,size)) in expected.into_iter().enumerate() {
        let cuboid=basin_turns!(cx,chair_source.cuboid_at_step(&read,revision,3,index,cx)).expect("Chair cuboid");
        for (a,b) in cuboid.corner.into_iter().zip(corner) {assert!((a-b).abs()<1e-10);}
        for (a,b) in cuboid.size.into_iter().zip(size) {assert!((a-b).abs()<1e-10);}
        assert_eq!(cuboid.offset,[0.0;3]);
    }
    let mut chair_weld=Some(basin_turns!(cx,OriginalMultiCuboidComponentWeld::new(&chair_source,&chair_place,&read,revision,3,cx)).expect("Chair weld"));
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {basin_turn_budget(cx)?;Ok(chair_weld.as_mut().unwrap().step(&chair_source,&chair_place,&read,revision,3,cx))}).expect("Chair weld turn").expect("Chair weld")));
    assert_eq!(caller.turn(one,|cx| Ok(chair_weld.as_ref().unwrap().extent(&read,revision,3,cx))).expect("Chair extent turn").expect("Chair extent"),Some([42,72]));
    let mut chair_mesh=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().free_multi_component_mesh_issued(
        &read,revision,3,family,&chair_place,chair_weld.as_ref().unwrap(),&mut chair_mesh,cx)),Some([2200,2201]));
    let mut chair_body=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().free_component_body_issued(
        &read,revision,3,family,chair_storey.as_ref().unwrap(),&chair_place,chair_mesh.as_ref().unwrap(),&mut chair_body,cx)),Some([2202,2203,2206]));
    let mut chair_product=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().furniture_component_product_issued(
        &read,3,family,chair_body.as_ref().unwrap(),&mut chair_product,cx)),Some(2207));
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().furniture_component_product_issued(
        &read,3,family,chair_body.as_ref().unwrap(),&mut chair_product,cx)),Some(2207));
    // Append Chair 1 override and Chair 2 work here before retiring these receipts.
    assert!((0..(1<<19)).any(|_| caller.retirement_turn(grant,|cx| Ok(
        super::OriginalFamilyAuthoringSource::close_slot(&mut chair_authoring,&read,revision,3,cx)
    )).expect("Chair authoring close turn").expect("Chair authoring close")));
    retire_sweep_states!(chair_product,chair_body,chair_mesh,chair_storey,chair_family,chair_labels);
    while chair_weld.is_some() {
        caller.retirement_turn(grant,|cx| Ok(OriginalMultiCuboidComponentWeld::close_slot(&mut chair_weld,&read,cx))).expect("Chair weld close turn").expect("Chair weld close");
    }
    retire_sweep_states!(chair_source,chair_place);
}
