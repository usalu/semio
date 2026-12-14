// 🏠️ Insert after space_profile commits, before retiring space placement or source.
let mut space_body=None;
assert_eq!(basin_turns!(cx,held.original_mut().unwrap().first_space_body_issued(
    &read,revision,space_placement.as_ref().unwrap(),space_profile.as_ref().unwrap(),&first_space,&mut space_body,cx)),Some([2325,2326,2327]));
assert_eq!(basin_turns!(cx,held.original_mut().unwrap().first_space_body_issued(
    &read,revision,space_placement.as_ref().unwrap(),space_profile.as_ref().unwrap(),&first_space,&mut space_body,cx)),Some([2325,2326,2327]));
let mut space_product=None;
assert_eq!(basin_turns!(cx,held.original_mut().unwrap().first_space_product_issued(
    &read,revision,space_placement.as_ref().unwrap(),space_body.as_ref().unwrap(),&first_space,&mut space_product,cx)),Some(2328));
assert_eq!(basin_turns!(cx,held.original_mut().unwrap().first_space_product_issued(
    &read,revision,space_placement.as_ref().unwrap(),space_body.as_ref().unwrap(),&first_space,&mut space_product,cx)),Some(2328));
// Continue next space while the prior space receipt is retained.
retire_sweep_states!(space_product,space_body);
