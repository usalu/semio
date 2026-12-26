
#[semio_framework_async_macros::async_test]
async fn a_face_with_too_many_corners_is_refused_before_it_is_triangulated() {
    let corners = super::scene::MAXIMUM_FACE_CORNERS + 1;
    let mut obj: String = (0..corners).map(|i| format!("v {} {} 0\n", (i as f32).cos(), (i as f32).sin())).collect();
    obj.push_str(&format!("f {}\n", (1..=corners).map(|i| i.to_string()).collect::<Vec<_>>().join(" ")));
    let error = import_file("disc.obj", obj.as_bytes()).and_then(super::scene::snapshot_from_scene).expect_err("oversized face");
    assert_eq!(error.problem, LowpolyFaultKind::MediaFaceTooLarge);
}

#[semio_framework_async_macros::async_test]
async fn more_faces_than_one_import_may_hold_are_refused() {
    let mut obj = String::from("v 0 0 0\nv 1 0 0\nv 0 1 0\n");
    obj.push_str(&"f 1 2 3\n".repeat(super::scene::MAXIMUM_IMPORT_FACES + 1));
    let error = import_file("large.obj", obj.as_bytes()).and_then(super::scene::snapshot_from_scene).expect_err("too many faces");
    assert_eq!(error.problem, LowpolyFaultKind::MediaTooLarge);
}

/// 🧨️ A ZIP of one member that declares `size` unpacked bytes behind an empty deflate stream.
fn declaring(name: &str, size: u32) -> Vec<u8> {
    let sizes = [0, 2, size].map(u32::to_le_bytes).concat();
    let length = (name.len() as u16).to_le_bytes();
    let mut zip = [b"PK\x03\x04".as_slice(), &[20, 0, 0, 0, 8, 0, 0, 0, 0, 0], &sizes, &length, &[0, 0], name.as_bytes(), &[3, 0]].concat();
    let offset = zip.len() as u32;
    let directory = [b"PK\x01\x02".as_slice(), &[20, 0, 20, 0, 0, 0, 8, 0, 0, 0, 0, 0], &sizes, &length, &[0; 16], name.as_bytes()].concat();
    let length = (directory.len() as u32).to_le_bytes();
    zip.extend([directory.as_slice(), b"PK\x05\x06", &[0, 0, 0, 0, 1, 0, 1, 0], &length, &offset.to_le_bytes(), &[0, 0]].concat());
    zip
}

/// 🧨️ The declared size alone refuses it: the member holds nothing that could be inflated to that size.
#[semio_framework_async_macros::async_test]
async fn an_archive_is_not_unpacked_beyond_its_budget() {
    let bomb = declaring("bomb.obj", u32::try_from(super::exchange::MAXIMUM_ARCHIVE_BYTES + 1).unwrap());
    let error = import_file("bomb.zip", &bomb).expect_err("archive budget");
    assert_eq!(error.problem, LowpolyFaultKind::MediaTooLarge);
}
