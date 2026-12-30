use std::collections::BTreeMap;
#[derive(Clone, Debug)] struct CameraPosePreview { camera_id: String, rotation_wxyz: [f32;4], translation: [f32;3] }
#[derive(Debug)] struct Float32Buffer(Vec<f32>);
impl Float32Buffer { fn from_f32_slice(values: &[f32]) -> Self { Self(values.to_vec()) } }
#[derive(Debug)] struct SparseCloud { points: Float32Buffer, colors: Option<()> }
#[derive(Debug)] struct DenseCloud { positions: Float32Buffer, colors: Option<()>, confidence: Option<()>, classification: Option<()> }
#[derive(Debug)] struct CameraTrajectory { poses: Vec<CameraPosePreview> }
#[derive(Debug)] enum RemodelingMutation { Sparse(Option<SparseCloud>), Trajectory(Option<CameraTrajectory>), Dense(Option<DenseCloud>) }
fn replace_sparse(value: Option<SparseCloud>) -> RemodelingMutation { RemodelingMutation::Sparse(value) }
fn replace_trajectory(value: Option<CameraTrajectory>) -> RemodelingMutation { RemodelingMutation::Trajectory(value) }
fn replace_dense(value: Option<DenseCloud>) -> RemodelingMutation { RemodelingMutation::Dense(value) }
#[path = "../../../../../../../✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️reconstruction-session/🛰️provisional-view/🦀️.rs"] mod provisional_view;
#[test]
fn actual_mutations_preserve_uniform_boundary_samples() {
 for &(camera,count,limit) in &[(false,0,4096),(false,1,4096),(false,4095,4096),(false,4096,4096),(false,4097,4096),(false,5000,4096),(false,8193,4096),(true,255,256),(true,256,256),(true,257,256),(true,1000,256)] {
  let mut view=provisional_view::ProvisionalView::default();
  if camera { view.cameras=(0..count).map(|i|(i,CameraPosePreview{camera_id:i.to_string(),rotation_wxyz:[1.,0.,0.,0.],translation:[i as f32,0.,0.]})).collect(); }
  else { view.points=(0..count).map(|i|(i,[i as f64,0.,0.])).collect(); }
  let [RemodelingMutation::Sparse(Some(s)),RemodelingMutation::Trajectory(Some(t))]=view.mutations() else { panic!("publication kinds") };
  let got:Vec<usize>=if camera {t.poses.iter().map(|p|p.translation[0] as usize).collect()}else{s.points.0.chunks_exact(3).map(|p|p[0] as usize).collect()};
  let n=count.min(limit); assert_eq!(got.len(),n);
  for (i,&value) in got.iter().enumerate(){let expected=if n>1 {((i as u128*(count-1) as u128)/(n-1) as u128) as usize}else{0};assert_eq!(value,expected,"camera {camera}, count {count}, sample {i}");}
 }
 let mut view=provisional_view::ProvisionalView::default();view.points.insert(0,[f64::NAN,f64::INFINITY,f64::NEG_INFINITY]);
 let [RemodelingMutation::Sparse(Some(s)),_]=view.mutations() else{panic!("sparse")};assert!(s.points.0[0].is_nan() && s.points.0[1]==f32::INFINITY && s.points.0[2]==f32::NEG_INFINITY);
}
