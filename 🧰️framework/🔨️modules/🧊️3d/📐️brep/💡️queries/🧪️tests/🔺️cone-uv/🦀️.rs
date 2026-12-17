//! 🔺️ Native inverse-cone and solid-classification regression.
use semio_framework_3d_brep_queries::{classification::point_in_solid,mass_properties::surface_uv};
use semio_framework_3d_brep_construction::primitives::make_cone;
use semio_framework_3d_brep_representation::{contract::PointClassification,topology::{Body,history::OpRecorder}};
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_vector::{Pnt3,Vec3,matrix::Frame3};
#[test]
fn cone_inverse_preserves_axial_parameter_and_single_nappe(){
 let frame=Frame3{origin:Pnt3::new(2.0,-3.0,4.0),x:Vec3::Y,y:Vec3::Z,z:Vec3::X};
 for line in include_str!("cases.csv").lines().skip(1){let v:Vec<f64>=line.split(',').map(|x|x.parse().unwrap()).collect();let(angle,u,axial)=(v[0],v[1],v[2]);let cone=Surface::Cone{frame,half_angle:angle};let point=cone.eval(u,axial);let inverse=surface_uv(&cone,point);assert!((inverse.y-axial).abs()<1e-12,"{line}");if axial>0.0{assert!(cone.eval(inverse.x,inverse.y).distance(point)<1e-11,"{line}")}else if axial<0.0{assert!(inverse.y<cone.domain().1.0)}else{assert_eq!(inverse.y,0.0)}}
}
#[test]
fn conical_face_classifies_screw_tip_interior_and_exterior(){
 let mut body=Body::new();let mut rec=OpRecorder::new();let solid=make_cone(&mut body,0.0025,0.006,&mut rec).unwrap();for(point,expected)in [(Pnt3::new(0.000625,0.0,0.003),PointClassification::Inside),(Pnt3::new(0.00225,0.0,0.003),PointClassification::Outside),(Pnt3::new(0.0,0.0,0.008),PointClassification::Outside)]{assert_eq!(point_in_solid(&body,solid,point,1e-6).unwrap(),expected,"{point:?}");}
}
