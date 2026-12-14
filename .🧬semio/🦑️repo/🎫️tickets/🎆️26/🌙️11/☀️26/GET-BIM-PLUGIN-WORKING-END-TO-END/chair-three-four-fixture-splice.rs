// 🪑️ Insert after the second Chair 2 #2218 verification and before
// retiring chair2_product/body/family and chair1 override receipts.
{
    use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::FurniturePredecessor;
    let mut chair2_empty=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().furniture_no_overrides_issued(
        &read,family2,chair2_body.as_ref().unwrap(),chair2_product.as_ref().unwrap(),&mut chair2_empty,cx)),Some(2218));
    let mut chair3_family=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().continue_furniture_family_issued(
        &read,5,family2,chair2_body.as_ref().unwrap(),chair2_product.as_ref().unwrap(),
        FurniturePredecessor::NoOverrides(chair2_empty.as_ref().unwrap()),&mut chair3_family,cx)),Some(2199));
    let family3=chair3_family.as_ref().unwrap();
    let mut chair3_place=OriginalFreeComponentSource::default();
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {basin_turn_budget(cx)?;Ok(chair3_place.step(&read,revision,5,&levels,cx))}).expect("Chair 3 placement turn").expect("Chair 3 placement")));
    let frame=basin_turns!(cx,chair3_place.placement_step(&read,revision,5,cx)).expect("Chair 3 frame");
    assert_eq!(frame.position,[5.75,6.85,0.0]);assert!((frame.yaw-std::f64::consts::PI).abs()<1e-12);assert!(!frame.mirrored);
    let mut chair3_source=OriginalFamilyCuboidSource::default();
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {basin_turn_budget(cx)?;Ok(chair3_source.step(&read,revision,5,cx))}).expect("Chair 3 family turn").expect("Chair 3 family")));
    assert_eq!(basin_turns!(cx,chair3_source.count_step(&read,revision,5,cx)),Some(6));
    let mut chair3_weld=Some(basin_turns!(cx,OriginalMultiCuboidComponentWeld::new(&chair3_source,&chair3_place,&read,revision,5,cx)).expect("Chair 3 weld"));
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {basin_turn_budget(cx)?;Ok(chair3_weld.as_mut().unwrap().step(&chair3_source,&chair3_place,&read,revision,5,cx))}).expect("Chair 3 weld turn").expect("Chair 3 weld")));
    assert_eq!(caller.turn(one,|cx| Ok(chair3_weld.as_ref().unwrap().extent(&read,revision,5,cx))).expect("Chair 3 extent turn").expect("Chair 3 extent"),Some([42,72]));
    let mut chair3_storey=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().component_storey_issued(&read,5,&mut chair3_storey,cx)),Some(488));
    let mut chair3_mesh=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().free_multi_component_mesh_issued(
        &read,revision,5,family3,&chair3_place,chair3_weld.as_ref().unwrap(),&mut chair3_mesh,cx)),Some([2219,2220]));
    let mut chair3_body=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().free_component_body_issued(
        &read,revision,5,family3,chair3_storey.as_ref().unwrap(),&chair3_place,chair3_mesh.as_ref().unwrap(),&mut chair3_body,cx)),Some([2221,2222,2225]));
    let mut chair3_product=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().furniture_component_product_issued(
        &read,5,family3,chair3_body.as_ref().unwrap(),&mut chair3_product,cx)),Some(2226));
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().furniture_component_product_issued(
        &read,5,family3,chair3_body.as_ref().unwrap(),&mut chair3_product,cx)),Some(2226));
    let mut chair3_overrides=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().chair_furniture_overrides_issued(
        &read,family3,chair3_body.as_ref().unwrap(),chair3_product.as_ref().unwrap(),&mut chair3_overrides,cx)),Some(2229));

    let mut chair4_family=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().continue_furniture_family_issued(
        &read,6,family3,chair3_body.as_ref().unwrap(),chair3_product.as_ref().unwrap(),
        FurniturePredecessor::Overrides(chair3_overrides.as_ref().unwrap()),&mut chair4_family,cx)),Some(2199));
    let family4=chair4_family.as_ref().unwrap();
    let mut chair4_place=OriginalFreeComponentSource::default();
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {basin_turn_budget(cx)?;Ok(chair4_place.step(&read,revision,6,&levels,cx))}).expect("Chair 4 placement turn").expect("Chair 4 placement")));
    let frame=basin_turns!(cx,chair4_place.placement_step(&read,revision,6,cx)).expect("Chair 4 frame");
    assert_eq!(frame.position,[6.45,6.85,0.0]);assert!((frame.yaw-std::f64::consts::PI).abs()<1e-12);assert!(!frame.mirrored);
    let mut chair4_source=OriginalFamilyCuboidSource::default();
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {basin_turn_budget(cx)?;Ok(chair4_source.step(&read,revision,6,cx))}).expect("Chair 4 family turn").expect("Chair 4 family")));
    assert_eq!(basin_turns!(cx,chair4_source.count_step(&read,revision,6,cx)),Some(6));
    let mut chair4_weld=Some(basin_turns!(cx,OriginalMultiCuboidComponentWeld::new(&chair4_source,&chair4_place,&read,revision,6,cx)).expect("Chair 4 weld"));
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {basin_turn_budget(cx)?;Ok(chair4_weld.as_mut().unwrap().step(&chair4_source,&chair4_place,&read,revision,6,cx))}).expect("Chair 4 weld turn").expect("Chair 4 weld")));
    assert_eq!(caller.turn(one,|cx| Ok(chair4_weld.as_ref().unwrap().extent(&read,revision,6,cx))).expect("Chair 4 extent turn").expect("Chair 4 extent"),Some([42,72]));
    let mut chair4_storey=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().component_storey_issued(&read,6,&mut chair4_storey,cx)),Some(488));
    let mut chair4_mesh=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().free_multi_component_mesh_issued(
        &read,revision,6,family4,&chair4_place,chair4_weld.as_ref().unwrap(),&mut chair4_mesh,cx)),Some([2230,2231]));
    let mut chair4_body=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().free_component_body_issued(
        &read,revision,6,family4,chair4_storey.as_ref().unwrap(),&chair4_place,chair4_mesh.as_ref().unwrap(),&mut chair4_body,cx)),Some([2232,2233,2236]));
    let mut chair4_product=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().furniture_component_product_issued(
        &read,6,family4,chair4_body.as_ref().unwrap(),&mut chair4_product,cx)),Some(2237));
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().furniture_component_product_issued(
        &read,6,family4,chair4_body.as_ref().unwrap(),&mut chair4_product,cx)),Some(2237));
    let mut chair4_empty=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().furniture_no_overrides_issued(
        &read,family4,chair4_body.as_ref().unwrap(),chair4_product.as_ref().unwrap(),&mut chair4_empty,cx)),Some(2237));
    // Continue the next distinct family here before retiring Chair 4 receipts.
    retire_sweep_states!(chair4_empty,chair4_product,chair4_body,chair4_mesh,chair4_storey,chair4_family);
    while chair4_weld.is_some() {caller.retirement_turn(grant,|cx| Ok(OriginalMultiCuboidComponentWeld::close_slot(&mut chair4_weld,&read,cx))).expect("Chair 4 close turn").expect("Chair 4 close");}
    retire_sweep_states!(chair4_source,chair4_place);
    retire_sweep_states!(chair3_overrides,chair3_product,chair3_body,chair3_mesh,chair3_storey,chair3_family,chair2_empty);
    while chair3_weld.is_some() {caller.retirement_turn(grant,|cx| Ok(OriginalMultiCuboidComponentWeld::close_slot(&mut chair3_weld,&read,cx))).expect("Chair 3 close turn").expect("Chair 3 close");}
    retire_sweep_states!(chair3_source,chair3_place);
}
