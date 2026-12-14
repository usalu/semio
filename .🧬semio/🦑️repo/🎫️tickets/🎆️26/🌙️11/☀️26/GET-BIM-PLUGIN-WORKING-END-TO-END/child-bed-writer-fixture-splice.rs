// 🛏️ Private fixture splice for the existing House test.
// Move retire_sweep_states!(basin_product, basin_body, basin_mesh_rows,
// basin_storey, basin_family_type, basin_labels) to after this block.
// Insert this block after the child weld [22,36] extent assertion, before its
// retirement. Existing child_source, child_place, child_weld, basin_family,
// basin_body_receipt, basin_product, family_epoch, held, read, revision,
// caller, one, grant, basin_turn_budget and basin_turns are in scope.
{
    let basin_product_ref = basin_product.as_ref().expect("Basin occurrence");
    let mut bed_authoring = None;
    let mut bed_labels = None;
    let labels = (0..(1 << 19)).find_map(|_| {
        family_epoch += 1;
        caller.turn(one, |cx| {
            basin_turn_budget(cx)?;
            cx.bind_original_source_epoch(family_epoch)?;
            Ok(held.original_mut().unwrap().first_furniture_family_authoring_issued(
                &read, revision, basin_family, basin_body_receipt, basin_product_ref,
                &mut bed_authoring, &mut bed_labels, cx))
        }).expect("Bed family authoring turn").expect("Bed family authoring")
    });
    assert_eq!(labels, Some([2170, 2171, 2172]));
    let mut bed_family = None;
    assert_eq!(basin_turns!(cx, held.original_mut().unwrap().first_furniture_family_type_issued(
        &read, bed_labels.as_ref().unwrap(), &mut bed_family, cx)), Some(2174));
    let family = bed_family.as_ref().expect("Bed family");
    let mut bed_storey = None;
    assert_eq!(basin_turns!(cx, held.original_mut().unwrap().component_storey_issued(
        &read, 1, &mut bed_storey, cx)), Some(492));
    let mut bed_mesh = None;
    assert_eq!(basin_turns!(cx, held.original_mut().unwrap().hosted_multi_component_mesh_issued(
        &read, revision, 1, family, &child_place, child_weld.as_ref().unwrap(), &mut bed_mesh, cx)), Some([2175, 2176]));
    let mut bed_body = None;
    assert_eq!(basin_turns!(cx, held.original_mut().unwrap().hosted_component_body_issued(
        &read, revision, 1, family, bed_storey.as_ref().unwrap(), &child_place, bed_mesh.as_ref().unwrap(), &mut bed_body, cx)), Some([2177, 2178, 2181]));
    let mut bed_product = None;
    assert_eq!(basin_turns!(cx, held.original_mut().unwrap().furniture_component_product_issued(
        &read, 1, family, bed_body.as_ref().unwrap(), &mut bed_product, cx)), Some(2182));
    assert_eq!(basin_turns!(cx, held.original_mut().unwrap().furniture_component_product_issued(
        &read, 1, family, bed_body.as_ref().unwrap(), &mut bed_product, cx)), Some(2182));
    assert!((0..(1 << 19)).any(|_| caller.retirement_turn(grant, |cx| Ok(
        super::OriginalFamilyAuthoringSource::close_slot(&mut bed_authoring, &read, revision, 1, cx)
    )).expect("Bed authoring close turn").expect("Bed authoring close")));
    retire_sweep_states!(bed_product, bed_body, bed_mesh, bed_storey, bed_family, bed_labels);
}
