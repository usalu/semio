export const nativeLaw = `
/// 🔩️ Checks closed steel members on opposite sides of the exact stud contact plane.
#[test]
fn stud_welder_publishes_separate_closed_contact_members(){
 use semio_framework_3d_brep_engine::Brep;
 let f:serde_json::Value=serde_json::from_str(include_str!("../../🧫️cases/stud-welder-axial-contact.json")).unwrap();
 let bounds:[[f64;3];2]=serde_json::from_value(f["base"]["bounds"].clone()).unwrap();let datum:[f64;3]=serde_json::from_value(f["datum"].clone()).unwrap();
 let radius=f["stud"]["radius"].as_f64().unwrap();let length=f["stud"]["length"].as_f64().unwrap();
 let dims:[f64;3]=std::array::from_fn(|i|bounds[1][i]-bounds[0][i]);
 for shift in [[0.0;3],[4.1,-3.3,1.3]]{
  let moved=|p:[f64;3]|std::array::from_fn(|i|p[i]+shift[i]);let mut kernel=Brep::new();
  let b=kernel.box_prim_sync(dims[0],dims[1],dims[2]).unwrap();let base=kernel.translate_sync(&b,moved(bounds[0])).unwrap();
  let cylinder=kernel.cylinder_prim_sync(radius,length).unwrap();let stud=kernel.translate_sync(&cylinder,moved(datum)).unwrap();
  kernel.validate_gate_sync(&base).expect("closed base");kernel.validate_gate_sync(&stud).expect("closed stud");
  let volume=kernel.precise_volume_sync(&stud).unwrap();let expected=std::f64::consts::PI*radius*radius*length;assert!((volume-expected).abs()<=1e-12_f64.max(expected*1e-5));
  let classify=|shape:&_,p|format!("{:?}",kernel.classify_point_sync(shape,moved(p)).unwrap());
  let above=[datum[0]+radius*0.25,datum[1]+radius*0.1,datum[2]+0.001];let below=[above[0],above[1],datum[2]-0.001];
  assert_eq!(classify(&stud,above),"Inside");assert_eq!(classify(&base,above),"Outside");
  assert_eq!(classify(&stud,below),"Outside");assert_eq!(classify(&base,below),"Inside");
 }
}
`;
