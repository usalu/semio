#[path = "../../../../../../../✏️s/🔌️plugins/🪺️nest/⚙️engine/🔷️solid/📐️math/🦀️.rs"] mod math;
#[path = "../../../../../../../✏️s/🔌️plugins/🪺️nest/⚙️engine/🧊️spatial/🔢️subset-sum/📦️box-intersection.rs"] mod intersection;
use intersection::box_inside_cylinder_volume as clip;
#[test] fn analytic_cylinder() {
 let q = [0.0,0.0,0.0,1.0];
 let cases = [([2.0,2.0,1.0],[0.0,0.0,0.0],std::f64::consts::PI),([1.0,1.0,1.0],[1.0,1.0,0.0],std::f64::consts::PI/4.0),([2.0,1.0,1.0],[0.0,1.0,0.0],std::f64::consts::PI/2.0),([1.0,1.0,1.0],[2.0,0.0,0.0],0.0),([1.0,1.0,1.0],[0.5,0.5,0.0],1.0),([1.0,1.0,2.0],[1.0,1.0,-0.5],std::f64::consts::PI/4.0)];
 for (size,pos,expected) in cases { let got=clip(size,pos,q,1.0,1.0).unwrap(); assert!((got-expected).abs()<1e-12,"{got} != {expected}"); }
 let v=clip([1.1,1.4,1.0],[0.2,0.3,0.0],q,1.0,1.0).unwrap(); assert!((v-1.5317963778154682).abs()<1e-12,"{v}");
 let k=std::f64::consts::FRAC_1_SQRT_2;
 assert!((clip([1.0,1.0,1.0],[1.0,0.0,0.0],[0.0,0.0,k,k],1.0,1.0).unwrap()-std::f64::consts::PI/4.0).abs()<1e-12);
 assert_eq!(clip([1.0;3],[0.0;3],[0.0,0.0,0.2,0.9],1.0,1.0),None);
 assert_eq!(clip([1.0;3],[0.0;3],[0.0;4],1.0,1.0),None);
}

#[test] fn oblique_containment_and_separation() {
 let q = [0.0, 0.0, 0.2, 0.9];
 assert_eq!(clip([0.1;3],[0.9,0.9,0.4],q,1.0,1.0),Some(0.0010000000000000002));
 assert_eq!(clip([0.2;3],[4.0,4.0,0.4],q,1.0,1.0),Some(0.0));
 assert_eq!(clip([0.2;3],[0.9,0.9,2.0],q,1.0,1.0),Some(0.0));
 assert_eq!(clip([1.0;3],[0.0;3],q,1.0,1.0),None);
 assert_eq!(clip([0.2;3],[1.0,1.0,0.0],q,1.0,1.0),None);
}
