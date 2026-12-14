// 🌀️ Insert before retiring tray_product, tray_body and source tray.
let mut tray_authoring=None;
let mut tray_shape_label=None;
let shape=(0..(1<<20)).find_map(|_| {
    family_epoch+=1;
    caller.turn(one,|cx| {
        basin_turn_budget(cx)?;
        cx.bind_original_source_epoch(family_epoch)?;
        Ok(held.original_mut().unwrap().first_tray_shape_label_issued(
            &read,revision,0,&tray,tray_body.as_mut().unwrap(),tray_product.as_ref().unwrap(),
            &mut tray_authoring,&mut tray_shape_label,cx))
    }).expect("Tray Shape turn").expect("Tray Shape")
});
assert_eq!(shape,Some(2316));
let mut tray_type=None;
assert_eq!(basin_turns!(cx,held.original_mut().unwrap().first_tray_type_issued(
    &read,revision,0,&tray,tray_authoring.as_mut().unwrap(),tray_shape_label.as_ref().unwrap(),&mut tray_type,cx)),Some(2318));
assert_eq!(basin_turns!(cx,held.original_mut().unwrap().first_tray_type_issued(
    &read,revision,0,&tray,tray_authoring.as_mut().unwrap(),tray_shape_label.as_ref().unwrap(),&mut tray_type,cx)),Some(2318));
// Continue Lighting system here before retiring tray type or product.
retire_sweep_states!(tray_type,tray_shape_label);
assert!((0..(1<<19)).any(|_| caller.retirement_turn(grant,|cx| Ok(
    super::hosted_component::OriginalTrayAuthoringSource::close_slot(&mut tray_authoring,&read,revision,0,cx)
)).expect("Tray authoring close turn").expect("Tray authoring close")));
