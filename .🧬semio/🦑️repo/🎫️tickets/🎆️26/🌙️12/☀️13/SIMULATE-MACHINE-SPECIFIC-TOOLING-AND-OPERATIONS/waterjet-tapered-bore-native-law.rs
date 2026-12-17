#[test]
fn waterjet_tapered_through_bore_matches_parry_and_closed_boundary(){
    use parry3d::shape::Cone;
    use semio_framework_3d_brep_representation::contract::PointClassification;
    let mut kernel=Brep::new();
    let stock=kernel.box_prim_sync(4.0,4.0,2.0).unwrap();
    let cut=kernel.top_entry_tapered_bore_sync(&stock,[2.0,2.0,2.0],0.5,0.25).unwrap();
    kernel.validate_gate_sync(&cut).unwrap();
    let full=Cone::new(2.0,0.5).mass_properties(1.0).mass();
    let small=Cone::new(1.0,0.25).mass_properties(1.0).mass();
    let expected=(full-small) as f64;
    assert!((kernel.volume(&stock).unwrap()-kernel.volume(&cut).unwrap()-expected).abs()<1e-5);
    assert_eq!(kernel.classify_point_sync(&cut,[2.0,2.0,1.0]).unwrap(),PointClassification::Outside);
    assert_eq!(kernel.classify_point_sync(&cut,[2.6,2.0,1.0]).unwrap(),PointClassification::Inside);
    assert_eq!(kernel.classify_point_sync(&cut,[2.3,2.0,1.0]).unwrap(),PointClassification::Outside);
    assert_eq!(kernel.classify_point_sync(&cut,[2.45,2.0,1.0]).unwrap(),PointClassification::Inside);
    let moved=kernel.translate_sync(&stock,[-3.0,5.0,-2.0]).unwrap();
    let moved_cut=kernel.top_entry_tapered_bore_sync(&moved,[-1.0,7.0,0.0],0.5,0.25).unwrap();
    kernel.validate_gate_sync(&moved_cut).unwrap();
    assert_eq!(kernel.classify_point_sync(&moved_cut,[-1.0,7.0,-1.0]).unwrap(),PointClassification::Outside);
    assert!(kernel.top_entry_tapered_bore_sync(&stock,[0.5,2.0,2.0],0.5,0.25).is_err());
    let cylinder=kernel.top_entry_tapered_bore_sync(&stock,[2.0,2.0,2.0],0.5,0.5).unwrap();
    kernel.validate_gate_sync(&cylinder).unwrap();
    let removed=kernel.volume(&stock).unwrap()-kernel.volume(&cylinder).unwrap();
    assert!((removed-std::f64::consts::PI*0.5*0.5*2.0).abs()<1e-5);
    assert!(removed>expected);
    assert_eq!(kernel.classify_point_sync(&cylinder,[2.0,2.0,0.01]).unwrap(),PointClassification::Outside);
    assert_eq!(kernel.classify_point_sync(&cylinder,[2.0,2.0,1.99]).unwrap(),PointClassification::Outside);
}
