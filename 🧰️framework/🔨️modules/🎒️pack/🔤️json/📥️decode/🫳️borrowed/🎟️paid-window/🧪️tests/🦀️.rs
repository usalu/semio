//! 🧪️ Funded source windows across page and UTF-8 boundaries.
use semio_framework_pack_json::{JsonPaidReadWindow, JsonReadSource, JsonMemberPolicy};
use semio_framework_pack_json::native_decoding::NativeDecodeControl;
use semio_framework_value::{RetainedWorkOutcome, ValueError};
use std::cell::Cell;
use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll};

struct Pages<'a> {
    bytes: &'a [u8],
    width: usize,
    lookup: u64,
    reads: Cell<usize>,
    quotes: Cell<usize>,
}

impl JsonReadSource for Pages<'_> {
    fn byte_len(&self) -> usize { self.bytes.len() }
    fn byte_at(&self, index: usize) -> Option<u8> {
        self.reads.set(self.reads.get() + 1);
        let page = index / self.width;
        let offset = index % self.width;
        self.bytes.chunks(self.width).nth(page).and_then(|bytes| bytes.get(offset)).copied()
    }
    fn byte_work_demand(&self, _: usize) -> Result<u64, ValueError> {
        self.quotes.set(self.quotes.get() + 1);
        Ok(self.lookup)
    }
}

fn admit<const N: usize, S: JsonReadSource + ?Sized>(source: &S, start: usize, length: usize, control: &mut NativeDecodeControl<'_>, work: u64) -> RetainedWorkOutcome<Option<(JsonPaidReadWindow<N>, semio_framework_value::RetainedCloneProgress)>, ValueError> {
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
    let mut effects = semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::BankWallet::from_profile(&serde_json::json!({"items":1u64<<30,"copyBytes":1u64<<40,"capacityBytes":1u64<<40,"releaseBytes":1u64<<40,"depth":1u64<<20,"fuel":1u64<<60})));
    let mut result = None;
    effects.run(grant, work, |effect| {
        let outcome = JsonPaidReadWindow::<N>::admit(source, start, length, control, effect);
        let spent = outcome.work;
        result = Some(outcome);
        RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work: spent })
    });
    assert_ne!(effects.take_admitted(), Some(false));
    result.unwrap()
}

fn turn<const N: usize, S: JsonReadSource + ?Sized>(window: &mut JsonPaidReadWindow<N>, source: &S, control: &mut NativeDecodeControl<'_>, work: u64) -> RetainedWorkOutcome<bool, ValueError> {
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
    let mut effects = semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::BankWallet::from_profile(&serde_json::json!({"items":1u64<<30,"copyBytes":1u64<<40,"capacityBytes":1u64<<40,"releaseBytes":1u64<<40,"depth":1u64<<20,"fuel":1u64<<60})));
    let mut result = None;
    effects.run(grant, work, |effect| {
        let outcome = window.step(source, control, effect);
        let spent = outcome.work;
        result = Some(outcome);
        RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work: spent })
    });
    assert_ne!(effects.take_admitted(), Some(false));
    result.unwrap()
}

#[test]
fn funded_ranges_preserve_the_source_and_match_independent_json() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/cases.json")).unwrap();
    let width = law["pageBytes"].as_u64().unwrap() as usize;
    let lookup = law["lookupWork"].as_u64().unwrap();
    for case in law["cases"].as_array().unwrap() {
        let text = case["json"].as_str().unwrap();
        let original = serde_json::from_str::<serde_json::Value>(text);
        assert_eq!(original.is_ok(), case["valid"].as_bool().unwrap());
        let source = Pages { bytes: text.as_bytes(), width, lookup, reads: Cell::new(0), quotes: Cell::new(0) };
        let other = Pages { bytes: text.as_bytes(), width, lookup, reads: Cell::new(0), quotes: Cell::new(0) };
        let mut accepted = |_| true;
        let mut control = NativeDecodeControl::new_retained(&mut accepted);
        let unfunded = admit::<1200, _>(&source, 0, text.len(), &mut control, 1200);
        assert!(unfunded.result.unwrap().is_none());
        assert_eq!(unfunded.work, 0);
        assert_eq!(source.reads.get(), 0);
        let admission = admit::<1200, _>(&source, 0, text.len(), &mut control, 1201);
        assert_eq!(admission.work, 1201);
        let (mut window, progress) = admission.result.unwrap().unwrap();
        assert_eq!(progress.copied_items, 1);
        assert_eq!(progress.copied_bytes, JsonPaidReadWindow::<1200>::constructor_demand().copy_bytes);
        assert_eq!(window.bytes(), None);
        assert!(window.probe(0).is_err());
        assert!(!window.covers(0, text.len()));
        let (_, work) = window.next_demand(&source).unwrap().unwrap();
        assert_eq!(source.reads.get(), 0, "quoting must not fetch a byte");
        let denied = turn(&mut window, &source, &mut control, work - 1);
        assert!(!denied.result.unwrap());
        assert_eq!(denied.work, 0);
        assert_eq!(source.reads.get(), 0);
        assert!(turn(&mut window, &other, &mut control, work).result.is_err());
        assert_eq!(other.reads.get(), 0);
        for index in 0..text.len() {
            let outcome = turn(&mut window, &source, &mut control, work);
            assert_eq!(outcome.work, u128::from(work));
            assert_eq!(outcome.result.unwrap(), index + 1 == text.len());
            assert_eq!(window.position(), (0, index + 1));
            assert_eq!(window.progress().copied_items, 1);
            assert_eq!(window.progress().copied_bytes, 1);
            assert_eq!(source.reads.get(), index + 1);
        }
        let bytes = window.bytes().unwrap();
        assert_eq!(bytes, text.as_bytes());
        assert!(window.covers(0, text.len()));
        assert!(!window.covers(1, text.len()));
        assert!(!window.covers(usize::MAX, 1));
        for (index, &byte) in bytes.iter().enumerate() { assert_eq!(window.probe(index).unwrap(), Some(byte)); }
        assert_eq!(window.probe(text.len()).unwrap(), None);
        assert!(window.probe(text.len() + 1).is_err());
        let actual = semio_framework_pack_json::parse_bytes(bytes, JsonMemberPolicy::Reject);
        assert_eq!(actual.is_ok(), original.is_ok(), "{}", case["name"]);
        if let (Ok(actual), Ok(original)) = (actual, original) {
            assert_eq!(serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_string(&actual)).unwrap(), original);
        }
        let complete = turn(&mut window, &source, &mut control, work);
        assert!(complete.result.unwrap());
        assert_eq!(complete.work, 0);
        assert_eq!(source.reads.get(), text.len());
    }
}

