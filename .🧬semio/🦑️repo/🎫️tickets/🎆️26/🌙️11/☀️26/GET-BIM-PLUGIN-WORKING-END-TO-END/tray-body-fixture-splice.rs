// 🌀️ Insert before retiring tray_mesh and WC storey receipts.
let mut tray_body=None;
assert_eq!(basin_turns!(cx,held.original_mut().unwrap().first_tray_body_issued(
    &read,revision,0,tray_mesh.as_ref().unwrap(),storey.as_ref().unwrap(),&tray,&mut tray_body,cx)),Some([2313,2314]));
assert_eq!(basin_turns!(cx,held.original_mut().unwrap().first_tray_body_issued(
    &read,revision,0,tray_mesh.as_ref().unwrap(),storey.as_ref().unwrap(),&tray,&mut tray_body,cx)),Some([2313,2314]));
// Continue tray product here before retiring body and mesh.
retire_sweep_states!(tray_body);
