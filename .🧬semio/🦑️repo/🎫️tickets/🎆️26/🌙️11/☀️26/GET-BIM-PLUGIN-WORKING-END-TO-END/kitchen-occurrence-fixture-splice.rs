// 🗄️ Insert at the marked continuation point in kitchen-family-source-fixture-splice.rs,
// before retiring kitchen_family, kitchen_labels, kitchen_place and kitchen_weld.
{
    let family=kitchen_family.as_ref().expect("Kitchen family");
    let mut kitchen_storey=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().component_storey_issued(
        &read,7,&mut kitchen_storey,cx)),Some(488));
    let mut kitchen_mesh=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().hosted_multi_component_mesh_issued(
        &read,revision,7,family,&kitchen_place,kitchen_weld.as_ref().unwrap(),&mut kitchen_mesh,cx)),Some([2243,2244]));
    let mut kitchen_body=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().hosted_component_body_issued(
        &read,revision,7,family,kitchen_storey.as_ref().unwrap(),&kitchen_place,kitchen_mesh.as_ref().unwrap(),&mut kitchen_body,cx)),Some([2245,2246,2249]));
    let mut kitchen_product=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().casework_component_product_issued(
        &read,7,family,kitchen_body.as_ref().unwrap(),&mut kitchen_product,cx)),Some(2250));
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().casework_component_product_issued(
        &read,7,family,kitchen_body.as_ref().unwrap(),&mut kitchen_product,cx)),Some(2250));
    let mut kitchen_overrides=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().casework_width_override_issued(
        &read,family,kitchen_body.as_ref().unwrap(),kitchen_product.as_ref().unwrap(),&mut kitchen_overrides,cx)),Some(2253));
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().casework_width_override_issued(
        &read,family,kitchen_body.as_ref().unwrap(),kitchen_product.as_ref().unwrap(),&mut kitchen_overrides,cx)),Some(2253));
    // Insert the next family transition here, retaining kitchen receipts.
    retire_sweep_states!(kitchen_overrides,kitchen_product,kitchen_body,kitchen_mesh,kitchen_storey);
}
