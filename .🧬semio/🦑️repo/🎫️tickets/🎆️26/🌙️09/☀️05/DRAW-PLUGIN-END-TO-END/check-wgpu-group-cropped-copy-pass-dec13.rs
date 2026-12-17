#[derive(Clone, Copy)]
struct ScissorRect {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
}

#[test]
fn shared_copy_scissor_and_origin_match_the_gpu_fixture() {
    let bounds = ScissorRect { x: 1, y: 0, w: 2, h: 1 };
    let params = prepared_group_copy_parameters(bounds, [4, 1], [2, 1], 0.62, 2).unwrap();
    assert_eq!(params, [0.62_f32.to_bits(), 2, 1, 0]);
    assert_eq!(std::mem::size_of_val(&params), 16);
}

#[test]
fn invalid_attachment_extents_and_parameters_are_refused() {
    let bounds = ScissorRect { x: 1, y: 1, w: 2, h: 3 };
    for bad in [
        ScissorRect { x: 3, ..bounds },
        ScissorRect { y: 2, ..bounds },
        ScissorRect { h: 0, ..bounds },
        ScissorRect { x: u32::MAX, ..bounds },
    ] {
        assert!(prepared_group_copy_parameters(bad, [4, 4], [2, 3], 0.5, 1).is_none());
    }
    assert!(prepared_group_copy_parameters(bounds, [4, 4], [1, 3], 0.5, 1).is_none());
    assert!(prepared_group_copy_parameters(bounds, [4, 4], [2, 2], 0.5, 1).is_none());
    for invalid in [f32::NAN, f32::INFINITY, -0.5, 1.5] {
        assert!(prepared_group_copy_parameters(bounds, [4, 4], [2, 3], invalid, 1).is_none());
    }
    assert!(prepared_group_copy_parameters(bounds, [4, 4], [2, 3], 1.0, 16).is_none());
    assert!(prepared_group_copy_parameters(bounds, [4, 4], [2, 3], 1.0, 15).is_some());
}