#[test]
fn cancellation_and_range_validation_never_read_a_byte() {
    let source = Pages { bytes: br#"{"x":1}"#, width: 3, lookup: 5, reads: Cell::new(0), quotes: Cell::new(0) };
    let allowed = Cell::new(true);
    let mut callback = |_| allowed.get();
    let mut control = NativeDecodeControl::new_retained(&mut callback);
    assert!(admit::<4, _>(&source, 4, 4, &mut control, 5).result.is_err());
    assert!(admit::<4, _>(&source, usize::MAX, 1, &mut control, 5).result.is_err());
    assert!(admit::<4, _>(&source, 0, 5, &mut control, 5).result.is_err());
    let (empty, _) = admit::<4, _>(&source, source.byte_len(), 0, &mut control, 5).result.unwrap().unwrap();
    assert_eq!(empty.bytes(), Some([].as_slice()));
    assert_eq!(empty.probe(source.byte_len()).unwrap(), None);
    assert!(empty.probe(0).is_err());
    let (mut window, _) = admit::<4, _>(&source, 0, 4, &mut control, 5).result.unwrap().unwrap();
    allowed.set(false);
    let canceled = turn(&mut window, &source, &mut control, 6);
    assert!(canceled.result.is_err());
    assert_eq!(canceled.work, 0);
    assert_eq!(window.position(), (0, 0));
    assert_eq!(source.reads.get(), 0);
}

#[test]
fn original_paged_list_crosses_real_page_and_unicode_boundaries() {
    use semio_framework_value_persistent::list::PagedList;
    let text = r#"["\uD83C\uDF1E🌞é",-1.234567890123456e-107,true]"#;
    let expected: serde_json::Value = serde_json::from_str(text).unwrap();
    let mut pages = PagedList::<u8, 4096>::with_page_items(3);
    for &byte in text.as_bytes() { pages.try_push(byte).unwrap(); }
    let mut accepted = |_| true;
    let mut control = NativeDecodeControl::new_retained(&mut accepted);
    let (mut window, _) = admit::<1200, _>(&pages, 0, text.len(), &mut control, 1201).result.unwrap().unwrap();
    while !window.ready() {
        let (_, work) = window.next_demand(&pages).unwrap().unwrap();
        let denied = turn(&mut window, &pages, &mut control, work - 1);
        assert!(!denied.result.unwrap());
        assert_eq!(denied.work, 0);
        let admitted = turn(&mut window, &pages, &mut control, work);
        assert_eq!(admitted.work, u128::from(work));
        admitted.result.unwrap();
    }
    assert_eq!(window.bytes().unwrap(), text.as_bytes());
    let result = semio_framework_pack_json::parse_bytes(window.bytes().unwrap(), JsonMemberPolicy::Reject).unwrap();
    assert_eq!(serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_string(&result)).unwrap(), expected);
}

#[test]
#[ignore = "generic grammar source reads are not yet funded"]
fn generic_grammar_pays_each_lookup_before_exposing_any_result() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/cases.json")).unwrap();
    let width = law["pageBytes"].as_u64().unwrap() as usize;
    let lookup = law["lookupWork"].as_u64().unwrap();
    for case in law["cases"].as_array().unwrap() {
        let text = case["json"].as_str().unwrap();
        let oracle = serde_json::from_str::<serde_json::Value>(text);
        let source = Pages { bytes: text.as_bytes(), width, lookup, reads: Cell::new(0), quotes: Cell::new(0) };
        let mut parser = semio_framework_pack_json::JsonGrammarCursor::<semio_framework_pack_json::Value>::new(JsonMemberPolicy::Reject);
        let mut accepted = |_| true;
        let mut control = NativeDecodeControl::new_retained(&mut accepted);
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 };
        let mut result = None;
        for _ in 0..10000 {
            let before = source.reads.get();
            let demand = parser.normal_step_demands(&source);
            assert_eq!(source.reads.get(), before, "unfunded quote: {}", case["name"]);
            demand.unwrap();
            let mut effects = semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::BankWallet::from_profile(&serde_json::json!({"items":1u64<<30,"copyBytes":1u64<<40,"capacityBytes":1u64<<40,"releaseBytes":1u64<<40,"depth":1u64<<20,"fuel":1u64<<60})));
            let mut turn = None;
            effects.run(grant, 1 << 20, |effect| {
                let value = parser.step_source(&source, 1, &mut control, effect, false);
                let work = effect.performed_work();
                turn = Some((value, work));
                RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
            });
            assert_ne!(effects.take_admitted(), Some(false));
            let (value, work) = turn.unwrap();
            let reads = source.reads.get() - before;
            assert!(work >= (reads as u128) * u128::from(lookup), "unfunded read: {}", case["name"]);
            match value {
                Ok(Some(value)) => { result = Some(Ok(value)); break; }
                Err(error) => { result = Some(Err(error)); break; }
                Ok(None) => {}
            }
        }
        let result = result.expect("generic grammar must make bounded progress");
        assert_eq!(result.is_ok(), oracle.is_ok(), "{}", case["name"]);
        if let (Ok(actual), Ok(expected)) = (result, oracle) {
            assert_eq!(serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_string(&actual)).unwrap(), expected);
        }
    }
}

