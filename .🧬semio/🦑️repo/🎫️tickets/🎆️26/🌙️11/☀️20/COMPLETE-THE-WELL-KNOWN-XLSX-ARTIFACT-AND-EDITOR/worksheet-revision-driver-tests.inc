use future_birth::WorksheetFutureBirth;
use revision::{WorksheetRevisionAuthority, WorksheetRevisionDriver, WorksheetRevisionStep};

#[test]
fn full_driver_keeps_lease_and_cursor_for_success_and_cancellation() {
    use std::sync::Mutex;
    for cancel in [false, true] {
        with_source(|owner, read, cx| {
            let mut source = None;
            assert!(Source::receive(read, owner, &mut source, cx).unwrap());
            let mut authority = None;
            assert!(WorksheetRevisionAuthority::receive_borrowed(read, source.as_ref().unwrap(), owner, &mut authority, cx).unwrap());
            let mut cursor = Some(Box::new(WorksheetAddressCursor { completed: false }));
            let identity = std::ptr::from_ref(cursor.as_deref().unwrap());
            let control = Arc::new(Mutex::new(RevisionPollTurn::default()));
            let mut producer_control = Some(Arc::clone(&control));
            let mut driver_control = Some(Arc::clone(&control));
            let mut birth = WorksheetFutureBirth::<Source>::default();
            let issuer = (read.generation, read.revision, owner);
            assert!(birth.allocate_borrowed(&mut cursor, &mut source, &mut producer_control, read, issuer, cx).unwrap());
            assert!(birth.publish_borrowed(&mut cursor, &mut source, &mut producer_control, read, issuer, cx).unwrap());
            let mut candidate = None;
            assert!(birth.take_output(&mut candidate, cx).unwrap());
            let mut driver = None;
            assert!(WorksheetRevisionDriver::receive(&mut candidate, &mut driver_control, &mut authority, &mut driver, cx).unwrap());
            let driver = driver.as_mut().unwrap();
            let mut returned = None;
            let foreign = WorksheetReadView { lease: Some((17, 29, 62)), ..read };
            let before = cx.work;
            assert_eq!(driver.step_borrowed(foreign, &mut returned, cx).unwrap(), WorksheetRevisionStep::CloseRequired);
            assert_eq!(cx.work, before);
            assert!(returned.is_none());
            assert_eq!(driver.step_borrowed(read, &mut returned, cx).unwrap(), WorksheetRevisionStep::Progress);
            cx.fuel = 1;
            assert_eq!(driver.step_borrowed(read, &mut returned, cx).unwrap(), WorksheetRevisionStep::Progress);
            if cancel {
                cx.cancelled = true;
                cx.retiring = true;
                assert!(driver.begin_close_borrowed(foreign, cx).is_err());
                assert!(driver.begin_close_borrowed(read, cx).unwrap());
                assert!(driver.close_step_borrowed(foreign, &mut returned, cx).is_err());
                assert_eq!(driver.step_borrowed(foreign, &mut returned, cx).unwrap(), WorksheetRevisionStep::CloseRequired);
            }
            let mut complete = false;
            for _ in 0..8 {
                let step = if cancel { driver.close_step_borrowed(read, &mut returned, cx) }
                else { driver.step_borrowed(read, &mut returned, cx) }.unwrap();
                if step == WorksheetRevisionStep::Complete { complete = true; break; }
            }
            assert!(complete);
            assert_eq!(driver.step_borrowed(foreign, &mut returned, cx).unwrap(), WorksheetRevisionStep::CloseRequired);

            let mut remainder = None;
            cx.retiring = true;
            assert!(driver.take_parts(&returned, &mut remainder, cx).unwrap());
            let mut remainder = remainder.unwrap();
            assert!(remainder.close_future(cx).unwrap());
            let mut driver_control = None;
            assert!(remainder.take_control(&mut driver_control, cx).unwrap());
            assert!(remainder.is_empty());
            let (cursor, source, poll_control, result) = returned.take().unwrap();
            assert_eq!(result, if cancel { Err("cancelled") } else { Ok(()) });
            assert_eq!(std::ptr::from_ref(cursor.as_ref()), identity);
            assert!(Arc::ptr_eq(&control, &poll_control));
            assert!(Arc::ptr_eq(&control, driver_control.as_ref().unwrap()));
            let mut source = Some(source);
            assert!(Source::release(read, &mut source, cx).unwrap());
            assert_eq!(Arc::strong_count(owner), 1);
        });
    }
}
