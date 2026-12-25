//! 🧪️ Cropping inline clouds keeps every column in step with its positions.

use super::*;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;

fn crop(scene: RemodelingSnapshot) -> CroppedClouds {
    let mut crop = CloudCrop::new(Arc::new(scene), [0.0; 3], [0.0, 0.0, 0.0, 1.0], [1.0; 3]);
    while crop.step().expect("readable") {}
    crop.finish()
}

#[test]
fn points_outside_the_box_leave_with_their_colours_confidence_and_class() {
    let mut scene = RemodelingSnapshot::default();
    let positions = Float32Buffer::from_f32_slice(&[0.0, 0.0, 0.0, 9.0, 0.0, 0.0, 0.5, 0.5, 0.5]);
    scene.results.sparse = Some(SparseCloud { points: positions.clone(), colors: Some(ByteBuffer(vec![1, 1, 1, 2, 2, 2, 3, 3, 3])) });
    scene.results.dense = Some(DenseCloud { positions, colors: Some(ByteBuffer(vec![4, 4, 4, 5, 5, 5, 6, 6, 6])), confidence: Some(Float32Buffer::from_f32_slice(&[0.1, 0.2, 0.3])), classification: Some(ByteBuffer(vec![0, 2, 6])) });
    let cropped = crop(scene);
    let kept = Float32Buffer::from_f32_slice(&[0.0, 0.0, 0.0, 0.5, 0.5, 0.5]);
    assert_eq!(cropped.sparse, Some(Some(SparseCloud { points: kept.clone(), colors: Some(ByteBuffer(vec![1, 1, 1, 3, 3, 3])) })));
    assert_eq!(cropped.dense, Some(Some(DenseCloud { positions: kept, colors: Some(ByteBuffer(vec![4, 4, 4, 6, 6, 6])), confidence: Some(Float32Buffer::from_f32_slice(&[0.1, 0.3])), classification: Some(ByteBuffer(vec![0, 6])) })));
}

#[test]
fn a_cloud_inside_the_box_stays_and_one_outside_is_removed() {
    let mut scene = RemodelingSnapshot::default();
    scene.results.sparse = Some(SparseCloud { points: Float32Buffer::from_f32_slice(&[0.0; 3]), colors: None });
    scene.results.dense = Some(DenseCloud { positions: Float32Buffer::from_f32_slice(&[5.0; 3]), ..Default::default() });
    let cropped = crop(scene);
    assert_eq!((cropped.sparse, cropped.dense), (None, Some(None)));
}