#[test]
fn paid_probe_distinguishes_uncovered_source_from_real_eof() {
    let source = Pages { bytes: br#"{"x":1}"#, width: 3, lookup: 5, reads: Cell::new(0), quotes: Cell::new(0) };
    let mut accepted = |_| true;
    let mut control = NativeDecodeControl::new_retained(&mut accepted);
    let (mut window, _) = admit::<4, _>(&source, 2, 4, &mut control, 5).result.unwrap().unwrap();
    assert!(window.probe(2).is_err());
    for _ in 0..4 {
        let (_, work) = window.next_demand(&source).unwrap().unwrap();
        turn(&mut window, &source, &mut control, work).result.unwrap();
    }
    assert_eq!(window.bytes(), Some(&source.bytes[2..6]));
    assert!(window.covers(2, 4));
    assert!(!window.covers(1, 1));
    assert!(!window.covers(6, 1));
    assert!(window.probe(1).is_err());
    assert_eq!(window.probe(2).unwrap(), Some(source.bytes[2]));
    assert!(window.probe(6).is_err());
    assert_eq!(window.probe(source.byte_len()).unwrap(), None);
    assert_eq!(source.reads.get(), 4);
}

#[test]
fn actual_grammar_quotes_from_paid_root_and_token_lookahead() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/cases.json")).unwrap();
    let width = law["pageBytes"].as_u64().unwrap() as usize;
    let lookup = law["lookupWork"].as_u64().unwrap();
    for case in law["cases"].as_array().unwrap().iter().filter(|case| case["valid"] == true) {
        let text = case["json"].as_str().unwrap();
        let oracle: serde_json::Value = serde_json::from_str(text).unwrap();
        let source = Pages { bytes: text.as_bytes(), width, lookup, reads: Cell::new(0), quotes: Cell::new(0) };
        let other = Pages { bytes: text.as_bytes(), width, lookup, reads: Cell::new(0), quotes: Cell::new(0) };
        let mut parser = semio_framework_pack_json::JsonGrammarCursor::<semio_framework_pack_json::Value>::new(JsonMemberPolicy::Reject);
        let mut accepted = |_| true;
        let mut control = NativeDecodeControl::new_retained(&mut accepted);
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 };
        let mut result = None;
        for _ in 0..10000 {
            let position = parser.paid_quote_position();
            let length = 12.min(text.len() - position);
            let (mut window, _) = admit::<12, _>(&source, position, length, &mut control, 13).result.unwrap().unwrap();
            if length > 0 {
                assert!(semio_framework_pack_json::paid_json_token_demand(&parser, &source, &window).is_err());
                while !window.ready() {
                    let (_, work) = window.next_demand(&source).unwrap().unwrap();
                    turn(&mut window, &source, &mut control, work).result.unwrap();
                }
            }
            assert!(semio_framework_pack_json::paid_json_token_demand(&parser, &other, &window).is_err());
            let reads = source.reads.get();
            let actual = semio_framework_pack_json::paid_json_token_demand(&parser, &source, &window).unwrap();
            assert_eq!(source.reads.get(), reads, "paid quotation read original source");
            let expected = parser.normal_step_demands(text.as_bytes()).unwrap();
            assert_eq!((actual.copy_bytes, actual.capacity_bytes, actual.release_bytes, actual.depth),
                (expected.copy_bytes, expected.capacity_bytes, expected.release_bytes, expected.depth), "{}", case["name"]);
            let mut effects = semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::BankWallet::from_profile(&serde_json::json!({"items":1u64<<30,"copyBytes":1u64<<40,"capacityBytes":1u64<<40,"releaseBytes":1u64<<40,"depth":1u64<<20,"fuel":1u64<<60})));
            let mut stepped = None;
            effects.run(grant, 1 << 20, |effect| {
                stepped = Some(parser.step(text, 1, &mut control, effect));
                RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work: effect.performed_work() })
            });
            assert_ne!(effects.take_admitted(), Some(false));
            match stepped.unwrap().unwrap() {
                Some(value) => { result = Some(value); break; }
                None => {}
            }
        }
        let value = result.expect("contiguous grammar must finish");
        assert_eq!(serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_string(&value)).unwrap(), oracle);
    }
}

#[test]
fn paid_generic_token_turns_match_json_and_gate_number_history() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/cases.json")).unwrap();
    let width = law["pageBytes"].as_u64().unwrap() as usize;
    let lookup = law["lookupWork"].as_u64().unwrap();
    for case in law["cases"].as_array().unwrap().iter().filter(|case| case["valid"] == true) {
        let text = case["json"].as_str().unwrap();
        let oracle: serde_json::Value = serde_json::from_str(text).unwrap();
        let source = Pages { bytes: text.as_bytes(), width, lookup, reads: Cell::new(0), quotes: Cell::new(0) };
        let mut parser = semio_framework_pack_json::JsonGrammarCursor::<semio_framework_pack_json::Value>::new(JsonMemberPolicy::Reject);
        let mut accepted = |_| true;
        let mut control = NativeDecodeControl::new_retained(&mut accepted);
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 };
        let mut result = None;
        let mut number = false;
        for _ in 0..10000 {
            let Some((position, length)) = semio_framework_pack_json::paid_token_lookahead(&parser, &source).unwrap() else { number = true; break; };
            let (mut window, _) = admit::<12, _>(&source, position, length, &mut control, 13).result.unwrap().unwrap();
            while !window.ready() {
                let (_, work) = window.next_demand(&source).unwrap().unwrap();
                turn(&mut window, &source, &mut control, work).result.unwrap();
            }
            let reads = source.reads.get();
            let mut effects = semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::BankWallet::from_profile(&serde_json::json!({"items":1u64<<30,"copyBytes":1u64<<40,"capacityBytes":1u64<<40,"releaseBytes":1u64<<40,"depth":1u64<<20,"fuel":1u64<<60})));
            let mut stepped = None;
            effects.run(grant, 1 << 20, |effect| {
                let outcome = semio_framework_pack_json::step_paid_json_token(&mut parser, &source, &window, &mut control, effect);
                let work = effect.performed_work();
                stepped = Some((outcome, work));
                RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
            });
            assert_ne!(effects.take_admitted(), Some(false));
            assert_eq!(source.reads.get(), reads, "token turn bypassed its paid window");
            let (outcome, work) = stepped.unwrap();
            assert_eq!(u128::from(parser.last_turn_work()), work);
            assert!(parser.normal_step_progress().copied_items <= 1);
            match outcome.unwrap() {
                semio_framework_pack_json::JsonPaidTokenTurn::Advanced(Some(value)) => { result = Some(value); break; }
                semio_framework_pack_json::JsonPaidTokenTurn::Advanced(None) => {}
                semio_framework_pack_json::JsonPaidTokenTurn::NumberHistory => { number = true; break; }
            }
        }
        if case["name"] == "escaped-and-number" {
            assert!(number);
            assert!(result.is_none());
            assert_eq!(parser.phase(), "number");
        } else {
            assert!(!number, "unexpected numeric frontier: {}", case["name"]);
            let value = result.expect("paid generic grammar must finish");
            assert_eq!(serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_string(&value)).unwrap(), oracle);
        }
    }
}

#[test]
fn paid_generic_token_yield_and_cancellation_preserve_source_frontier() {
    let source = Pages { bytes: b"true", width: 3, lookup: 5, reads: Cell::new(0), quotes: Cell::new(0) };
    let allowed = Cell::new(true);
    let mut callback = |_| allowed.get();
    let mut control = NativeDecodeControl::new_retained(&mut callback);
    let mut parser = semio_framework_pack_json::JsonGrammarCursor::<semio_framework_pack_json::Value>::new(JsonMemberPolicy::Reject);
    let (position, length) = semio_framework_pack_json::paid_token_lookahead(&parser, &source).unwrap().unwrap();
    let (mut window, _) = admit::<12, _>(&source, position, length, &mut control, 13).result.unwrap().unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
    let wallet = || semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::BankWallet::from_profile(&serde_json::json!({"items":1u64<<30,"copyBytes":1u64<<40,"capacityBytes":1u64<<40,"releaseBytes":1u64<<40,"depth":1u64<<20,"fuel":1u64<<60})));
    let mut effects = wallet();
    let mut result = None;
    effects.run(grant, 32, |effect| {
        result = Some(semio_framework_pack_json::step_paid_json_token(&mut parser, &source, &window, &mut control, effect));
        RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work: effect.performed_work() })
    });
    assert!(result.unwrap().is_err());
    assert_eq!(source.reads.get(), 0);
    assert_eq!(parser.validated_position(), 0);
    while !window.ready() {
        let (_, work) = window.next_demand(&source).unwrap().unwrap();
        turn(&mut window, &source, &mut control, work).result.unwrap();
    }
    let reads = source.reads.get();
    allowed.set(false);
    let mut effects = wallet();
    let mut result = None;
    effects.run(grant, 32, |effect| {
        result = Some(semio_framework_pack_json::step_paid_json_token(&mut parser, &source, &window, &mut control, effect));
        RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work: effect.performed_work() })
    });
    assert!(result.unwrap().is_err());
    assert_eq!(parser.validated_position(), 0);
    assert_eq!(parser.last_turn_work(), 0);
    assert_eq!(source.reads.get(), reads);
}

