/// 🪵️ Confirms a stock-top blind box subtraction retains the floor and exterior at local and translated positions.
#[test]
fn mortiser_box_boundary_is_closed_and_conserves_material(){
 use semio_framework_3d_brep_engine::Brep;
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🧫️cases/hollow-chisel-mortiser.json")).unwrap();
 let [min,max]:[[f64;3];2]=serde_json::from_value(fixture["stock"].clone()).unwrap();let datum:[f64;3]=serde_json::from_value(fixture["datum"].clone()).unwrap();let dims:[f64;3]=std::array::from_fn(|i|max[i]-min[i]);let width=fixture["cut"]["width"].as_f64().unwrap();let length=fixture["cut"]["length"].as_f64().unwrap();let depth=fixture["cut"]["depth"].as_f64().unwrap();let volume=width*length*depth;
 for shift in [[0.0;3],[4.1,-3.2,1.3]] {
  let mut kernel=Brep::new();let blank=kernel.box_prim_sync(dims[0],dims[1],dims[2]).unwrap();let extra=Brep::annular_drill_tolerance()*4.0;
  let tool=kernel.box_prim_sync(length,width,depth+extra).unwrap();let low=[datum[0]-min[0],datum[1]-min[1]-width*0.5,dims[2]-depth];let tool=kernel.translate_sync(&tool,low).unwrap();let cut=kernel.compound_cut_sync(&blank,&[tool]).expect("exact blind mortise Boolean");kernel.validate_gate_sync(&cut).expect("closed blind mortise");let actual=kernel.precise_volume_sync(&blank).unwrap()-kernel.precise_volume_sync(&cut).unwrap();assert!((actual-volume).abs()<1e-12_f64.max(volume*1e-5),"removed {actual:e}, expected {volume:e}");
  let moved=kernel.translate_sync(&cut,std::array::from_fn(|i|min[i]+shift[i])).unwrap();kernel.validate_gate_sync(&moved).unwrap();let classify=|p:[f64;3]|format!("{:?}",kernel.classify_point_sync(&moved,std::array::from_fn(|i|p[i]+shift[i])).unwrap());let x=datum[0]+length*0.5;let y=datum[1];assert_eq!(classify([x,y,datum[2]-depth*0.5]),"Outside");assert_eq!(classify([x,y,datum[2]-depth-0.01]),"Inside");assert_eq!(classify([x,y+width*0.5+0.01,datum[2]-depth*0.5]),"Inside");assert_eq!(classify([datum[0]-0.01,y,datum[2]-depth*0.5]),"Inside");
 }
}
