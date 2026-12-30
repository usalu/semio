//! 🧪 Staged real-framework law; requires linked pixels, value and value/testkit crates.
use semio_framework_pixels::PagedRaster;
use semio_framework_value::{PagedListReservationOutcome, RetainedCloneGrant, RetainedCloneStep, RetirementDemand};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value::effect_fixture::{settled, with_effect};

fn grant(d: RetirementDemand) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth }
}

#[test]
fn rgba_page_boundary_grants_and_terminal_retirement() {
    let mut raster = PagedRaster { width: 1025, height: 1, ..Default::default() };
    let mut allocated = 0usize;
    for i in 0..1025u32 {
        while !raster.samples.has_reserved_slot() {
            let d = RetirementDemand { copy_bytes: raster.samples.next_reserve_copy_byte_demand().unwrap(), capacity_bytes: raster.samples.next_allocation_bytes().unwrap(), depth: raster.samples.next_reserve_depth_demand().unwrap(), ..Default::default() };
            let work = raster.samples.reserve_one_work_demand().unwrap();
            assert!(d.capacity_bytes <= 1024 * 1024 && d.copy_bytes <= 1024 * 1024);
            let before = (raster.samples.len(), raster.samples.capacity(), raster.samples.allocated_bytes());
            let mut denied = grant(d); denied.maximum_items = 0;
            let turn = with_effect(denied, work, &mut None, |effect| raster.samples.reserve_one_funded(effect));
            assert!(matches!(turn.result.unwrap(), PagedListReservationOutcome::Denied));
            assert_eq!(before, (raster.samples.len(), raster.samples.capacity(), raster.samples.allocated_bytes()));
            if d.capacity_bytes > 0 {
                let mut short = grant(d); short.maximum_capacity_bytes -= 1;
                let turn = with_effect(short, work, &mut None, |effect| raster.samples.reserve_one_funded(effect));
                assert!(matches!(turn.result.unwrap(), PagedListReservationOutcome::Denied));
                assert_eq!(before, (raster.samples.len(), raster.samples.capacity(), raster.samples.allocated_bytes()));
            }
            let mut actual = None;
            let turn = with_effect(grant(d), work, &mut actual, |effect| raster.samples.reserve_one_funded(effect));
            let PagedListReservationOutcome::Ready(progress) = turn.result.unwrap() else { panic!("funded reserve denied") };
            assert_eq!(progress.retained_capacity_bytes, actual.unwrap_or(0));
            allocated += progress.retained_capacity_bytes;
        }
        let d = raster.samples.push_reserved_source_demand().unwrap();
        let work = raster.samples.push_reserved_source_work_demand().unwrap();
        let mut donor = Some([(i % 251) as u8, 2, 3, 255]);
        let mut short = grant(d); short.maximum_copy_bytes -= 1;
        let turn = with_effect(short, work, &mut None, |effect| raster.samples.push_reserved_effect(&mut donor, effect));
        assert!(matches!(turn.result.unwrap(), RetainedCloneStep::Progress(_)));
        assert!(donor.is_some());
        let turn = with_effect(grant(d), work, &mut None, |effect| raster.samples.push_reserved_effect(&mut donor, effect));
        assert!(matches!(turn.result.unwrap(), RetainedCloneStep::Complete(_)));
        assert!(donor.is_none());
    }
    assert_eq!(raster.samples.len(), 1025);
    for i in [0usize, 1, 1022, 1023, 1024] { assert_eq!(raster.samples.get(i), Some(&[(i % 251) as u8, 2, 3, 255])); }
    let mut owner = ControlledRetirement::new(Some(raster)).unwrap_or_else(|_| panic!("controlled admission refused"));
    let mut released = 0usize;
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { break; }
        let body = 1024 * 1024;
        let d = owner.next_demand(body).unwrap();
        let work = owner.next_computational_work(body).unwrap();
        assert!(d.copy_bytes <= body && d.capacity_bytes <= body && d.release_bytes <= body);
        let mut actual = None;
        let turn = with_effect(grant(d), work.max(1), &mut actual, |effect| settled(owner.step(body, effect)));
        let progress = turn.result.unwrap().progress();
        assert_eq!(actual.unwrap_or(0), progress.retained_capacity_bytes);
        allocated += progress.retained_capacity_bytes;
        released += progress.released_bytes;
    }
    assert!(owner.terminal_is_empty());
    assert_eq!(released, allocated);
}