#[test]
fn paid_number_history_matches_independent_decimal_across_windows() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/number-cases.json")).unwrap();
    let width = law["pageBytes"].as_u64().unwrap() as usize;
    let lookup = law["lookupWork"].as_u64().unwrap();
    for case in law["cases"].as_array().unwrap() {
        let text = format!("[{}{}{}]", case["prefix"].as_str().unwrap(), case["digit"].as_str().unwrap().repeat(case["repeat"].as_u64().unwrap() as usize), case["suffix"].as_str().unwrap());
        let oracle: serde_json::Value = serde_json::from_str(&text).unwrap();
        let source = Pages { bytes: text.as_bytes(), width, lookup, reads: Cell::new(0), quotes: Cell::new(0) };
        let mut parser = semio_framework_pack_json::JsonGrammarCursor::<semio_framework_pack_json::Value>::new(JsonMemberPolicy::Reject);
        let mut accepted = |_| true;
        let mut control = NativeDecodeControl::new_retained(&mut accepted);
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 };
        let wallet = || semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::BankWallet::from_profile(&serde_json::json!({"items":1u64<<30,"copyBytes":1u64<<40,"capacityBytes":1u64<<40,"releaseBytes":1u64<<40,"depth":1u64<<20,"fuel":1u64<<60})));
        let mut result = None;
        let mut saw_multiple_windows = false;
        for _ in 0..20000 {
            let numeric = parser.phase() == "number";
            let (position, length) = if numeric {
                semio_framework_pack_json::paid_number_lookahead(&parser, &source).unwrap()
            } else {
                semio_framework_pack_json::paid_token_lookahead(&parser, &source).unwrap().unwrap()
            };
            let (mut current, _) = admit::<12, _>(&source, position, length, &mut control, 13).result.unwrap().unwrap();
            while !current.ready() {
                let (_, work) = current.next_demand(&source).unwrap().unwrap();
                turn(&mut current, &source, &mut control, work).result.unwrap();
            }
            if numeric {
                let need = semio_framework_pack_json::paid_number_history_lookahead(&parser, &source, &current).unwrap();
                let mut windows = Vec::new();
                if let Some((start, length)) = need {
                    if length > 12 {
                        saw_multiple_windows = true;
                        let before = parser.position();
                        let reads = source.reads.get();
                        let mut effects = wallet();
                        let mut missing = None;
                        effects.run(grant, 1, |effect| {
                            missing = Some(semio_framework_pack_json::step_paid_json_number(&mut parser, &source, &current, &[], &mut control, effect));
                            RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work: effect.performed_work() })
                        });
                        assert!(matches!(missing.unwrap().unwrap(), semio_framework_pack_json::JsonPaidNumberTurn::NeedsHistory { position, length: count } if position == start && count == length));
                        assert_eq!(parser.position(), before);
                        assert_eq!(source.reads.get(), reads);
                    }
                    for offset in (0..length).step_by(12) {
                        let amount = (length - offset).min(12);
                        let (mut window, _) = admit::<12, _>(&source, start + offset, amount, &mut control, 13).result.unwrap().unwrap();
                        while !window.ready() {
                            let (_, work) = window.next_demand(&source).unwrap().unwrap();
                            turn(&mut window, &source, &mut control, work).result.unwrap();
                        }
                        windows.push(window);
                    }
                }
                let refs: Vec<_> = windows.iter().collect();
                if need.is_some_and(|(_, length)| length > 12) {
                    let before = parser.position();
                    let mut effects = wallet();
                    let mut yielded = None;
                    effects.run(grant, 1, |effect| {
                        yielded = Some(semio_framework_pack_json::step_paid_json_number(&mut parser, &source, &current, &refs, &mut control, effect));
                        RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work: effect.performed_work() })
                    });
                    assert!(matches!(yielded.unwrap().unwrap(), semio_framework_pack_json::JsonPaidNumberTurn::Yielded));
                    assert_eq!(parser.position(), before);
                }
                let reads = source.reads.get();
                let mut effects = wallet();
                let mut stepped = None;
                effects.run(grant, 1 << 20, |effect| {
                    let outcome = semio_framework_pack_json::step_paid_json_number(&mut parser, &source, &current, &refs, &mut control, effect);
                    let work = effect.performed_work();
                    stepped = Some((outcome, work));
                    RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
                });
                assert_eq!(source.reads.get(), reads, "numeric turn bypassed retained windows");
                let (outcome, work) = stepped.unwrap();
                assert_eq!(u128::from(parser.last_turn_work()), work);
                match outcome.unwrap() {
                    semio_framework_pack_json::JsonPaidNumberTurn::Advanced(Some(value)) => { result = Some(value); break; }
                    semio_framework_pack_json::JsonPaidNumberTurn::Advanced(None) => {}
                    _ => panic!("fully funded numeric window did not advance"),
                }
            } else {
                let reads = source.reads.get();
                let mut effects = wallet();
                let mut stepped = None;
                effects.run(grant, 1 << 20, |effect| {
                    stepped = Some(semio_framework_pack_json::step_paid_json_token(&mut parser, &source, &current, &mut control, effect));
                    RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work: effect.performed_work() })
                });
                assert_eq!(source.reads.get(), reads);
                match stepped.unwrap().unwrap() {
                    semio_framework_pack_json::JsonPaidTokenTurn::Advanced(Some(value)) => { result = Some(value); break; }
                    semio_framework_pack_json::JsonPaidTokenTurn::Advanced(None) => {}
                    _ => panic!("token turn unexpectedly entered numeric history"),
                }
            }
        }
        let value = result.expect("paid number parser must finish");
        assert_eq!(serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_string(&value)).unwrap(), oracle, "{}", case["name"]);
        if case["name"] == "long-sticky-fraction" { assert!(saw_multiple_windows); }
    }
}

