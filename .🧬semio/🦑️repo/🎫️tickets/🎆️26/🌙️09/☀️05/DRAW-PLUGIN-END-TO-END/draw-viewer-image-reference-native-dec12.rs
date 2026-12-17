
#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_draw_drawing_scene::{preparation::DocumentSceneNode, raster::RasterSceneAsset};

    #[test]
    fn mounted_activation_hydration_viewer_image_names_the_prepared_asset() {
        let frame = SceneFrame::new(4.0, 5.0);
        let id = String::from("asset:seal");
        let plan = DocumentScenePlan {
            assets: vec![RasterSceneAsset {
                id: id.clone(),
                image: std::sync::Arc::new(semio_framework_pixels::PagedRaster {
                    width: 1, height: 1, samples: Default::default(),
                }),
            }],
            nodes: vec![DocumentSceneNode {
                source_path: vec![0], locked_ancestors: 0, id: "image".into(),
                groups: Vec::new(), transform: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
                opacity: 1.0, blend_mode: "normal".into(), visible: true,
                content: DocumentSceneContent::Image { asset: id, width: 4.0, height: 5.0 },
            }],
        };
        let row = [SceneBinding { node: 0, asset: Some(0) }];
        let source = SceneJsonSource { plan: &plan, rows: &row, frame: &frame };
        assert_eq!(source.object_key_at_path(&[1, 7], 0).unwrap(), "assetId");
        assert!(matches!(source.node_at_path(&[1, 7, 0]).unwrap(), JsonWriteNode::String("asset:seal")));
        let bad_row = [SceneBinding { node: 0, asset: Some(1) }];
        let source = SceneJsonSource { plan: &plan, rows: &bad_row, frame: &frame };
        assert!(source.node_at_path(&[1, 7, 0]).is_err());
    }
}
