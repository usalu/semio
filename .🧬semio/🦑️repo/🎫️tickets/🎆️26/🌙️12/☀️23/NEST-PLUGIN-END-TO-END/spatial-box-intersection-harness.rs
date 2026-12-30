#[path = "../../../../../../../✏️s/🔌️plugins/🪺️nest/⚙️engine/🔷️solid/📐️math/🦀️.rs"] mod math;
#[path = "../../../../../../../✏️s/🔌️plugins/🪺️nest/⚙️engine/🧊️spatial/🔢️subset-sum/📦️box-intersection.rs"] mod box_intersection;
use box_intersection::box_inside_box_volume as clip;
#[test] fn orthogonal() {
 let q = [0.0,0.0,0.0,1.0];
 assert_eq!(clip([20.0,10.0,30.0],[10.0,10.0,10.0],q,[100.0,80.0,60.0]),Some(6000.0));
 assert_eq!(clip([20.0,10.0,30.0],[90.0,10.0,10.0],q,[100.0,80.0,60.0]),Some(3000.0));
 assert_eq!(clip([20.0,10.0,30.0],[100.0,10.0,10.0],q,[100.0,80.0,60.0]),Some(0.0));
 assert_eq!(clip([20.0,10.0,30.0],[10.0,10.0,0.0],[0.0,0.0,1.0,0.0],[100.0,80.0,60.0]),Some(3000.0));
 let k = std::f64::consts::FRAC_1_SQRT_2;
 assert_eq!(clip([20.0,10.0,30.0],[10.0,0.0,0.0],[0.0,0.0,k,k],[100.0,80.0,60.0]),Some(6000.0));
 assert_eq!(clip([1.0;3],[0.0;3],[0.0;4],[1.0;3]),None);
 let a = std::f64::consts::PI / 8.0;
 let v = clip([1.0;3],[0.5,0.5-2.0_f64.sqrt()/2.0,0.0],[0.0,0.0,a.sin(),a.cos()],[1.0;3]).unwrap();
 assert!((v - (2.0*2.0_f64.sqrt()-2.0)).abs() < 1e-12, "{v}");
 let v3 = clip([2.0,1.5,1.3],[-0.2,0.15,0.1],[0.2,0.3,0.1,0.9],[1.0;3]).unwrap();
 assert!((v3 - 0.8609791138785184).abs() < 1e-12, "{v3}");
 for scale in [1e-6, 1.0, 1e6] {
  let value = clip([scale;3],[0.5*scale,(0.5-2.0_f64.sqrt()/2.0)*scale,0.0],[0.0,0.0,a.sin(),a.cos()],[scale;3]).unwrap();
  assert!((value / scale.powi(3) - (2.0*2.0_f64.sqrt()-2.0)).abs() < 1e-12);
 }
 let tangent = clip([1.0;3],[1.0+2.0_f64.sqrt()/2.0,0.0,0.0],[0.0,0.0,a.sin(),a.cos()],[1.0;3]).unwrap();
 assert!(tangent < 1e-25, "{tangent}");
 assert_eq!(clip([1.0;3],[2.0,0.0,0.0],[0.0,0.0,a.sin(),a.cos()],[1.0;3]),Some(0.0));
}