#[test]
fn paid_receiver_composes_numeric_and_token_turns_and_returns_original_value() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/cases.json")).unwrap();
    assert_eq!(semio_framework_pack_json::JSON_PAID_MAX_NUMERIC_WORK, 2402);
    assert!(semio_framework_pack_json::JSON_PAID_MAX_NUMERIC_WORK <= 4096);
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 };
    let wallet = || semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::BankWallet::from_profile(&serde_json::json!({"items":1u64<<30,"copyBytes":1u64<<40,"capacityBytes":1u64<<40,"releaseBytes":1u64<<40,"depth":1u64<<20,"fuel":1u64<<60})));
    let mut cases: Vec<(String, String)> = law["cases"].as_array().unwrap().iter().filter(|case| case["valid"] == true).map(|case| (case["name"].as_str().unwrap().to_owned(), case["json"].as_str().unwrap().to_owned())).collect();
    let numbers: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/number-cases.json")).unwrap();
    let long = numbers["cases"].as_array().unwrap().iter().find(|case| case["name"] == "long-sticky-fraction").unwrap();
    cases.push(("long-sticky-fraction".into(), format!("[{}{}{}]", long["prefix"].as_str().unwrap(), long["digit"].as_str().unwrap().repeat(long["repeat"].as_u64().unwrap() as usize), long["suffix"].as_str().unwrap())));
    for (name, text) in cases {
        let oracle: serde_json::Value = serde_json::from_str(&text).unwrap();
        let source = Pages { bytes: text.as_bytes(), width: 3, lookup: 5, reads: Cell::new(0), quotes: Cell::new(0) };
        let accepting = Cell::new(true);
        let mut accepted = |_| accepting.get();
        let mut control = NativeDecodeControl::new_retained(&mut accepted);
        let work = semio_framework_pack_json::JsonPaidGrammarReceiver::<semio_framework_pack_json::Value>::constructor_work().unwrap();
        assert!(work <= 4096);
        let mut effects = wallet();
        let mut denied = None;
        effects.run(grant, work - 1, |effect| {
            let turn = semio_framework_pack_json::JsonPaidGrammarReceiver::<semio_framework_pack_json::Value>::admit(&source, JsonMemberPolicy::Reject, semio_framework_pack_json::JsonReadLimits { maximum_bytes: 1 << 20, maximum_allocation_bytes: 1 << 20, maximum_depth: 64, maximum_items: 1 << 20 }, &mut control, effect);
            let spent = turn.work;
            denied = Some(turn);
            RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work: spent })
        });
        assert!(denied.unwrap().result.unwrap().is_none());
        assert_eq!(source.reads.get(), 0);
        let mut effects = wallet();
        let mut admitted = None;
        effects.run(grant, work, |effect| {
            let turn = semio_framework_pack_json::JsonPaidGrammarReceiver::admit(&source, JsonMemberPolicy::Reject, semio_framework_pack_json::JsonReadLimits { maximum_bytes: 1 << 20, maximum_allocation_bytes: 1 << 20, maximum_depth: 64, maximum_items: 1 << 20 }, &mut control, effect);
            let spent = turn.work;
            admitted = Some(turn);
            RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work: spent })
        });
        let (mut receiver, _) = admitted.unwrap().result.unwrap().unwrap();
        assert_eq!(source.reads.get(), 0);
        if name == "split-surrogate" {
            let (position, length) = receiver.next_window(&source).unwrap();
            let (mut current, _) = admit::<12, _>(&source, position, length, &mut control, 13).result.unwrap().unwrap();
            while !current.ready() { let (_, work) = current.next_demand(&source).unwrap().unwrap(); turn(&mut current, &source, &mut control, work).result.unwrap(); }
            let reads = source.reads.get();
            accepting.set(false);
            let mut effects = wallet();
            let mut cancelled = None;
            effects.run(grant, 4096, |effect| {
                let outcome = receiver.step(&source, &current, &[], &mut control, effect);
                let work = outcome.work;
                cancelled = Some(outcome);
                RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
            });
            let cancelled = cancelled.unwrap();
            assert!(cancelled.result.is_err());
            assert_eq!(cancelled.work, 0);
            assert_eq!(receiver.position(), 0);
            assert_eq!(source.reads.get(), reads);
            accepting.set(true);
        }
        let mut result = None;
        for _ in 0..10000 {
            let reads = source.reads.get();
            let (position, length) = receiver.next_window(&source).unwrap();
            assert_eq!(source.reads.get(), reads);
            let (mut current, _) = admit::<12, _>(&source, position, length, &mut control, 13).result.unwrap().unwrap();
            while !current.ready() { let (_, work) = current.next_demand(&source).unwrap().unwrap(); turn(&mut current, &source, &mut control, work).result.unwrap(); }
            let mut history = Vec::new();
            if receiver.phase() == "number" {
                if let Some((start, length)) = receiver.number_history_need(&source, &current).unwrap() {
                    for offset in (0..length).step_by(12) {
                        let amount = (length - offset).min(12);
                        let (mut window, _) = admit::<12, _>(&source, start + offset, amount, &mut control, 13).result.unwrap().unwrap();
                        while !window.ready() { let (_, work) = window.next_demand(&source).unwrap().unwrap(); turn(&mut window, &source, &mut control, work).result.unwrap(); }
                        history.push(window);
                    }
                }
            }
            let refs: Vec<_> = history.iter().collect();
            let reads = source.reads.get();
            let mut effects = wallet();
            let mut advanced = None;
            effects.run(grant, 4096, |effect| {
                let outcome = receiver.step(&source, &current, &refs, &mut control, effect);
                let work = outcome.work;
                advanced = Some(outcome);
                RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
            });
            assert_eq!(source.reads.get(), reads);
            match advanced.unwrap().result.unwrap() {
                semio_framework_pack_json::JsonPaidReceiveStep::Complete(value, _) => { result = Some(value); break; }
                semio_framework_pack_json::JsonPaidReceiveStep::Progress(_) => {}
                _ => panic!("funded receiver did not progress"),
            }
        }
        let value = result.expect("paid receiver must return its original value");
        assert_eq!(serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_string(&value)).unwrap(), oracle);
        let mut original = Some(receiver);
        let mut effects = wallet();
        let mut admitted = None;
        effects.run(grant, 4096, |effect| {
            let outcome = semio_framework_value::admit_owned_retirement(&mut original, effect);
            let work = outcome.work;
            admitted = Some(outcome);
            RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
        });
        let (owner, _) = admitted.unwrap().result.unwrap().unwrap();
        assert!(original.is_none());
        let mut owner = Some(owner);
        for _ in 0..10000 {
            if owner.is_none() { break; }
            let mut effects = wallet();
            let mut closed = None;
            effects.run(grant, 4096, |effect| {
                let outcome = semio_framework_value::close_factory_ticket(&mut owner, grant.maximum_copy_bytes, effect);
                let work = match &outcome { RetainedWorkPoll::Complete(turn) => turn.work, RetainedWorkPoll::Pending { work } => *work };
                closed = Some(outcome);
                RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
            });
            if let RetainedWorkPoll::Complete(turn) = closed.unwrap() { turn.result.unwrap(); }
        }
        assert!(owner.is_none(), "receiver must retire its original grammar");
    }
}

