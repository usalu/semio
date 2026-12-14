// 💡️ Insert before entering the Dining Table continuation, after Lamp 2 override.
let lamp1_family=family;
let lamp1_body=body.as_ref().unwrap();
let lamp1_product=product.as_ref().unwrap();
let lamp2_family=family2;
let lamp2_body=body2.as_ref().unwrap();
let lamp2_product=product2.as_ref().unwrap();

// 💡️ Insert at the tray type fixture marker, before retiring any retained receipt.
let mut lighting=None;
assert_eq!(basin_turns!(cx,held.original_mut().unwrap().first_lighting_system_issued(
    &read,0,tray_type.as_ref().unwrap(),tray_body.as_mut().unwrap(),tray_product.as_ref().unwrap(),
    lamp1_family,lamp1_body,lamp1_product,lamp2_family,lamp2_body,lamp2_product,&mut lighting,cx
)),Some([2319,2320,2321]));
assert_eq!(basin_turns!(cx,held.original_mut().unwrap().first_lighting_system_issued(
    &read,0,tray_type.as_ref().unwrap(),tray_body.as_mut().unwrap(),tray_product.as_ref().unwrap(),
    lamp1_family,lamp1_body,lamp1_product,lamp2_family,lamp2_body,lamp2_product,&mut lighting,cx
)),Some([2319,2320,2321]));
// Continue next IFC space here while Lighting proof is retained.
retire_sweep_states!(lighting);
