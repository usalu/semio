/// 🔩️ Proves a piloted stepped bore as an actual closed boundary, including the retained through passage.
#[test]
fn pillar_counterbore_boolean_retains_the_pilot_and_exact_annular_removal() {
    use semio_framework_3d_brep_engine::Brep;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️cases/pillar-drill-counterbore.json")).unwrap();
    let radius = fixture["bore"]["radius"].as_f64().unwrap();
    let outer = fixture["cut"]["diameter"].as_f64().unwrap() * 0.5;
    let depth = fixture["cut"]["depth"].as_f64().unwrap();
    let stock: [[f64;3];2] = serde_json::from_value(fixture["stock"].clone()).unwrap();
    let station: [f64;3] = serde_json::from_value(fixture["station"].clone()).unwrap();
    for shift in [[0.0,0.0,0.0],[4.5,-3.2,1.1]] {
        let mut kernel = Brep::new();
        let [width,length,height] = std::array::from_fn(|i|stock[1][i]-stock[0][i]);
        let local = kernel.box_prim_sync(width,length,height).unwrap();
        let origin = std::array::from_fn(|i|stock[0][i]+shift[i]);
        let blank = kernel.translate_sync(&local,origin).unwrap();
        let entry = std::array::from_fn(|i|station[i]+shift[i]);
        let pilot = kernel.top_entry_bore_sync(&blank,entry,radius,origin[2]-0.001,origin[2]-0.002).unwrap();
        kernel.topological_open_bore(pilot.as_str()).expect("certified through pilot");
        let before = kernel.precise_volume_sync(&pilot).unwrap();
        let near_origin = origin.map(|x|-x);
        let work = kernel.translate_sync(&pilot,near_origin).unwrap();
        let cutter = kernel.cylinder_prim_sync(outer,depth+Brep::annular_drill_tolerance()*4.0).unwrap();
        let placed = kernel.translate_sync(&cutter,[entry[0]-origin[0],entry[1]-origin[1],height-depth]).unwrap();
        let result = kernel.compound_cut_sync(&work,&[placed]).expect("exact stepped Boolean");
        kernel.validate_gate_sync(&result).expect("closed stepped boundary");
        let removed = before-kernel.precise_volume_sync(&result).unwrap();
        let expected = std::f64::consts::PI*(outer*outer-radius*radius)*depth;
        assert!((removed-expected).abs()<=1e-12_f64.max(expected*1e-5),"removed {removed:e} expected {expected:e}");
        let x=entry[0]-origin[0]; let y=entry[1]-origin[1];
        let contains=|p|format!("{:?}",kernel.classify_point_sync(&result,p).unwrap());
        assert_eq!(contains([x+(outer+radius)*0.5,y,height-depth*0.5]),"Outside");
        assert_eq!(contains([x+(outer+radius)*0.5,y,height-depth*1.5]),"Inside");
        assert_eq!(contains([x,y,height-depth*1.5]),"Outside");
        assert_eq!(contains([x+outer*1.5,y,height-depth*0.5]),"Inside");
        assert!(kernel.topological_open_bore(result.as_str()).is_none(),"do not reuse an unstepped bore certificate");
    }
}