#[test]
fn paid_session_owns_windows_publishes_and_retires_originals() {
    let laws: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/number-cases.json")).unwrap();
    let case = laws["cases"].as_array().unwrap().iter().find(|case| case["name"] == "long-sticky-fraction").unwrap();
    let text = format!("[{}{}{}]", case["prefix"].as_str().unwrap(), case["digit"].as_str().unwrap().repeat(case["repeat"].as_u64().unwrap() as usize), case["suffix"].as_str().unwrap());
    let oracle: serde_json::Value = serde_json::from_str(&text).unwrap();
    let source = Pages { bytes: text.as_bytes(), width: 3, lookup: 5, reads: Cell::new(0), quotes: Cell::new(0) };
    let allowed = Cell::new(true);
    let mut callback = |_| allowed.get();
    let mut control = NativeDecodeControl::new_retained(&mut callback);
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 };
    let wallet = || semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::BankWallet::from_profile(&serde_json::json!({"items":1u64<<30,"copyBytes":1u64<<40,"capacityBytes":1u64<<40,"releaseBytes":1u64<<40,"depth":1u64<<20,"fuel":1u64<<60})));
    assert_eq!(semio_framework_pack_json::JSON_PAID_MAX_SESSION_NUMBER_WORK, 2404);
    assert!(semio_framework_pack_json::JSON_PAID_MAX_SESSION_NUMBER_WORK <= 4096);
    assert!(semio_framework_pack_json::JsonPaidGrammarSession::<semio_framework_pack_json::Value>::constructor_work().unwrap() <= 4096);
    assert!(semio_framework_pack_json::JsonPaidGrammarSession::<semio_framework_value::DslValue>::constructor_work().unwrap() <= 4096);
    for cancel_during_history in [false, true] {
        let mut effects = wallet();
        let mut admitted = None;
        effects.run(grant, 4096, |effect| {
            let turn = semio_framework_pack_json::JsonPaidGrammarReceiver::<semio_framework_pack_json::Value>::admit(&source, JsonMemberPolicy::Reject, semio_framework_pack_json::JsonReadLimits { maximum_bytes: 1 << 20, maximum_allocation_bytes: 1 << 20, maximum_depth: 64, maximum_items: 1 << 20 }, &mut control, effect);
            let work = turn.work; admitted = Some(turn);
            RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
        });
        let (receiver, _) = admitted.unwrap().result.unwrap().unwrap();
        let mut original = Some(receiver);
        let mut effects = wallet();
        let mut admitted = None;
        effects.run(grant, 4096, |effect| {
            let turn = semio_framework_pack_json::JsonPaidGrammarSession::admit(&mut original, &mut control, effect);
            let work = turn.work; admitted = Some(turn);
            RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
        });
        let (mut session, _) = admitted.unwrap().result.unwrap().unwrap();
        assert!(original.is_none());
        let mut stopped = false;
        let mut denied_phases = std::collections::HashSet::new();
        for _ in 0..30000 {
            if cancel_during_history && session.phase() == "fill-history" {
                allowed.set(false);
                let mut effects = wallet(); let mut stopped_turn = None;
                effects.run(grant, 4096, |effect| {
                    let turn = session.advance(&source, &mut control, effect);
                    let work = turn.work; stopped_turn = Some(turn);
                    RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
                });
                let turn = stopped_turn.unwrap();
                assert!(matches!(turn.result.unwrap(), semio_framework_pack_json::JsonPaidSessionStep::Fault(_)));
                assert_eq!(turn.work, 1);
                assert_eq!(session.fault().unwrap().kind(), semio_framework_value::ValueRefusalKind::Canceled);
                allowed.set(true); stopped = true; break;
            }
            let reads = source.reads.get();
            let demand = session.next_demand(&source).unwrap();
            assert_eq!(source.reads.get(), reads, "session quotation read original source");
            if let Some(quote) = &demand {
                assert!(semio_framework_value::retained_clone::retained_clone_grant_admits(grant, quote.retained));
                assert!(quote.minimum_work <= 4096);
                let exact = quote.exact_work.expect("every active source or grammar turn quotes exact work");
                assert_eq!(quote.minimum_work, exact + 1);
                if denied_phases.insert(session.phase()) || exact > 1200 {
                    let before_phase = session.phase(); let before_reads = source.reads.get();
                    let mut effects = wallet(); let mut denied = None;
                    effects.run(grant, quote.minimum_work - 1, |effect| {
                        let turn = session.advance(&source, &mut control, effect);
                        let work = turn.work; denied = Some(turn);
                        RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
                    });
                    let denied = denied.unwrap();
                    assert!(matches!(denied.result.unwrap(), semio_framework_pack_json::JsonPaidSessionStep::Yielded));
                    assert_eq!(denied.work, 0);
                    assert_eq!(session.phase(), before_phase);
                    assert_eq!(source.reads.get(), before_reads);
                }
            }
            let mut effects = wallet(); let mut advanced = None;
            effects.run(grant, 4096, |effect| {
                let turn = session.advance(&source, &mut control, effect);
                let work = turn.work; advanced = Some(turn);
                RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
            });
            let turn = advanced.unwrap();
            assert!(turn.work <= 4096);
            if let Some(exact) = demand.as_ref().and_then(|quote| quote.exact_work) { assert_eq!(turn.work, u128::from(exact)); }
            assert!(turn.work >= ((source.reads.get() - reads) as u128) * 5);
            match turn.result.unwrap() {
                semio_framework_pack_json::JsonPaidSessionStep::Ready => { stopped = true; break; }
                semio_framework_pack_json::JsonPaidSessionStep::Progress(progress) => assert!(progress.fits(grant)),
                semio_framework_pack_json::JsonPaidSessionStep::Fault(_) => panic!("valid session retained a fault"),
                semio_framework_pack_json::JsonPaidSessionStep::Yielded => panic!("funded session stalled"),
            }
        }
        assert!(stopped);
        if !cancel_during_history {
            session.validate_source(&source).unwrap();
            let other = Pages { bytes: text.as_bytes(), width: 3, lookup: 5, reads: Cell::new(0), quotes: Cell::new(0) };
            assert!(session.validate_source(&other).is_err());
            let (handoff, work) = session.slot_handoff_demand().unwrap().unwrap();
            assert!(semio_framework_value::retained_clone::retained_clone_grant_admits(grant, handoff));
            let mut target = None; let mut effects = wallet(); let mut denied = None;
            effects.run(grant, work - 1, |effect| {
                let turn = session.take_output_into(&mut target, &mut control, effect);
                let work = turn.work; denied = Some(turn);
                RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
            });
            assert!(denied.unwrap().result.unwrap().is_none());
            assert!(target.is_none()); assert_eq!(session.phase(), "ready");
            let mut occupied = Some(semio_framework_pack_json::Value::Null);
            let mut effects = wallet(); let mut rejected = None;
            effects.run(grant, work, |effect| {
                let turn = session.take_output_into(&mut occupied, &mut control, effect);
                let work = turn.work; rejected = Some(turn);
                RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
            });
            let rejected = rejected.unwrap();
            assert!(rejected.result.is_err()); assert_eq!(rejected.work, 0);
            assert!(matches!(occupied, Some(semio_framework_pack_json::Value::Null))); assert_eq!(session.phase(), "ready");
            allowed.set(false);
            let mut effects = wallet(); let mut canceled = None;
            effects.run(grant, work, |effect| {
                let turn = session.take_output_into(&mut target, &mut control, effect);
                let work = turn.work; canceled = Some(turn);
                RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
            });
            assert!(canceled.unwrap().result.is_err()); assert!(target.is_none()); assert_eq!(session.phase(), "ready");
            allowed.set(true);
            let mut effects = wallet(); let mut published = None;
            effects.run(grant, work, |effect| {
                let turn = session.take_output_into(&mut target, &mut control, effect);
                let work = turn.work; published = Some(turn);
                RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
            });
            let progress = published.unwrap().result.unwrap().unwrap();
            assert!(progress.fits(grant)); assert_eq!(session.phase(), "published");
            let value = target.take().unwrap();
            assert_eq!(serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_string(&value)).unwrap(), oracle);
        }
        let mut original = Some(session);
        let mut effects = wallet(); let mut admitted = None;
        effects.run(grant, 4096, |effect| {
            let turn = semio_framework_value::admit_owned_retirement(&mut original, effect);
            let work = turn.work; admitted = Some(turn);
            RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
        });
        let (owner, _) = admitted.unwrap().result.unwrap().unwrap();
        assert!(original.is_none());
        let mut owner = Some(owner);
        for _ in 0..30000 {
            if owner.is_none() { break; }
            let mut effects = wallet(); let mut closed = None;
            effects.run(grant, 4096, |effect| {
                let turn = semio_framework_value::close_factory_ticket(&mut owner, grant.maximum_copy_bytes, effect);
                let work = match &turn { RetainedWorkPoll::Complete(turn) => turn.work, RetainedWorkPoll::Pending { work } => *work };
                closed = Some(turn);
                RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
            });
            if let RetainedWorkPoll::Complete(turn) = closed.unwrap() { turn.result.unwrap(); }
        }
        assert!(owner.is_none(), "session must retire all original cursor and window owners");
    }
}

