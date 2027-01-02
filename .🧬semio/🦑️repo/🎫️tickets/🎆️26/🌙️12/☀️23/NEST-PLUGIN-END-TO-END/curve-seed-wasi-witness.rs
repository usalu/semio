
mod capture_witness {
    use crate::curve_seed::{CurveSeedRead, CurveSeedReadStep};
    use semio_framework_job::OriginalRetirementPump;
    use semio_framework_tool_run::{ToolRunId, ToolRunIdentity, ToolRunProgress, ToolRunState, ToolRunStepRing, payload_stream::{ToolRunPayloadStream, ToolRunPayloadUpdate, update::ToolRunPayloadStreamUpdate}};
    use semio_framework_tool_run_entities::{admit_sealed, provenance::ToolRunEntityProvenance};
    use semio_framework_tool_run_presentation::{ToolRunPresentation, ToolRunPresentationBody};
    use semio_framework_value::{NativeDecodeControl, RetainedAllocationEffect, RetainedCloneGrant, RetainedWorkPoll, retained_clone::OriginalEffectReply, retirement::RetireOwned, shared_issuance::SealedShared};
    use semio_plugin::{CapturedPayloadJsonSource, JsonReadLimits};

    fn grant() -> RetainedCloneGrant {
        RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 }
    }

    thread_local! {
        static SOURCE_TURN: std::cell::RefCell<semio_framework_job::OriginalRetirementTurn> =
            std::cell::RefCell::new(OriginalRetirementPump::new().turn(1 << 20, u64::MAX, || Some(0), grant()).unwrap());
    }

    fn paid<T>(effect: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> T) -> T {
        SOURCE_TURN.with(|turn| turn.borrow_mut().with_effect(effect).unwrap().unwrap().0)
    }

    fn retire<T: RetireOwned>(owner: T) {
        let mut source = Some(owner);
        let mut cursor = Some(paid(|effect| semio_framework_value::admit_owned_retirement(&mut source, effect)).result.unwrap().unwrap().0);
        for _ in 0..8192 {
            if cursor.is_none() { return; }
            if let RetainedWorkPoll::Complete(turn) = paid(|effect| semio_framework_value::close_factory_ticket(&mut cursor, grant().maximum_copy_bytes, effect)) { turn.result.unwrap(); }
        }
        panic!("live Curve capture retained node did not retire");
    }

    #[cfg(curve_span_witness)]
    #[test]
    fn source_spans_are_bounded_by_page_copy_work_and_cancellation() {
        use semio_framework_pack_json::{JsonPaidReadWindow, JsonReadSource};
        use semio_framework_value::ValueError;
        use std::cell::Cell;

        struct Source { page: usize, span: bool, reads: Cell<usize> }
        const BYTES: &[u8] = b"0123456789abcdef";
        impl JsonReadSource for Source {
            fn byte_len(&self) -> usize { BYTES.len() }
            fn byte_at(&self, index: usize) -> Option<u8> {
                self.reads.set(self.reads.get() + 1);
                BYTES.get(index).copied()
            }
            fn byte_work_demand(&self, _: usize) -> Result<u64, ValueError> { Ok(2) }
            fn byte_span_at(&self, index: usize) -> Option<&[u8]> {
                self.reads.set(self.reads.get() + 1);
                BYTES.get(index..((index / self.page + 1) * self.page).min(BYTES.len()))
            }
            fn byte_span_work_demand(&self, _: usize) -> Result<Option<u64>, ValueError> {
                Ok(self.span.then_some(4))
            }
        }
        let vector: serde_json::Value = serde_json::from_str(include_str!("@SPAN_FIXTURE@")).unwrap();
        for (index, row) in vector.as_array().unwrap().iter().enumerate() {
            let number = |name| row[name].as_u64().unwrap() as usize;
            let start = number("start");
            let length = number("length");
            let span = row["span"].as_bool().unwrap();
            let source = Source { page: number("page"), span, reads: Cell::new(0) };
            let other = Source { page: source.page, span, reads: Cell::new(0) };
            let mut allow = |_| true;
            let mut control = NativeDecodeControl::new_retained(&mut allow);
            let mut window = paid(|effect| JsonPaidReadWindow::<12>::admit(&source, start, length, &mut control, effect)).result.unwrap().unwrap().0;
            let (demand, work, exact) = window.fill_demand(&source).unwrap().unwrap();
            assert_eq!(demand.copy_bytes, 1);
            assert_eq!(work, if span { 5 } else { 3 });
            assert_eq!(exact, !span);
            assert!(window.fill_demand(&other).is_err());
            assert_eq!(source.reads.get(), 0);
            if span {
                let mut reject = |_| false;
                let mut cancelled = NativeDecodeControl::new_retained(&mut reject);
                let turn = paid(|effect| window.fill(&source, &mut cancelled, effect));
                assert!(turn.result.is_err());
                assert_eq!(turn.work, 0);
                assert_eq!(source.reads.get(), 0);
            }
            let grant = RetainedCloneGrant { maximum_copy_bytes: number("copy"), ..grant() };
            let mut budget = OriginalRetirementPump::new().turn(number("work") as u64, u64::MAX, || Some(0), grant).unwrap();
            let (turn, _) = budget.with_effect(|effect| window.fill(&source, &mut control, effect)).unwrap().unwrap();
            turn.result.unwrap();
            let copied = number("copied");
            assert_eq!(window.position(), (start, copied), "fixture {index}");
            assert_eq!(window.progress().copied_bytes, copied, "fixture {index}");
            assert_eq!(turn.work, number("charged") as u128, "fixture {index}");
            assert_eq!(source.reads.get(), number("reads"), "fixture {index}");
            for _ in 0..length {
                if window.ready() { break; }
                paid(|effect| window.fill(&source, &mut control, effect)).result.unwrap();
            }
            let bytes = window.bytes().expect("a funded window must finish after at most one lookup per byte");
            assert_eq!(bytes, &BYTES[start..start + length]);
            assert_eq!(&bytes[..copied], row["text"].as_str().unwrap().as_bytes());
        }
    }

    #[cfg(curve_receiver_witness)]
    fn retire_original_step<T: RetireOwned>(owner: &mut Option<T>, cursor: &mut Option<Box<dyn semio_framework_value::ErasedSnapshotRetirement>>, binding: semio_framework_job::OriginalSourceBinding, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::close_original_source_effect_step;
        use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome, factory_ticket_demands, retirement::controlled::controlled_retirement_birth_demand};
        if !binding.matches(cx) { return Err(semio_framework_value::ValueError::invariant("Curve retirement changed its original source").into()); }
        cx.with_original_retirement(|cx| {
            if let Some(ticket) = cursor.as_ref() {
                let body = 4096;
                let demand = factory_ticket_demands(ticket, body)?;
                close_original_source_effect_step(cx, demand, |effect| semio_framework_value::close_factory_ticket(cursor, body, effect))?;
            } else if let Some(source) = owner.as_ref() {
                let demand = controlled_retirement_birth_demand(source)?;
                close_original_source_effect_step(cx, demand, |effect| {
                    let turn = semio_framework_value::admit_owned_retirement(owner, effect);
                    let result = turn.result.map(|born| {
                        let progress = born.map_or_else(Default::default, |(ticket, progress)| {
                            *cursor = Some(ticket);
                            progress
                        });
                        RetainedCloneStep::Progress(progress)
                    });
                    RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: turn.work })
                })?;
            }
            Ok(owner.is_none() && cursor.is_none())
        })
    }

    fn apply_page(
        previous: &mut Option<SealedShared<ToolRunPayloadStream>>, bytes: Vec<u8>,
        identity: ToolRunIdentity, update: ToolRunPayloadUpdate,
    ) {
        let mut advance = ToolRunPayloadStreamUpdate::empty();
        assert!(advance.admit(previous, &mut Some(bytes), identity, update, grant()).unwrap().is_some());
        for _ in 0..128 {
            if advance.complete() { break; }
            paid(|effect| {
                let mut reply = None;
                drop(advance.advance_into(grant().maximum_copy_bytes, effect, OriginalEffectReply::borrow(&mut reply).unwrap()).unwrap());
                reply.expect("completed borrowed page reply").unwrap();
            });
        }
        *previous = Some(advance.take(grant()).unwrap().unwrap().0);
        retire(advance);
    }

    fn sources(bytes: &[u8], paged: bool, identity: ToolRunIdentity, duplicate: bool) -> (Box<CapturedPayloadJsonSource>, Option<Box<CapturedPayloadJsonSource>>) {
        let mut payload = None;
        if paged {
            for (index, chunk) in bytes.chunks(32).enumerate() {
                let offset = index * 32;
                apply_page(&mut payload, chunk.to_vec(), identity, ToolRunPayloadUpdate::Range {
                    publication: 17, total_bytes: bytes.len() as u64, offset: offset as u64,
                    chunk_bytes: 32, final_chunk: offset + chunk.len() == bytes.len(),
                });
            }
        } else {
            apply_page(&mut payload, bytes.to_vec(), identity, ToolRunPayloadUpdate::Replace);
        }
        let tool_id = paid(|effect| admit_sealed("nest".to_owned(), effect)).unwrap().0;
        let provenance = paid(|effect| ToolRunEntityProvenance::admit(Default::default(), Default::default(), 0, effect)).unwrap_or_else(|_| panic!("funded provenance")).0;
        let progress = ToolRunProgress { identity, sequence: 1, state: ToolRunState::Running, stage: 0, completed: 0, total: None, units_per_second: 0.0, conflicts: 0, counters: Vec::new(), steps: ToolRunStepRing::new() };
        let presented = paid(|effect| ToolRunPresentation::admit(ToolRunPresentationBody { tool_id, provenance, progress, payload, assembling: None }, effect)).unwrap_or_else(|_| panic!("funded presentation")).0;
        let capture = paid(|effect| presented.capture_view(identity, ToolRunState::Running, effect)).unwrap().0;
        assert_eq!(capture.borrowed_view().payload.unwrap().publication(), if paged {17} else {0});
        let page_source = semio_plugin::ToolRunPayloadJsonSource::new(capture.borrowed_view().payload.unwrap()).unwrap();
        for offset in [0, 31, 32, bytes.len() - 1] {
            let quote = page_source.lookup_work_demand(offset).unwrap();
            assert_eq!(page_source.read_byte(offset, 0).unwrap(), None);
            assert_eq!(page_source.read_byte(offset, quote - 1).unwrap(), None);
            let (byte, paid) = page_source.read_byte(offset, quote).unwrap().unwrap();
            assert_eq!(byte, bytes[offset]);
            assert!(paid <= quote);
        }
        assert_eq!(page_source.read_byte(bytes.len(), u64::MAX).unwrap(), None);
        let publication = if paged {17} else {0};
        let stale = paid(|effect| CapturedPayloadJsonSource::capture(&capture, identity, publication + 1, effect));
        assert_eq!(stale.work, 0);
        assert!(stale.result.is_err());
        let replaced = paid(|effect| CapturedPayloadJsonSource::capture(&capture, identity.next_generation(), publication, effect));
        assert_eq!(replaced.work, 0);
        assert!(replaced.result.is_err());
        let (quote, work) = CapturedPayloadJsonSource::capture_quote(&capture).unwrap();
        let short = RetainedCloneGrant { maximum_copy_bytes: quote.copy_bytes - 1, ..grant() };
        let denied = paid(|effect| CapturedPayloadJsonSource::capture(&capture, identity, publication, &mut effect.nested_within(short, work)));
        assert_eq!(denied.work, 0);
        assert!(denied.result.unwrap().is_none());
        let accepted = paid(|effect| CapturedPayloadJsonSource::capture(&capture, identity, publication, effect));
        assert_eq!(accepted.work, u128::from(work));
        let (source, receipt) = accepted.result.unwrap().unwrap();
        assert!(receipt.fits(grant()));
        let other = if duplicate { Some(paid(|effect| CapturedPayloadJsonSource::capture(&capture, identity, publication, effect)).result.unwrap().unwrap().0) } else { None };
        if let Some(other) = other.as_ref() { assert!(source.payload().same_source(other.payload())); }
        retire(capture);
        retire(presented);
        (source, other)
    }

    fn source(bytes: &[u8], paged: bool, identity: ToolRunIdentity) -> Box<CapturedPayloadJsonSource> {
        sources(bytes, paged, identity, false).0
    }

    #[test]
    fn exact_captured_pages_are_parsed_and_retired_through_the_intake() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("@FIXTURE@")).unwrap();
        let identity = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 9 }, [1; 32]);
        let limits = || JsonReadLimits { maximum_bytes: 16_384, maximum_allocation_bytes: 65_536, maximum_depth: 24, maximum_items: 2048 };
        for paged in [false, true] {
            for case in fixture.as_array().unwrap().iter().take(3) {
                let mut frame = case["frame"].as_object().unwrap().clone();
                frame.insert("sourceRevision".into(), serde_json::json!(vec![1; 32]));
                let json = serde_json::Value::Object(frame).to_string();
                let mut source = Some(source(json.as_bytes(), paged, identity));
                let mut live = |_| true;
                let mut control = NativeDecodeControl::new_retained(&mut live);
                let stale = paid(|effect| CurveSeedRead::admit(&mut source, [9; 32], &mut control, effect));
                assert_eq!(stale.work, 0);
                assert!(stale.result.is_err() && source.is_some());
                let mut reader = paid(|effect| CurveSeedRead::admit(&mut source, [1; 32], &mut control, effect)).result.unwrap().unwrap().0;
                assert!(source.is_none());
                for _ in 0..50_000 {
                    if reader.next_quote().unwrap().is_none() { break; }
                    match paid(|effect| reader.advance(limits(), &mut control, effect)).result.unwrap() {
                        CurveSeedReadStep::Progress(report) | CurveSeedReadStep::Refused(report) => assert!(report.fits(grant())),
                        _ => panic!("a quoted captured payload stage stalled"),
                    }
                }
                assert!(reader.next_quote().unwrap().is_none());
                match paid(|effect| reader.take(&mut control, effect)).result {
                    Ok(Some((projection, receipt))) => {
                        assert!(case["accept"].as_bool().unwrap());
                        assert!(projection.member(0).is_some());
                        assert!(receipt.fits(grant()));
                        retire(projection);
                    }
                    Err(_) => assert!(!case["accept"].as_bool().unwrap()),
                    _ => panic!("funded capture did not leave the intake"),
                }
                retire(reader);
            }
        }
    }
    #[test]
    fn original_captured_pages_retire_after_cancellation_at_parse_and_projection_boundaries() {
        let identity = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 10 }, [2; 32]);
        let frame = serde_json::json!({"sourceRevision": vec![2; 32], "linearProvisional": false, "phase": "done", "linear": {"placements": []}}).to_string();
        let limits = JsonReadLimits { maximum_bytes: 16_384, maximum_allocation_bytes: 65_536, maximum_depth: 24, maximum_items: 2048 };
        let mut completed = 0;
        for prefix in [0, 1, 2, 8, 32, 128, 512, 2048, 8192] {
            let mut source = Some(source(frame.as_bytes(), true, identity));
            let live = std::cell::Cell::new(true);
            let mut live_checkpoint = |_| live.get();
            let mut control = NativeDecodeControl::new_retained(&mut live_checkpoint);
            let mut reader = paid(|effect| CurveSeedRead::admit(&mut source, [2; 32], &mut control, effect)).result.unwrap().unwrap().0;
            assert!(source.is_none());
            for _ in 0..prefix {
                if reader.next_quote().unwrap().is_none() {
                    completed += 1;
                    break;
                }
                assert!(matches!(paid(|effect| reader.advance(limits, &mut control, effect)).result.unwrap(), CurveSeedReadStep::Progress(_)));
            }
            live.set(false);
            if reader.next_quote().unwrap().is_some() {
                let canceled = paid(|effect| reader.advance(limits, &mut control, effect));
                assert_eq!(canceled.work, 0);
                assert!(matches!(canceled.result, Err(semio_plugin::JsonError::Native(_))));
            } else {
                let canceled = paid(|effect| reader.take(&mut control, effect));
                assert_eq!(canceled.work, 0);
                assert!(canceled.result.is_err());
            }
            retire(reader);
        }
        assert!(completed > 0);
    }

    #[test]
    fn original_command_intake_refuses_a_detached_caller_without_consuming_the_capture() {
        use semio_framework_job::{CancelToken, Generation, OperationId, StepBudget, StepContext};
        let identity = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 11 }, [3; 32]);
        let frame = serde_json::json!({"sourceRevision": vec![3; 32], "linearProvisional": false, "phase": "done", "linear": {"placements": []}}).to_string();
        let mut source = Some(source(frame.as_bytes(), true, identity));
        let mut reader = None;
        let mut sequence = 0;
        let mut progress = Default::default();
        let mut context = StepContext::new(OperationId(91), Generation(1), StepBudget::new(1 << 20, u64::MAX, grant()), CancelToken::root_now(), || Some(0), &mut sequence, &mut progress);
        assert!(CurveSeedRead::admit_original(&mut source, [3; 32], &mut reader, &mut context).is_err());
        assert_eq!(context.fuel_remaining(), 1 << 20);
        assert_eq!(context.retained_progress(), Default::default());
        assert!(reader.is_none());
        retire(source.take().expect("detached original left the immutable capture intact"));
    }

    #[test]
    fn original_command_intake_moves_the_same_capture_across_live_caller_turns() {
        use semio_framework_job::{CancelToken, Generation, JobPayloadAuthority, OperationId, OriginalCallerSourceAdmission, StepBudget};
        let identity = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 12 }, [4; 32]);
        let frame = serde_json::json!({"sourceRevision": vec![4; 32], "linearProvisional": false, "phase": "done", "linear": {"placements": []}}).to_string();
        let (captured, reference) = sources(frame.as_bytes(), false, identity, true);
        let reference = reference.unwrap();
        let replacement = source(frame.as_bytes(), false, identity);
        let mut unverified_source = Some(source(frame.as_bytes(), false, identity));
        let mut source = Some(captured);
        let mut allocated = None;
        let mut authority = Some(JobPayloadAuthority::admit(OperationId(92), Generation(1), grant(), &mut allocated).result.unwrap().unwrap().0);
        let mut cancel = Some(CancelToken::admit_root(grant()).result.unwrap().unwrap().0);
        let clock = || Some(0);
        let mut admission = OriginalCallerSourceAdmission::new().with_logical_clock(clock);
        let mut parent = None;
        paid(|effect| admission.prepare(&mut authority, &mut cancel, effect)).result.unwrap();
        paid(|effect| admission.admit_backing(effect)).result.unwrap();
        paid(|effect| admission.publish(&mut parent, effect)).result.unwrap();
        let mut parent = parent.expect("admitted original caller");
        let dispatch = parent.issue_dispatch().unwrap();
        let budget = StepBudget::new(1 << 20, u64::MAX, grant());
        let mut sequence = 0;
        let mut progress = Default::default();
        let mut reader = None;
        let mut unverified = None;
        {
            let mut context = parent.borrow_context_for_turn(&dispatch, budget, clock, &mut sequence, &mut progress).unwrap();
            context.bind_original_clock_binding(8).unwrap();
            context.bind_original_source_epoch(19).unwrap();
            assert!(CurveSeedRead::admit_original(&mut unverified_source, [4; 32], &mut unverified, &mut context).unwrap());
        }
        let mut unverified = unverified.unwrap();
        let limits = JsonReadLimits { maximum_bytes: 16_384, maximum_allocation_bytes: 65_536, maximum_depth: 24, maximum_items: 2048 };
        let mut refused_unverified = false;
        for _ in 0..8192 {
            let mut context = parent.borrow_context_for_turn(&dispatch, budget, clock, &mut sequence, &mut progress).unwrap();
            context.bind_original_clock_binding(8).unwrap();
            context.bind_original_source_epoch(19).unwrap();
            if matches!(unverified.advance_original(limits, &mut context).unwrap(), CurveSeedReadStep::Ready) {
                let mut output = None;
                assert!(unverified.take_frame_original(&mut output, &mut context).is_err());
                assert!(output.is_none());
                refused_unverified = true;
                break;
            }
        }
        assert!(refused_unverified);
        #[cfg(not(curve_receiver_witness))]
        retire(unverified);
        #[cfg(curve_receiver_witness)]
        {
            let mut owner = Some(unverified);
            let mut cursor = None;
            let mut binding = None;
            for _ in 0..8192 {
                let mut context = parent.borrow_context_for_turn(&dispatch, budget, clock, &mut sequence, &mut progress).unwrap();
                context.bind_original_clock_binding(8).unwrap();
                context.bind_original_source_epoch(19).unwrap();
                let binding = *binding.get_or_insert_with(|| semio_framework_job::OriginalSourceBinding::borrow(&context));
                if retire_original_step(&mut owner, &mut cursor, binding, &mut context).unwrap() { break; }
            }
            assert!(owner.is_none() && cursor.is_none());
        }
        {
            let mut context = parent.borrow_context_for_turn(&dispatch, budget, clock, &mut sequence, &mut progress).unwrap();
            context.bind_original_clock_binding(8).unwrap();
            context.bind_original_source_epoch(19).unwrap();
            assert_eq!(source.as_ref().unwrap().identity(), identity);
            assert_eq!(source.as_ref().unwrap().publication(), 0);
            assert!(CurveSeedRead::admit_frame_original(&mut source, reference.payload(), identity, 1, &mut reader, &mut context).is_err());
            assert!(source.is_some() && reader.is_none());
            assert!(CurveSeedRead::admit_frame_original(&mut source, reference.payload(), identity.next_generation(), 0, &mut reader, &mut context).is_err());
            assert!(source.is_some() && reader.is_none());
            assert!(CurveSeedRead::admit_frame_original(&mut source, replacement.payload(), identity, 0, &mut reader, &mut context).is_err());
            assert!(source.is_some() && reader.is_none());
            assert!(CurveSeedRead::admit_frame_original(&mut source, reference.payload(), identity, 0, &mut reader, &mut context).unwrap());
        }
        assert!(source.is_none());
        let mut reader = reader.unwrap();
        let limits = JsonReadLimits { maximum_bytes: 16_384, maximum_allocation_bytes: 65_536, maximum_depth: 24, maximum_items: 2048 };
        let quote = reader.next_quote().unwrap();
        {
            let mut context = parent.borrow_context_for_turn(&dispatch, budget, clock, &mut sequence, &mut progress).unwrap();
            context.bind_original_clock_binding(8).unwrap();
            context.bind_original_source_epoch(20).unwrap();
            assert!(reader.advance_original(limits, &mut context).is_err());
            assert_eq!(reader.next_quote().unwrap(), quote);
            assert_eq!(context.fuel_remaining(), 1 << 20);
        }
        let mut projection = None;
        for _ in 0..8192 {
            let mut context = parent.borrow_context_for_turn(&dispatch, budget, clock, &mut sequence, &mut progress).unwrap();
            context.bind_original_clock_binding(8).unwrap();
            context.bind_original_source_epoch(19).unwrap();
            match reader.advance_original(limits, &mut context).unwrap() {
                CurveSeedReadStep::Progress(report) => assert!(report.fits(grant())),
                CurveSeedReadStep::Ready => {
                    assert!(reader.take_frame_original(&mut projection, &mut context).unwrap());
                    break;
                }
                _ => panic!("a fully funded original command intake refused or stalled"),
            }
        }
        let mut projection = projection.expect("original command received the checked linear field");
        assert_eq!(projection.identity(), identity);
        assert_eq!(projection.publication(), 0);
        assert!(projection.projection().unwrap().member(0).is_some());
        #[cfg(not(curve_receiver_witness))]
        retire(projection);
        #[cfg(curve_receiver_witness)]
        {
            let mut owner = Some(projection);
            let mut cursor = None;
            let mut binding = None;
            for _ in 0..8192 {
                let mut context = parent.borrow_context_for_turn(&dispatch, budget, clock, &mut sequence, &mut progress).unwrap();
                context.bind_original_clock_binding(8).unwrap();
                context.bind_original_source_epoch(19).unwrap();
                let binding = *binding.get_or_insert_with(|| semio_framework_job::OriginalSourceBinding::borrow(&context));
                if retire_original_step(&mut owner, &mut cursor, binding, &mut context).unwrap() { break; }
            }
            assert!(owner.is_none() && cursor.is_none(), "frame handoff must retire under the original Source");
        }
        #[cfg(not(curve_receiver_witness))]
        retire(reader);
        #[cfg(curve_receiver_witness)]
        {
            let mut owner = Some(reader);
            let mut cursor = None;
            let mut binding = None;
            for _ in 0..8192 {
                let mut context = parent.borrow_context_for_turn(&dispatch, budget, clock, &mut sequence, &mut progress).unwrap();
                context.bind_original_clock_binding(8).unwrap();
                context.bind_original_source_epoch(19).unwrap();
                let binding = *binding.get_or_insert_with(|| semio_framework_job::OriginalSourceBinding::borrow(&context));
                if retire_original_step(&mut owner, &mut cursor, binding, &mut context).unwrap() { break; }
            }
            assert!(owner.is_none() && cursor.is_none());
        }
        retire(reference);
        retire(replacement);
        drop(dispatch);
        for _ in 0..8192 {
            if parent.terminal_is_empty() { break; }
            let mut closer = OriginalRetirementPump::new().turn(1 << 20, u64::MAX, clock, grant()).unwrap();
            let (poll, _) = closer.with_effect(|effect| parent.close_step(effect)).unwrap().unwrap();
            if let RetainedWorkPoll::Complete(turn) = poll { turn.result.unwrap(); }
        }
        assert!(parent.terminal_is_empty());
    }

    #[cfg(curve_receiver_witness)]
    #[test]
    fn original_curve_receiver_decoder_uses_the_same_retained_caller() {
        run_original_curve_receiver("complete");
    }

    #[cfg(curve_receiver_witness)]
    #[test]
    fn original_curve_receiver_cancels_and_returns_its_source_at_each_owned_boundary() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("@TYPED_FIXTURE@")).unwrap();
        for cut in fixture["retirementCuts"].as_array().unwrap() {
            run_original_curve_receiver(cut.as_str().unwrap());
        }
    }

    #[cfg(curve_receiver_witness)]
    fn run_original_curve_receiver(cut: &str) {
        use semio_framework_job::{CancelToken, Generation, JobPayloadAuthority, OperationId, OriginalCallerSourceAdmission, OriginalJobDecodeOwner, StepBudget};
        use semio_framework_job_native_turn::OriginalJobReturnBirth;
        let mut allocated = None;
        let mut authority = Some(JobPayloadAuthority::admit(OperationId(93), Generation(1), grant(), &mut allocated).result.unwrap().unwrap().0);
        let mut cancel = Some(CancelToken::admit_root(grant()).result.unwrap().unwrap().0);
        let clock = || Some(0);
        let mut admission = OriginalCallerSourceAdmission::new().with_logical_clock(clock);
        let mut parent = None;
        paid(|effect| admission.prepare(&mut authority, &mut cancel, effect)).result.unwrap();
        paid(|effect| admission.admit_backing(effect)).result.unwrap();
        paid(|effect| admission.publish(&mut parent, effect)).result.unwrap();
        let mut parent = parent.expect("admitted original receiver caller");
        let dispatch = parent.issue_dispatch().unwrap();
        let budget = StepBudget::new(1 << 20, u64::MAX, RetainedCloneGrant { maximum_copy_bytes: 2 << 20, ..grant() });
        let mut sequence = 0;
        let mut progress = Default::default();
        let mut decoder = OriginalJobDecodeOwner::empty();
        let mut birth = OriginalJobReturnBirth::default();
        let mut active = false;
        for _ in 0..128 {
            let mut context = parent.borrow_context_for_turn(&dispatch, budget, clock, &mut sequence, &mut progress).unwrap();
            context.bind_original_clock_binding(8).unwrap();
            context.bind_original_source_epoch(19).unwrap();
            birth.service(&mut context).unwrap();
            if decoder.admit_step(&mut context).unwrap() && context.admit_original_return_origin().unwrap() {
                active = true;
                break;
            }
        }
        assert!(active, "original decoder and return origin admitted");
        {
            let mut context = parent.borrow_context_for_turn(&dispatch, budget, clock, &mut sequence, &mut progress).unwrap().with_original_decoder(&mut decoder);
            context.bind_original_clock_binding(8).unwrap();
            context.bind_original_source_epoch(19).unwrap();
            birth.service(&mut context).unwrap();
            let mut receipt = None;
            assert!(context.with_native_receiving_work(&mut receipt, Default::default(), |_, _, _| Ok(())).unwrap());
            context.consume_receiving_retained(context.receiving_issued_grant().unwrap(), Default::default()).unwrap();
        }
        use crate::curve_receiver::CurveLinearReceiver;
        use crate::curve_receiver_close::CurveReceiverCloseDriver;
        use semio_framework_job::{OriginalSourceBinding, receive_original_retained_work};
        use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome};
        macro_rules! next_context {
            () => {{
                let mut context = parent.borrow_context_for_turn(&dispatch, budget, clock, &mut sequence, &mut progress).unwrap();
                context.bind_original_clock_binding(8).unwrap();
                context.bind_original_source_epoch(19).unwrap();
                context
            }};
        }
        let identity = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 13 }, [5; 32]);
        let fixture: serde_json::Value = serde_json::from_str(include_str!("@TYPED_FIXTURE@")).unwrap();
        let frame = serde_json::json!({"sourceRevision": vec![5; 32], "linearProvisional": false, "phase": "done", "linear": fixture["linear"]}).to_string();
        let (captured, reference) = sources(frame.as_bytes(), true, identity, true);
        let reference = reference.unwrap();
        let mut source = Some(captured);
        let mut reader = None;
        let binding = {
            let mut context = next_context!();
            assert!(CurveSeedRead::admit_frame_original(&mut source, reference.payload(), identity, 17, &mut reader, &mut context).unwrap());
            OriginalSourceBinding::borrow(&context)
        };
        let mut reader = reader.unwrap();
        let mut frame_projection = None;
        let mut projection = None;
        let limits = JsonReadLimits { maximum_bytes: 16_384, maximum_allocation_bytes: 65_536, maximum_depth: 24, maximum_items: 2048 };
        let mut parsed_turns = 0;
        for _ in 0..65_536 {
            parsed_turns += 1;
            let mut context = next_context!();
            match reader.advance_original(limits, &mut context).unwrap() {
                CurveSeedReadStep::Progress(report) => assert!(report.fits(grant())),
                CurveSeedReadStep::Ready => {
                    assert!(reader.take_frame_original(&mut frame_projection, &mut context).unwrap());
                    break;
                }
                _ => panic!("typed fixture failed its paid Curve parse"),
            }
        }
        assert!(frame_projection.is_some(), "no projection after {parsed_turns} turns: {:?}", reader.next_quote());
        eprintln!("typed fixture captured grammar completed in {parsed_turns} turns for {} bytes", frame.len());
        assert!(parsed_turns as u64 <= fixture["maximumCallerTurns"].as_u64().unwrap(), "the command must batch both original caller turns and page-local byte reads");
        let mut receiver = {
            let mut context = next_context!();
            let (turn, work) = context.with_original_source_effect(grant(), |_, effect| CurveLinearReceiver::admit(binding, effect)).unwrap().unwrap();
            let (owner, progress) = turn.result.unwrap().unwrap();
            receive_original_retained_work::<semio_framework_value::ValueError>(&mut context, RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(progress)), work }).unwrap();
            owner
        };
        let mut close = {
            let mut context = next_context!();
            let (turn, work) = context.with_original_source_effect(grant(), |_, effect| CurveReceiverCloseDriver::admit(&receiver, effect)).unwrap().unwrap();
            let (driver, progress) = turn.result.unwrap().unwrap();
            receive_original_retained_work::<semio_framework_value::ValueError>(&mut context, RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(progress)), work }).unwrap();
            driver
        };
        if cut == "complete" {
            let mut context = next_context!();
            let small = std::mem::size_of::<Option<u64>>();
            assert!(CurveLinearReceiver::capture_demand().copy_bytes > small);
            let narrow = RetainedCloneGrant { maximum_copy_bytes: small, ..context.retained_grant() };
            context.with_retained_loan(narrow, |context| {
                assert!(!frame_projection.as_mut().unwrap().capture_into(&mut receiver, context)?);
                Ok(())
            }).unwrap();
            assert!(frame_projection.as_ref().unwrap().projection().is_some());
        }
        if cut == "complete" {
            let mut context = next_context!();
            let (turn, work) = context.with_original_source_effect(grant(), |_, effect| CurveLinearReceiver::admit(binding, effect)).unwrap().unwrap();
            let (mut foreign, born) = turn.result.unwrap().unwrap();
            receive_original_retained_work::<semio_framework_value::ValueError>(&mut context, RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(born)), work }).unwrap();
            let before = context.retained_progress();
            let fuel = context.fuel_remaining();
            assert!(frame_projection.as_mut().unwrap().capture_into(&mut foreign, &mut context).is_err());
            assert!(close.close_step(&mut foreign, &mut context, binding, 4096, &mut None).is_err());
            assert_eq!(context.retained_progress(), before);
            assert_eq!(context.fuel_remaining(), fuel);
            assert!(foreign.terminal_is_empty());
        }
        assert_eq!(frame_projection.as_ref().unwrap().identity(), identity);
        assert_eq!(frame_projection.as_ref().unwrap().publication(), 17);
        assert!(frame_projection.as_mut().unwrap().capture_into(&mut receiver, &mut next_context!()).unwrap());
        assert!(frame_projection.as_ref().unwrap().projection().is_none());
        if cut == "complete" {
            let mut context = next_context!();
            let (turn, work) = context.with_original_source_effect(grant(), |_, effect| CurveLinearReceiver::admit(binding, effect)).unwrap().unwrap();
            let (mut foreign, born) = turn.result.unwrap().unwrap();
            receive_original_retained_work::<semio_framework_value::ValueError>(&mut context, RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(born)), work }).unwrap();
            let before = context.retained_progress();
            let fuel = context.fuel_remaining();
            assert!(frame_projection.as_mut().unwrap().receive_result(&mut foreign, &mut context).is_err());
            assert_eq!(context.retained_progress(), before);
            assert_eq!(context.fuel_remaining(), fuel);
            assert!(foreign.terminal_is_empty());
        }
        let body = 4096;
        if cut == "preparing" {
            assert!(!receiver.prepare(&mut next_context!(), binding, body).unwrap());
        }
        if matches!(cut, "prepared" | "receiving" | "ready" | "complete") {
            let mut ready = false;
            for _ in 0..8192 {
                if receiver.prepare(&mut next_context!(), binding, body).unwrap() { ready = true; break; }
            }
            assert!(ready, "typed receiver obtained the exact projected source");
        }
        let mut seed = None;
        if cut == "receiving" {
            let mut context = next_context!().with_original_decoder(&mut decoder);
            birth.service(&mut context).unwrap();
            assert!(!receiver.advance(&mut context, binding, body).unwrap());
        }
        if matches!(cut, "complete" | "ready") {
            let mut ready = false;
            for _ in 0..8192 {
                let mut context = next_context!().with_original_decoder(&mut decoder);
                birth.service(&mut context).unwrap();
                if receiver.advance(&mut context, binding, body).unwrap() && (cut != "complete" || frame_projection.as_mut().unwrap().receive_result(&mut receiver, &mut context).unwrap()) { ready = true; break; }
            }
            assert!(ready, "native Curve result is ready at {cut}");
        }
        if cut != "complete" { parent.cancellation().unwrap().cancel_now(); }
        if cut == "ready" {
            let mut context = next_context!().with_original_decoder(&mut decoder);
            let progress = context.retained_progress();
            let short = RetainedCloneGrant { maximum_copy_bytes: 0, ..context.retained_grant() };
            context.with_retained_loan(short, |context| context.with_original_retirement(|context| {
                assert!(!close.close_step(&mut receiver, context, binding, body, &mut projection)?);
                Ok(())
            })).unwrap();
            assert_eq!(context.retained_progress(), progress, "the short turn must keep the original close owner untouched");
        }
        let mut close_turns = 0usize;
        for _ in 0..8192 {
            close_turns += 1;
            let mut context = next_context!().with_original_decoder(&mut decoder);
            let before = context.retained_progress();
            let closed = context.with_original_retirement(|context| close.close_step(&mut receiver, context, binding, body, &mut projection)).unwrap_or_else(|error| panic!("Curve close {cut} at turn {close_turns}: {error:?}"));
            if !closed && close_turns == 8192 {
                let source_quote = (receiver.receiver_closed() && !receiver.terminal_is_empty()).then(|| receiver.source_return_quote(body));
                eprintln!("Curve close {cut} turn {close_turns} pending={} receiver_closed={} birth={} control={} quote={:?}/{:?} source_quote={source_quote:?} paid={} fuel={} grant={:?}", receiver.recovery_pending(), receiver.receiver_closed(), receiver.receiver_requires_birth(), receiver.receiver_requires_control(), receiver.receiver_close_demand(body), receiver.receiver_close_work(body), before != context.retained_progress(), context.fuel_remaining(), context.retained_grant());
            }
            if closed { break; }
        }
        assert!(receiver.terminal_is_empty(), "the receiver did not close {cut} in {close_turns} turns");
        {
            let mut context = next_context!();
            let (turn, work) = context.with_original_retirement(|context| Ok(context.with_original_source_effect(grant(), |_, effect| close.finish(&mut receiver, effect))?)).unwrap().unwrap();
            let progress = turn.result.unwrap().expect("funded idle close driver handback");
            receive_original_retained_work::<semio_framework_value::ValueError>(&mut context, RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(progress)), work }).unwrap();
            assert!(close.terminal_is_empty());
        }
        assert!(receiver.terminal_is_empty());
        assert!(projection.is_some(), "exact projection returned after native receiver close");
        macro_rules! retire_original {
            ($owner:expr, $phase:literal) => {{
                let mut owner = $owner;
                let mut cursor = None;
                let mut settled = 0;
                for turn in 1..8192 {
                    let mut context = next_context!();
                    let before = context.retained_progress();
                    let done = retire_original_step(&mut owner, &mut cursor, binding, &mut context)
                        .unwrap_or_else(|error| panic!("{} retirement at {cut} turn {turn}: {error:?}", $phase));
                    settled += usize::from(before != context.retained_progress());
                    if done { break; }
                }
                assert!(owner.is_none() && cursor.is_none(), "{} must retire under its original payer", $phase);
                settled
            }};
        }
        assert!(retire_original!(projection, "returned projection") > 0);
        assert!(retire_original!(Some(reader), "captured reader") > 0);
        retire(reference);
        if cut == "complete" {
            let mut context = next_context!();
            let short = RetainedCloneGrant { maximum_copy_bytes: 0, ..context.retained_grant() };
            context.with_retained_loan(short, |context| {
                assert!(!frame_projection.as_mut().unwrap().take_seed_original(&mut seed, context)?);
                Ok(())
            }).unwrap();
            drop(context);
            assert!(seed.is_none());
            assert!(frame_projection.as_mut().unwrap().take_seed_original(&mut seed, &mut next_context!()).unwrap());
            let captured = seed.as_ref().unwrap();
            assert_eq!(captured.identity, identity);
            assert_eq!(captured.publication, 17);
            let result = &captured.result;
            assert_eq!(result.placements.len(), 1);
            assert_eq!(result.placements[0].instance.part_id, fixture["linear"]["placements"][0]["instance"]["partId"].as_str().unwrap());
            assert_eq!(result.placements[0].distance, fixture["linear"]["placements"][0]["distance"].as_f64().unwrap());
            assert_eq!(result.placements[0].translation, [1.25, -0.75]);
            assert_eq!(result.placements[0].angle, 0.125);
            assert_eq!(result.placements[0].instance.copy, 3);
            assert_eq!(result.unplaced.len(), 1);
            assert_eq!(result.unplaced[0].part_id, "beam-β");
            assert!(retire_original!(seed, "typed seed") > 0);
        }
        assert!(retire_original!(frame_projection, "frame witness") > 0);
        for _ in 0..8192 {
            let mut context = parent.borrow_context_for_turn(&dispatch, budget, clock, &mut sequence, &mut progress).unwrap();
            context.bind_original_clock_binding(8).unwrap();
            context.bind_original_source_epoch(19).unwrap();
            if context.with_original_retirement(|context| decoder.close_on_source(context)).unwrap() { break; }
        }
        assert!(decoder.terminal_is_empty());
        for _ in 0..8192 {
            if birth.terminal_is_empty() { break; }
            let mut context = parent.borrow_context_for_turn(&dispatch, budget, clock, &mut sequence, &mut progress).unwrap();
            context.bind_original_clock_binding(8).unwrap();
            context.bind_original_source_epoch(19).unwrap();
            context.with_original_retirement(|context| birth.close_step(context)).unwrap();
        }
        assert!(birth.terminal_is_empty());
        drop(dispatch);
        for _ in 0..8192 {
            if parent.terminal_is_empty() { break; }
            let mut closer = OriginalRetirementPump::new().turn(1 << 20, u64::MAX, clock, grant()).unwrap();
            let (poll, _) = closer.with_effect(|effect| parent.close_step(effect)).unwrap().unwrap();
            if let RetainedWorkPoll::Complete(turn) = poll { turn.result.unwrap(); }
        }
        assert!(parent.terminal_is_empty());
    }

}
