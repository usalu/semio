//! 🧪 Compares canonical revision hashing against an independently materialized worksheet sequence.
use semio_s_artifact_stdio_xlsx_base_vocabulary::revision::{MaterializedRevisionView, RevisionHashStream, WorksheetCellReplacementView, WorksheetChildInsertion, WorksheetInsertionView, XmlNode, XmlRevisionView};

fn element(name: &str, children: Vec<XmlNode>) -> XmlNode {
    XmlNode::Element { name: name.into(), attrs: Vec::new(), children }
}

fn node(value: &str) -> XmlNode {
    element("c", vec![element("v", vec![XmlNode::Text { text: value.into() }])])
}

fn worksheet(cells: Vec<XmlNode>) -> XmlNode {
    element("worksheet", vec![element("sheetData", vec![element("row", cells)])])
}

fn stream(view: &impl XmlRevisionView, path: &[usize]) -> u64 {
    let mut revision = RevisionHashStream::default();
    revision.append_address_in(view, path).unwrap();
    revision.hash_value()
}

#[test]
fn inserted_and_replaced_worksheet_hashes_follow_effective_sequence() {
    let original = worksheet(vec![node("1"), node("2")]);
    let inserted = node("3");
    let changed = node("9");
    let newest = node("10");
    let original_view = MaterializedRevisionView::new(&original);
    let data = original_view.child(original_view.root(), 0).unwrap();
    let row = original_view.child(data, 0).unwrap();
    let replaced = original_view.child(row, 1).unwrap();
    let insertion = WorksheetInsertionView::new(
        &original, &inserted, WorksheetChildInsertion::Cell { sheet_data: 0, row: 0, cell: 2 },
    ).unwrap();
    let first = WorksheetCellReplacementView::new(insertion, [0, 0, 1], replaced, &changed).unwrap();
    let second = WorksheetCellReplacementView::new(first, [0, 0, 1], &changed, &newest).unwrap();
    let materialized_first = worksheet(vec![node("1"), node("9"), node("3")]);
    let materialized_second = worksheet(vec![node("1"), node("10"), node("3")]);
    for path in [&[][..], &[0, 0, 1][..]] {
        assert_eq!(stream(&first, path), stream(&MaterializedRevisionView::new(&materialized_first), path));
        assert_eq!(stream(&second, path), stream(&MaterializedRevisionView::new(&materialized_second), path));
        assert_ne!(stream(&first, path), stream(&second, path));
    }
}

#[test]
fn retained_revision_returns_owners_after_success_staleness_and_cancellation() {
    use semio_s_artifact_stdio_xlsx_base_vocabulary::revision::{
        RevisionPollTurn, WorksheetReplacementSources, poll_original_replaced_insertion_revision_seeded_guarded,
    };
    use std::{future::Future, pin::pin, sync::{Mutex, atomic::{AtomicBool, Ordering}}, task::{Context, Poll, Waker}};

    let path = [0, 0, 1];
    let expected = worksheet(vec![node("1"), node("9"), node("3")]);
    let expected = stream(&MaterializedRevisionView::new(&expected), &path);
    for mode in [None, Some("revision source authority changed"), Some("revision cancelled")] {
        let owners = Box::new((worksheet(vec![node("1"), node("2")]), node("3"), node("9")));
        let original = std::ptr::from_ref(owners.as_ref());
        let turns = Mutex::new(RevisionPollTurn::default());
        let current = AtomicBool::new(true);
        fn select(owners: &Box<(XmlNode, XmlNode, XmlNode)>) -> Option<WorksheetReplacementSources<'_>> {
            let view = MaterializedRevisionView::new(&owners.0);
            let replaced = [0, 0, 1].into_iter().try_fold(view.root(), |node, index| view.child(node, index))?;
            Some(WorksheetReplacementSources { worksheet: &owners.0, inserted: &owners.1, expected: replaced, replacement: &owners.2 })
        }
        let mut future = pin!(poll_original_replaced_insertion_revision_seeded_guarded(
            owners, select, path, RevisionHashStream::default(), &turns,
            |_| current.load(Ordering::Relaxed), WorksheetChildInsertion::Cell { sheet_data: 0, row: 0, cell: 2 }, path,
        ));
        let mut cx = Context::from_waker(Waker::noop());
        assert!(future.as_mut().poll(&mut cx).is_pending());
        assert_eq!(turns.lock().unwrap().work, 0);
        turns.lock().unwrap().funded = true;
        assert!(future.as_mut().poll(&mut cx).is_pending());
        {
            let turn = turns.lock().unwrap();
            assert!(turn.copy_required > 0);
            assert_eq!((turn.work, turn.copied, turn.reserved), (0, 0, 0));
        }

        let mut outcome = None;
        let (mut allocated, mut released) = (0, 0);
        let mut capacity_denied = false;
        for index in 0..8192 {
            if index == 11 && mode == Some("revision source authority changed") {
                current.store(false, Ordering::Relaxed);
            }
            {
                let mut turn = turns.lock().unwrap();
                turn.funded = true;
                turn.cancel = index >= 11 && mode == Some("revision cancelled");
                turn.copy_bytes = 4096;
                turn.capacity_bytes = if capacity_denied { 65_536 } else { 0 };
                turn.release_bytes = 65_536;
            }
            let step = future.as_mut().poll(&mut cx);
            let turn = turns.lock().unwrap();
            assert!(turn.work <= 1 && turn.copied <= 4096);
            if !capacity_denied && turn.capacity_required > 0 {
                assert_eq!((turn.work, turn.copied, turn.reserved), (0, 0, 0));
                capacity_denied = true;
            }
            assert_eq!(turn.page_allocation.unwrap_or(0), turn.reserved);
            allocated += turn.reserved;
            released += turn.released;
            if let Poll::Ready(value) = step {
                outcome = Some(value);
                break;
            }
        }
        assert_eq!(allocated, released);
        if mode.is_none() { assert!(capacity_denied && allocated > 0); }
        let (returned, position, result) = outcome.expect("bounded retained overlay revision");
        assert_eq!(std::ptr::from_ref(returned.as_ref()), original);
        assert_eq!(position, path);
        assert_eq!(result.map(|hash| hash.hash_value()), mode.map_or(Ok(expected), Err));
    }
}
