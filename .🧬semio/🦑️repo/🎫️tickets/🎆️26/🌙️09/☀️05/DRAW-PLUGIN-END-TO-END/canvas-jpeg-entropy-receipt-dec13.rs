#[cfg(measured_entropy)]
#[test]
fn truncated_entropy_keeps_its_measured_receipt() {
    let mut source = std::fs::read(std::env::var("JPEG_INPUT").unwrap()).unwrap();
    source.truncate(source.len() / 2);
    let input = JpegDecodeInput { data: source, max_pixels: 1 << 20, max_bytes: 1 << 22, max_segments: 65536, max_working_bytes: 1 << 28 };
    let mut owner = ControlledRetirement::new(JpegDecodeJob::new(input).unwrap()).unwrap_or_else(|_| panic!("owner"));
    let mut rejected = false;
    for _ in 0..1_000_000 {
        let job = owner.original_mut().unwrap();
        let phase = job.progress().phase;
        let grant = RetainedCloneGrant {
            maximum_items: 1, maximum_copy_bytes: job.next_copy_byte_demand(),
            maximum_capacity_bytes: job.next_capacity_byte_demand(), maximum_release_bytes: 1 << 20,
            maximum_depth: job.next_depth_demand().max(1),
        };
        let quote = job.next_work_demand();
        let at = job.at;
        let turn = effect::with_effect(grant, quote, &mut None, |effect| job.advance_one(effect));
        assert!(turn.reconciled);
        if phase == "entropy" {
            assert_eq!(turn.work, u128::from(job.read_since(at)));
        }
        if let Err(error) = turn.result {
            assert!(matches!(error, JpegDecodeError::Content(_)));
            assert_eq!(phase, "entropy");
            assert!(job.progress().blocks > 0);
            rejected = true;
            break;
        }
    }
    assert!(rejected);
    retire(&mut owner);
}
