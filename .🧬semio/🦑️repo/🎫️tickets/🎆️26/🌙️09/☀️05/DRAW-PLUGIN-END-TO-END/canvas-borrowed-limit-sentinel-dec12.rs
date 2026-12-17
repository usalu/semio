#[cfg(test)]
mod paired_lane_limit_sentinel {
    use super::*;

    #[test]
    fn excess_first_lane_is_refused_before_any_segment_access() {
        struct Poison;
        impl ScenePageSegment for Poison {
            fn start(&self) -> usize { panic!("segment was visited") }
            fn end(&self) -> usize { panic!("segment was visited") }
            fn digest(&self) -> u64 { panic!("segment was visited") }
        }
        use semio_ui_scene::Canvas2dSceneLane as Lane;
        let large: Vec<_> = (0..=canvas2d_borrowed_page_segment_limit()).map(|_| Poison).collect();
        let small = [Poison];
        let text = "[]".to_owned();
        let lanes = [BorrowedCanvas2dLane { lane: Lane::Layers, payload: &text, digest: 0, segments: &large }, BorrowedCanvas2dLane { lane: Lane::RasterSources, payload: &text, digest: 0, segments: &small }];
        let spine = semio_ui_scene::Canvas2dScene::base(0.0, 0.0, 1.0, "[]".into());
        let requests = WindowResourceRequests { window_id: "window", body_key: "body", requests: &[] };
        assert!(canvas2d_surface_from_borrowed_lanes("scene", spine, &lanes, "Drawing", None, &requests).is_err());
    }
}
