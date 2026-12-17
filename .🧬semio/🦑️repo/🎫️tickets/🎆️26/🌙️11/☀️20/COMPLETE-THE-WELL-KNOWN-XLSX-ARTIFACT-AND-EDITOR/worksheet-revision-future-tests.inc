use future_birth::WorksheetFutureBirth;

#[test]
fn reserved_pinned_future_returns_same_cursor_owner_and_control() {
    use std::{sync::Mutex, task::{Context, Poll, Waker}};
    with_source(|owner, read, cx| {
        let mut source = None;
        assert!(Source::receive(read, owner, &mut source, cx).unwrap());
        let initial_count = Arc::strong_count(owner);
        let mut cursor = Some(Box::new(WorksheetAddressCursor { completed: false }));
        let cursor_identity = std::ptr::from_ref(cursor.as_deref().unwrap());
        let mut control = Some(Arc::new(Mutex::new(RevisionPollTurn::default())));
        let poll_control = Arc::clone(control.as_ref().unwrap());
        let mut birth = WorksheetFutureBirth::<Source>::default();
        let authority = (read.generation, read.revision, owner);
        let demand = WorksheetFutureBirth::allocation_demand(&cursor, &source, &control).unwrap();
        cx.budget = demand.copy_bytes - 1;
        assert!(!birth.allocate_borrowed(&mut cursor, &mut source, &mut control, read, authority, cx).unwrap());
        assert_eq!(Arc::strong_count(owner), initial_count);
        assert!(cursor.is_some() && control.is_some() && source.is_some());
        cx.budget = usize::MAX;
        assert!(birth.allocate_borrowed(&mut cursor, &mut source, &mut control, read, authority, cx).unwrap());
        let foreign = WorksheetReadView { lease: Some((17, 29, 62)), ..read };
        assert!(birth.publish_borrowed(&mut cursor, &mut source, &mut control, foreign, authority, cx).is_err());
        assert!(birth.is_vacant());
        assert!(cursor.is_some() && control.is_some() && source.is_some());
        assert!(birth.publish_borrowed(&mut cursor, &mut source, &mut control, read, authority, cx).unwrap());
        assert!(cursor.is_none() && source.is_none() && control.is_none());
        assert!(birth.publish_borrowed(&mut cursor, &mut source, &mut control, read, authority, cx).unwrap());
        assert!(birth.publish_borrowed(&mut cursor, &mut source, &mut control, foreign, authority, cx).is_err());

        let mut output = None;
        assert!(birth.take_output(&mut output, cx).unwrap());
        let mut future = output.as_mut().unwrap().future.take().unwrap();
        assert_eq!(std::alloc::Layout::for_value(future.as_ref().get_ref()).size(), demand.capacity_bytes);
        let mut context = Context::from_waker(Waker::noop());
        assert!(future.as_mut().poll(&mut context).is_pending());
        poll_control.lock().unwrap().funded = true;
        assert!(future.as_mut().poll(&mut context).is_pending());
        poll_control.lock().unwrap().funded = true;
        let Poll::Ready((returned, held, returned_control, result)) = future.as_mut().poll(&mut context) else { panic!("paid return") };
        assert!(result.is_ok());
        assert_eq!(std::ptr::from_ref(returned.as_ref()), cursor_identity);
        assert!(Arc::ptr_eq(&returned_control, &poll_control));
        assert!(held.matches_active(read, cx));
        let mut source = Some(held);
        assert!(Source::release(read, &mut source, cx).unwrap());
        assert_eq!(Arc::strong_count(owner), initial_count - 1);
    });
}

#[test]
fn command_still_instantiates_its_owned_source_future() {
    use std::{sync::Mutex, task::{Context, Waker}};
    with_source(|owner, read, cx| {
        let mut cursor = Some(Box::new(WorksheetAddressCursor { completed: false }));
        let mut source = Some(OriginalWorksheetRead { owner: Arc::clone(owner), binding: read.binding });
        let poll_control = Arc::new(Mutex::new(RevisionPollTurn::default()));
        let mut control = Some(Arc::clone(&poll_control));
        let mut birth = WorksheetFutureBirth::default();
        assert!(birth.allocate(&mut cursor, &mut source, &mut control, read.generation, read.revision, owner, cx).unwrap());
        assert!(birth.publish(&mut cursor, &mut source, &mut control, read.generation, read.revision, owner, cx).unwrap());
        let mut output = None;
        assert!(birth.take_output(&mut output, cx).unwrap());
        let mut future = output.as_mut().unwrap().future.take().unwrap();
        let mut context = Context::from_waker(Waker::noop());
        poll_control.lock().unwrap().funded = true;
        assert!(future.as_mut().poll(&mut context).is_pending());
        poll_control.lock().unwrap().funded = true;
        assert!(future.as_mut().poll(&mut context).is_ready());
    });
}
