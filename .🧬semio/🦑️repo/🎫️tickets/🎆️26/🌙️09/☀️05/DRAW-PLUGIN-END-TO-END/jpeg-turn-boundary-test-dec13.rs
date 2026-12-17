#[path = "EFFECT_PATH"] mod effect;
#[test]
fn allocation_phase_is_one_turn() {
    let input = JpegDecodeInput { data: vec![255,216,255,217], max_pixels: 1, max_bytes: 4, max_segments: 1, max_working_bytes: 256 };
    let mut job = JpegDecodeJob::new(input).unwrap();
    job.phase = "allocate";
    job.width = 1;
    job.height = 1;
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 8, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 0, maximum_depth: 64 };
    let (progress, receipt) = effect::with_effect(grant, 4096, &mut None, |effect| job.advance(effect)).unwrap();
    assert_eq!(progress.phase, "initialize");
    let vectors = include_str!("VECTOR_PATH");
    let line = vectors.lines().nth(if cfg!(old_schedule) { 1 } else { 2 }).unwrap();
    let fields: Vec<_> = line.split(',').collect();
    assert_eq!(receipt.copied_items, fields[1].parse::<usize>().unwrap());
    assert_eq!(job.image.pixels.len(), 0);
    let (_, initialized) = effect::with_effect(grant, 4096, &mut None, |effect| job.advance(effect)).unwrap();
    assert_eq!(initialized.copied_bytes, 4);
    assert_eq!(job.image.pixels.len(), 4);
}