fn close_paid_test_owner<T: semio_framework_value::retirement::RetireOwned>(value: T, grant: RetainedCloneGrant) {
    let wallet = || semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::BankWallet::from_profile(&serde_json::json!({"items":1u64<<30,"copyBytes":1u64<<40,"capacityBytes":1u64<<40,"releaseBytes":1u64<<40,"depth":1u64<<20,"fuel":1u64<<60})));
    let mut original = Some(value);
    let mut effects = wallet(); let mut admitted = None;
    effects.run(grant, 4096, |effect| {
        let turn = semio_framework_value::admit_owned_retirement(&mut original, effect);
        let work = turn.work; admitted = Some(turn);
        RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
    });
    let (owner, _) = admitted.unwrap().result.unwrap().unwrap();
    assert!(original.is_none());
    let mut owner = Some(owner);
    for _ in 0..30000 {
        if owner.is_none() { return; }
        let mut effects = wallet(); let mut closed = None;
        effects.run(grant, 4096, |effect| {
            let turn = semio_framework_value::close_factory_ticket(&mut owner, grant.maximum_copy_bytes, effect);
            let work = match &turn { RetainedWorkPoll::Complete(turn) => turn.work, RetainedWorkPoll::Pending { work } => *work };
            closed = Some(turn);
            RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
        });
        if let RetainedWorkPoll::Complete(turn) = closed.unwrap() { turn.result.unwrap(); }
    }
    panic!("paid original did not retire");
}

#[test]
fn paid_session_quotes_and_holds_original_diagnostics_until_funded_handoff() {
    let laws: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/errors.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 };
    let wallet = || semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::BankWallet::from_profile(&serde_json::json!({"items":1u64<<30,"copyBytes":1u64<<40,"capacityBytes":1u64<<40,"releaseBytes":1u64<<40,"depth":1u64<<20,"fuel":1u64<<60})));
    for case in laws["cases"].as_array().unwrap() {
        let text = case["json"].as_str().unwrap();
        assert_eq!(serde_json::from_str::<serde_json::Value>(text).is_ok(), case["oracleValid"].as_bool().unwrap());
        let source = Pages { bytes: text.as_bytes(), width: 3, lookup: 5, reads: Cell::new(0), quotes: Cell::new(0) };
        let mut accepted = |_| true; let mut control = NativeDecodeControl::new_retained(&mut accepted);
        let mut effects = wallet(); let mut admitted = None;
        effects.run(grant, 4096, |effect| {
            let turn = semio_framework_pack_json::JsonPaidGrammarReceiver::<semio_framework_pack_json::Value>::admit(&source, JsonMemberPolicy::Reject, semio_framework_pack_json::JsonReadLimits { maximum_bytes: 1 << 20, maximum_allocation_bytes: 1 << 20, maximum_depth: 64, maximum_items: 1 << 20 }, &mut control, effect);
            let work = turn.work; admitted = Some(turn);
            RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
        });
        let (receiver, _) = admitted.unwrap().result.unwrap().unwrap();
        let mut receiver = Some(receiver); let mut effects = wallet(); let mut admitted = None;
        effects.run(grant, 4096, |effect| {
            let turn = semio_framework_pack_json::JsonPaidGrammarSession::admit(&mut receiver, &mut control, effect);
            let work = turn.work; admitted = Some(turn);
            RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
        });
        let (mut session, _) = admitted.unwrap().result.unwrap().unwrap();
        let quote = session.next_demand(&source).unwrap().unwrap();
        let denied_grant = RetainedCloneGrant { maximum_copy_bytes: quote.retained.copy_bytes - 1, ..grant };
        let mut effects = wallet(); let mut denied = None;
        effects.run(denied_grant, quote.minimum_work, |effect| {
            let turn = session.advance(&source, &mut control, effect);
            let work = turn.work; denied = Some(turn);
            RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
        });
        let denied = denied.unwrap();
        assert!(matches!(denied.result.unwrap(), semio_framework_pack_json::JsonPaidSessionStep::Yielded));
        assert_eq!(denied.work, 0);
        assert_eq!(session.phase(), "window");
        assert_eq!(source.reads.get(), 0);
        let mut faulted = false;
        for _ in 0..10000 {
            let reads = source.reads.get();
            let quote = session.next_demand(&source).unwrap().unwrap();
            assert_eq!(source.reads.get(), reads);
            assert!(quote.minimum_work <= 4096);
            assert!(semio_framework_value::retained_clone::retained_clone_grant_admits(grant, quote.retained));
            let mut effects = wallet(); let mut advanced = None;
            effects.run(grant, 4096, |effect| {
                let turn = session.advance(&source, &mut control, effect);
                let work = turn.work; advanced = Some(turn);
                RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
            });
            let turn = advanced.unwrap();
            assert!(turn.work <= 4096);
            match turn.result.unwrap() {
                semio_framework_pack_json::JsonPaidSessionStep::Fault(progress) => { assert!(progress.fits(grant)); faulted = true; break; }
                semio_framework_pack_json::JsonPaidSessionStep::Progress(progress) => assert!(progress.fits(grant)),
                _ => panic!("invalid fixture must reach its diagnostic"),
            }
        }
        assert!(faulted);
        match (case["error"].as_str().unwrap(), session.fault().unwrap()) {
            ("duplicate", semio_framework_pack_json::JsonError::DuplicateMember { name, .. }) => assert_eq!(name, "x"),
            ("unicode", semio_framework_pack_json::JsonError::InvalidUnicodeEscape(_)) => {}
            ("eof", semio_framework_pack_json::JsonError::UnexpectedEof) => {}
            _ => panic!("unexpected retained diagnostic"),
        }
        let (demand, work) = session.handoff_demand().unwrap();
        assert_eq!(work, 1);
        assert!(semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand));
        let denied_grant = RetainedCloneGrant { maximum_items: 0, ..grant };
        let mut effects = wallet(); let mut denied = None;
        effects.run(denied_grant, 1, |effect| {
            let turn = session.take_fault(&mut control, effect);
            let work = turn.work; denied = Some(turn);
            RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
        });
        assert!(denied.unwrap().result.unwrap().is_none());
        assert!(session.fault().is_some());
        let mut effects = wallet(); let mut handed = None;
        effects.run(grant, 1, |effect| {
            let turn = session.take_fault(&mut control, effect);
            let work = turn.work; handed = Some(turn);
            RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
        });
        let (error, progress) = handed.unwrap().result.unwrap().unwrap();
        assert!(progress.fits(grant));
        assert!(session.fault().is_none());
        close_paid_test_owner(error, grant);
        close_paid_test_owner(session, grant);
    }
}

#[test]
fn segmented_strings_escapes_and_object_termination_quote_exact_work() {
    let laws: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/cases.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 };
    let wallet = || semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::BankWallet::from_profile(&serde_json::json!({"items":1u64<<30,"copyBytes":1u64<<40,"capacityBytes":1u64<<40,"releaseBytes":1u64<<40,"depth":1u64<<20,"fuel":1u64<<60})));
    for case in laws["cases"].as_array().unwrap().iter().filter(|case| matches!(case["name"].as_str(), Some("segmented-escaped-object" | "segmented-long-object"))) {
        let text = case["json"].as_str().unwrap();
        let oracle: serde_json::Value = serde_json::from_str(text).unwrap();
        let source = Pages { bytes: text.as_bytes(), width: 3, lookup: 5, reads: Cell::new(0), quotes: Cell::new(0) };
        let mut accepted = |_| true; let mut control = NativeDecodeControl::new_retained(&mut accepted);
        let mut effects = wallet(); let mut admitted = None;
        effects.run(grant, 4096, |effect| {
            let turn = semio_framework_pack_json::JsonPaidGrammarReceiver::<semio_framework_pack_json::Value>::admit(&source, JsonMemberPolicy::Reject, semio_framework_pack_json::JsonReadLimits { maximum_bytes: 1 << 20, maximum_allocation_bytes: 1 << 20, maximum_depth: 64, maximum_items: 1 << 20 }, &mut control, effect);
            let work = turn.work; admitted = Some(turn);
            RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
        });
        let (receiver, _) = admitted.unwrap().result.unwrap().unwrap();
        let mut receiver = Some(receiver); let mut effects = wallet(); let mut admitted = None;
        effects.run(grant, 4096, |effect| {
            let turn = semio_framework_pack_json::JsonPaidGrammarSession::admit(&mut receiver, &mut control, effect);
            let work = turn.work; admitted = Some(turn);
            RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
        });
        let (mut session, _) = admitted.unwrap().result.unwrap().unwrap();
        let mut ready = false;
        for _ in 0..30000 {
            let before = source.reads.get();
            let quote = session.next_demand(&source).unwrap();
            assert_eq!(source.reads.get(), before, "work quote must not fetch source bytes");
            let Some(quote) = quote else { assert_eq!(session.phase(), "ready"); ready = true; break; };
            let exact = quote.exact_work.expect("nonnumeric grammar must quote exact work");
            assert_eq!(quote.minimum_work, exact + 1);
            let mut effects = wallet(); let mut advanced = None;
            effects.run(grant, quote.minimum_work, |effect| {
                let turn = session.advance(&source, &mut control, effect);
                let work = turn.work; advanced = Some(turn);
                RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
            });
            let turn = advanced.unwrap();
            assert_eq!(turn.work, u128::from(exact));
            match turn.result.unwrap() {
                semio_framework_pack_json::JsonPaidSessionStep::Progress(progress) => assert!(progress.fits(grant)),
                _ => panic!("exact funded nonnumeric turn did not advance"),
            }
        }
        assert!(ready);
        let mut effects = wallet(); let mut taken = None;
        effects.run(grant, 1, |effect| {
            let turn = session.take_output(&mut control, effect);
            let work = turn.work; taken = Some(turn);
            RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work })
        });
        let (value, progress) = taken.unwrap().result.unwrap().unwrap();
        assert!(progress.fits(grant));
        assert_eq!(serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_string(&value)).unwrap(), oracle);
        close_paid_test_owner(session, grant);
    }
}

#[test]
fn candidate_lookup_pays_original_paged_source_before_observation() {
    use semio_framework_pack_json_member_index::{paid_candidate_demand, paid_candidate_lookup, Candidates};
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/candidate.json")).unwrap();
    let mut list = Candidates::<String>::with_page_items(law["pageItems"].as_u64().unwrap() as usize);
    for value in law["values"].as_array().unwrap() { list.try_push(value.as_str().unwrap().to_owned()).unwrap(); }
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
    let wallet = || semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::BankWallet::from_profile(&serde_json::json!({"items":1u64<<30,"copyBytes":1u64<<40,"capacityBytes":1u64<<40,"releaseBytes":1u64<<40,"depth":1u64<<20,"fuel":1u64<<60})));
    for index in law["indices"].as_array().unwrap() {
        let index = index.as_u64().unwrap() as usize;
        let (demand, work) = paid_candidate_demand(&list, index).unwrap();
        assert_eq!(work, list.get_source_work_demand(index).unwrap());
        assert!(semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand));
        let independent = list.get_source_step(index, work).result.unwrap().unwrap();
        assert_eq!(independent, law["values"][index].as_str().unwrap());
        for (offered, allowed) in [(work - 1, true), (work, false), (work, true)] {
            let mut callback = |_| allowed; let mut control = NativeDecodeControl::new_retained(&mut callback);
            let mut effects = wallet(); let mut outcome = None;
            effects.run(grant, offered, |effect| {
                let turn = paid_candidate_lookup(&list, index, &mut control, effect);
                let actual = turn.work; outcome = Some(turn);
                RetainedWorkPoll::<(), ValueError>::Complete(RetainedWorkOutcome { result: Ok(()), work: actual })
            });
            let turn = outcome.unwrap();
            if !allowed { assert!(turn.result.is_err()); assert_eq!(turn.work, 0); }
            else if offered < work { assert!(turn.result.unwrap().is_none()); assert_eq!(turn.work, 0); }
            else { assert_eq!(turn.work, u128::from(work)); assert_eq!(turn.result.unwrap().unwrap(), independent); }
        }
    }
}
