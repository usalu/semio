//! 🧪️ Actual source-owned STEP receiving uses the original wallet and original source offsets.
use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
use super::*;
use semio_framework_value::{NativeDecodeControl, RetainedCloneGrant, ValueRefusalKind};
use semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient;
pub(super) fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 16_000_000, maximum_copy_bytes: 1024 * 1024 * 1024, maximum_capacity_bytes: 128 * 1024 * 1024, maximum_release_bytes: 128 * 1024 * 1024, maximum_depth: 512 }
}
fn input(body: &str) -> String {
    format!("ISO-10303-21;\r\nHEADER;FILE_DESCRIPTION(('x'),'2;1');FILE_NAME('','',(''),(''),'','','');FILE_SCHEMA(('IFC4X3_ADD2'));ENDSEC;DATA;{body}ENDSEC;END-ISO-10303-21;")
}
pub(super) fn retire<T: semio_framework_value::retirement::RetireOwned>(value: T) {
    let mut r = semio_framework_value::retirement::controlled::ControlledRetirement::new(value).ok().unwrap();
    while !r.terminal_is_empty() {
        r.step(grant()).unwrap();
    }
}
#[test]
fn actual_original_step_receiver_preserves_complete_literal_graph() {
    let text = input("#18446744073709551615=(A(\"17\",-9223372036854775808,-0.,'\\PA\\\\S\\!')B(T((#18446744073709551615,$,*))));");
    let source = TxtSnapshot::from_body(&text);
    let mut callback = |_| true;
    let mut recipient = NativeDecodeRetirementRecipient::new();
    let mut native = NativeDecodeControl::new(128 * 1024 * 1024, &mut callback);
    native.install_retirement_recipient(&mut recipient).unwrap();
    let mut owner = semio_os_kernel::NativeSnapshotDecodeOwner::new(&mut native, grant());
    let graph = read(&source, &mut owner).unwrap();
    assert_eq!(graph.entities[0].id, u64::MAX);
    assert_eq!(graph.entities[0].complex.len(), 1);
    assert_eq!(graph.entities[0].args[0], IfcValue::Binary("17".into()));
    assert_eq!(graph.entities[0].args[1], IfcValue::Integer(i64::MIN));
    let IfcValue::Real(real) = graph.entities[0].args[2] else { panic!() };
    assert_eq!(real.to_bits(), (-0.0f64).to_bits());
    assert_eq!(graph.entities[0].args[3], IfcValue::String("¡".into()));
    drop(owner);
    assert!(!native.has_retirement_owner());
    retire((source, graph));
}
#[test]
fn actual_original_step_refusal_keeps_original_utf8_offset() {
    let text = input("#1=A('界');#2=A(#0);");
    let expected = text.find("#0").unwrap();
    let source = TxtSnapshot::from_body(&text);
    let mut callback = |_| true;
    let mut recipient = NativeDecodeRetirementRecipient::new();
    let mut native = NativeDecodeControl::new(128 * 1024 * 1024, &mut callback);
    native.install_retirement_recipient(&mut recipient).unwrap();
    let mut owner = semio_os_kernel::NativeSnapshotDecodeOwner::new(&mut native, grant());
    let error = read(&source, &mut owner).unwrap_err();
    assert_eq!(error.offset, expected);
    assert_eq!(error.cause.kind, ValueRefusalKind::InvalidValue);
    drop(owner);
    while native.has_retirement_owner() {
        native.with_retirement(grant(), |loan| loan.close_retirement_recipient(grant())).unwrap();
    }
    retire(error);
    retire(source);
}
#[test]
fn original_step_denied_axes_do_not_publish_or_replace_authority() {
    for axis in 0..5 {
        let source = TxtSnapshot::from_body(&input("#1=A('text');"));
        let mut callback = |_| true;
        let mut recipient = NativeDecodeRetirementRecipient::new();
        let mut native = NativeDecodeControl::new(128 * 1024 * 1024, &mut callback);
        native.install_retirement_recipient(&mut recipient).unwrap();
        let identity = (native.ledger_identity(), native.retirement_recipient_identity());
        let mut g = grant();
        match axis {
            0 => g.maximum_items = 0,
            1 => g.maximum_copy_bytes = 0,
            2 => g.maximum_capacity_bytes = 0,
            3 => g.maximum_release_bytes = 0,
            _ => g.maximum_depth = 0,
        };
        let mut owner = semio_os_kernel::NativeSnapshotDecodeOwner::new(&mut native, g);
        assert!(read(&source, &mut owner).is_err());
        drop(owner);
        assert_eq!((native.ledger_identity(), native.retirement_recipient_identity()), identity);
        while native.has_retirement_owner() {
            native.with_retirement(grant(), |loan| loan.close_retirement_recipient(grant())).unwrap();
        }
        retire(source);
    }
}

#[test]
fn original_step_reader_consumes_all_owned_lexical_witnesses() {
    let pages: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../📇️registry/🧬️contract/📐️part21/🔤️lexer-and-parse/alphabets/cases.json")).unwrap();
    for row in pages["cases"].as_array().unwrap() {
        let source = TxtSnapshot::from_body(&input(&format!("#1=IFCLABEL('{}');", row["source"].as_str().unwrap())));
        let mut callback = |_| true;
        let mut recipient = NativeDecodeRetirementRecipient::new();
        let mut native = NativeDecodeControl::new(128 * 1024 * 1024, &mut callback);
        native.install_retirement_recipient(&mut recipient).unwrap();
        let mut owner = semio_os_kernel::NativeSnapshotDecodeOwner::new(&mut native, grant());
        let result = read(&source, &mut owner);
        drop(owner);
        if let Some(expected) = row["expected"].as_str() {
            let graph = result.unwrap_or_else(|e| panic!("{}: {e}", row["name"]));
            assert_eq!(graph.entities[0].args[0], IfcValue::String(expected.into()), "{}", row["name"]);
            retire(graph);
        } else {
            let error = result.unwrap_err();
            assert_eq!(error.cause.kind, ValueRefusalKind::InvalidValue);
            retire(error);
            while native.has_retirement_owner() {
                native.with_retirement(grant(), |loan| loan.close_retirement_recipient(grant())).unwrap();
            }
        }
        retire(source);
    }
    let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/control-cases.json")).unwrap();
    for row in cases["lexical"].as_array().unwrap() {
        let source = TxtSnapshot::from_body(&input(row["data"].as_str().unwrap()));
        let mut callback = |_| true;
        let mut recipient = NativeDecodeRetirementRecipient::new();
        let mut native = NativeDecodeControl::new(128 * 1024 * 1024, &mut callback);
        native.install_retirement_recipient(&mut recipient).unwrap();
        let graph = read(&source, &mut semio_os_kernel::NativeSnapshotDecodeOwner::new(&mut native, grant())).unwrap();
        assert_eq!(graph.entities[0].name, row["nameAfter"].as_str().unwrap());
        let expected = if let Some(binary) = row["binary"].as_str() { IfcValue::Binary(binary.into()) } else { IfcValue::String(row["value"].as_str().unwrap().into()) };
        assert_eq!(graph.entities[0].args[0], expected);
        retire((source, graph));
    }
}

#[test]
fn original_step_reader_checks_the_46_pinned_official_sources() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../🧪️fixtures/official");
    let cases: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(root.join("cases.json")).unwrap()).unwrap();
    assert_eq!(cases["cases"].as_array().unwrap().len(), 46);
    for row in cases["cases"].as_array().unwrap() {
        let text = std::fs::read_to_string(root.join(row["file"].as_str().unwrap())).unwrap();
        let source = TxtSnapshot::from_body(&text);
        let mut callback = |_| true;
        let mut recipient = NativeDecodeRetirementRecipient::new();
        let mut native = NativeDecodeControl::new(128 * 1024 * 1024, &mut callback);
        native.install_retirement_recipient(&mut recipient).unwrap();
        let graph = read(&source, &mut semio_os_kernel::NativeSnapshotDecodeOwner::new(&mut native, grant())).unwrap_or_else(|e| panic!("{}: {e}", row["file"]));
        let expected = super::super::parse_ifc4x3_step(&text).unwrap();
        assert_eq!(graph.entities.len(), row["entities"].as_u64().unwrap() as usize, "independent IfcOpenShell entity count: {}", row["file"]);
        assert_eq!(graph, expected, "{}", row["file"]);
        retire((source, graph, expected));
    }
}

#[test]
fn original_step_heap_receipts_and_completed_cancellation_prefixes_share_one_recipient() {
    use semio_framework_value::RetainedCloneProgress;
    use std::cell::Cell;
    let source = TxtSnapshot::from_body(&input(&format!("#1=A('{}',((1.,2.,3.)),#1);", "x".repeat(8192))));
    let peak = Cell::new(0usize);
    let mut callback = |p: semio_framework_value_native_owned::native_decoding::NativeDecodeProgress| {
        peak.set(peak.get().max(p.completed));
        true
    };
    let mut recipient = NativeDecodeRetirementRecipient::new();
    let mut native = NativeDecodeControl::new(128 * 1024 * 1024, &mut callback);
    native.install_retirement_recipient(&mut recipient).unwrap();
    let ((result, progress), heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| {
        let mut owner = semio_os_kernel::NativeSnapshotDecodeOwner::new(&mut native, grant());
        let result = read(&source, &mut owner);
        (result, owner.progress())
    });
    assert_eq!((heap.requested_bytes, heap.released_bytes), (progress.retained_capacity_bytes, progress.released_bytes));
    retire(result.unwrap());
    drop(native);
    for cutoff in [1, peak.get() / 4, peak.get() / 2, peak.get().saturating_sub(1)] {
        let mut callback = |p: semio_framework_value_native_owned::native_decoding::NativeDecodeProgress| p.completed < cutoff;
        let mut recipient = NativeDecodeRetirementRecipient::new();
        let mut native = NativeDecodeControl::new(128 * 1024 * 1024, &mut callback);
        native.install_retirement_recipient(&mut recipient).unwrap();
        let identity = (native.ledger_identity(), native.retirement_recipient_identity());
        let ((result, mut progress), heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| {
            let mut owner = semio_os_kernel::NativeSnapshotDecodeOwner::new(&mut native, grant());
            let result = read(&source, &mut owner);
            (result, owner.progress())
        });
        assert_eq!(result.as_ref().unwrap_err().cause.kind, ValueRefusalKind::Canceled);
        assert_eq!((heap.requested_bytes, heap.released_bytes), (progress.retained_capacity_bytes, progress.released_bytes));
        retire(result.unwrap_err());
        for _ in 0..2_000_000 {
            if !native.has_retirement_owner() {
                break;
            }
            let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| native.with_retirement(grant(), |loan| loan.close_retirement_recipient(grant())).unwrap());
            let receipt = step.progress();
            assert_ne!(receipt, RetainedCloneProgress::default());
            assert_eq!((heap.requested_bytes, heap.released_bytes), (receipt.retained_capacity_bytes, receipt.released_bytes));
            progress = progress.checked_add(receipt).unwrap();
        }
        assert!(!native.has_retirement_owner());
        assert_eq!((native.ledger_identity(), native.retirement_recipient_identity()), identity);
        assert_eq!(progress.retained_capacity_bytes, progress.released_bytes);
    }
    retire(source);
}

#[test]
fn oversized_numbers_stop_at_the_admission_boundary() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/numeric-limits.json")).unwrap();
    for case in cases["cases"].as_array().unwrap() {
        let prefix = case["prefix"].as_str().unwrap();
        let suffix = case["suffix"].as_str().unwrap();
        let count = case["digits"].as_u64().unwrap() as usize;
        let maximum = cases["maxNumberBytes"].as_u64().unwrap() as usize;
        let text = input(&format!("#1=A({prefix}{}{suffix});", "0".repeat(count)));
        let start = text.find("#1=A(").unwrap() + "#1=A(".len();
        let source = TxtSnapshot::from_body(&text);
        let mut callback = |_| true;
        let mut recipient = NativeDecodeRetirementRecipient::new();
        let mut native = NativeDecodeControl::new(128 * 1024 * 1024, &mut callback);
        native.install_retirement_recipient(&mut recipient).unwrap();
        let error = read(&source, &mut semio_os_kernel::NativeSnapshotDecodeOwner::new(&mut native, grant())).unwrap_err();
        assert_eq!(error.cause.kind, ValueRefusalKind::WorkLimit);
        assert!(error.offset <= start + maximum, "oversized number scanned beyond its admission boundary: {}", error.offset - start);
        while native.has_retirement_owner() { native.with_retirement(grant(), |loan| loan.close_retirement_recipient(grant())).unwrap(); }
        retire((source, error));
    }
}

#[test]
fn source_extent_resumes_at_line_boundaries_without_repeating_paid_work() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/extent-cases.json")).unwrap();
    for row in vectors["cases"].as_array().unwrap() {
        let text = row["text"].as_str().unwrap();
        let source = TxtSnapshot::from_body(text);
        for budget in 1..=4 {
            let mut cursor = SourceExtent::default();
            let mut paid = 0usize;
            while !cursor.complete(&source) {
                let before = cursor.line;
                cursor.advance(&source, budget, MAX_SOURCE_BYTES, &mut || { paid += 1; Ok(()) }).unwrap();
                assert!(cursor.line - before <= budget);
            }
            assert_eq!(cursor.extent, row["bytes"].as_u64().unwrap() as usize);
            assert_eq!(cursor.extent, text.len());
            assert_eq!(paid, source.lines.len());
        }
        if !source.lines.is_empty() {
            let mut cursor = SourceExtent::default();
            let error = cursor.advance(&source, 1, MAX_SOURCE_BYTES, &mut || Err(invalid("refused"))).unwrap_err();
            assert_eq!(error.kind, ValueRefusalKind::InvalidValue);
            assert_eq!((cursor.line, cursor.extent), (0, 0));
        }
    }
}

#[test]
fn source_extent_does_not_consume_a_refused_or_unfunded_line() {
    let source = TxtSnapshot::from_body("a\nb");
    let mut cursor = SourceExtent::default();
    let mut paid = 0;
    cursor.advance(&source, 0, MAX_SOURCE_BYTES, &mut || { paid += 1; Ok(()) }).unwrap();
    assert_eq!((cursor.line, cursor.extent, paid), (0, 0, 0));
    cursor.advance(&source, 1, 2, &mut || { paid += 1; Ok(()) }).unwrap();
    let error = cursor.advance(&source, 1, 2, &mut || { paid += 1; Ok(()) }).unwrap_err();
    assert_eq!(error.kind, ValueRefusalKind::WorkLimit);
    assert_eq!((cursor.line, cursor.extent, paid), (1, 2, 2));
}

#[test]
fn paid_digit_scan_resumes_at_each_physical_byte() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/digit-cursor-cases.json")).unwrap();
    for row in vectors["cases"].as_array().unwrap() {
        let source = TxtSnapshot::from_body(row["source"].as_str().unwrap());
        for maximum in 1..=4 {
            let mut callback = |_| true;
            let mut recipient = NativeDecodeRetirementRecipient::new();
            let mut native = NativeDecodeControl::new(1024 * 1024, &mut callback);
            native.install_retirement_recipient(&mut recipient).unwrap();
            native.begin_stage(0).unwrap();
            let offset = std::cell::Cell::new(0);
            let mut lexer = lex::Lexer::default();
            let mut token = lex::Token::default();
            let mut digits = lex::DigitCursor::default();
            for axis in 0..3 {
                let mut g = grant();
                match axis { 0 => g.maximum_items = 0, 1 => g.maximum_copy_bytes = 0, _ => g.maximum_depth = 0 };
                let mut body = NativeSnapshotBodyWallet::new(g);
                let mut port = Port { native: &mut native, body: &mut body, offset: &offset };
                digits.advance(&mut lexer, &source, &mut token, &mut port, 64).unwrap();
                assert_eq!((lexer.position.offset, digits.count()), (0, 0));
                assert!(!digits.complete());
            }
            while !digits.complete() {
                let mut g = grant();
                g.maximum_items = maximum;
                g.maximum_copy_bytes = maximum;
                let mut body = NativeSnapshotBodyWallet::new(g);
                let before = lexer.position.offset;
                {
                    let mut port = Port { native: &mut native, body: &mut body, offset: &offset };
                    digits.advance(&mut lexer, &source, &mut token, &mut port, 64).unwrap();
                }
                let spent = maximum - body.remaining_grant().maximum_copy_bytes;
                assert_eq!(lexer.position.offset - before, spent);
                assert!(spent <= maximum);
            }
            assert_eq!(digits.count(), row["digits"].as_u64().unwrap() as usize);
            assert_eq!(lexer.position.offset, row["offset"].as_u64().unwrap() as usize);
            assert_eq!(token.length, digits.count());
            let end = lexer.position.offset;
            let mut body = NativeSnapshotBodyWallet::new(grant());
            let mut port = Port { native: &mut native, body: &mut body, offset: &offset };
            digits.advance(&mut lexer, &source, &mut token, &mut port, maximum).unwrap();
            assert_eq!(lexer.position.offset, end);
        }
        retire(source);
    }
}

#[test]
fn paid_comment_scan_suspends_at_physical_boundaries() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/comment-cursor-cases.json")).unwrap();
    for row in vectors["cases"].as_array().unwrap() {
        let source = TxtSnapshot::from_body(row["body"].as_str().unwrap());
        for maximum in 1..=4 {
            let mut callback = |_| true;
            let mut recipient = NativeDecodeRetirementRecipient::new();
            let mut native = NativeDecodeControl::new(1024 * 1024, &mut callback);
            native.install_retirement_recipient(&mut recipient).unwrap();
            native.begin_stage(0).unwrap();
            let offset = std::cell::Cell::new(0);
            let mut lexer = lex::Lexer::default();
            let mut cursor = lex::CommentCursor::default();
            if !source.lines.is_empty() {
                for axis in 0..3 {
                    let mut g = grant();
                    match axis { 0 => g.maximum_items = 0, 1 => g.maximum_copy_bytes = 0, _ => g.maximum_depth = 0 };
                    let mut body = NativeSnapshotBodyWallet::new(g);
                    let mut port = Port { native: &mut native, body: &mut body, offset: &offset };
                    cursor.advance(&mut lexer, &source, &mut port, 64).unwrap();
                    assert_eq!(lexer.position.offset, 0);
                    assert!(!cursor.complete());
                }
            }
            let mut refused = false;
            for _ in 0..128 {
                let mut g = grant(); g.maximum_items = maximum; g.maximum_copy_bytes = maximum;
                let mut body = NativeSnapshotBodyWallet::new(g);
                let before = lexer.position.offset;
                let result = { let mut port = Port { native: &mut native, body: &mut body, offset: &offset }; cursor.advance(&mut lexer, &source, &mut port, 64) };
                let spent = maximum - body.remaining_grant().maximum_copy_bytes;
                assert_eq!(lexer.position.offset - before, spent);
                assert!(spent <= maximum);
                if let Err(error) = result { assert_eq!(error.kind, ValueRefusalKind::InvalidValue); refused = true; break; }
                if cursor.complete() { break; }
            }
            assert_eq!(refused, row["refused"].as_bool().unwrap());
            assert_eq!(cursor.complete(), !refused);
            assert_eq!(lexer.position.offset, row["offset"].as_u64().unwrap() as usize);
            if cursor.complete() {
                let mut body = NativeSnapshotBodyWallet::new(grant());
                let mut port = Port { native: &mut native, body: &mut body, offset: &offset };
                cursor.advance(&mut lexer, &source, &mut port, 64).unwrap();
                assert_eq!(lexer.position.offset, row["offset"].as_u64().unwrap() as usize);
            }
        }
        retire(source);
    }
}

#[test]
fn paid_lexer_preserves_comment_following_token_offsets() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/comment-cursor-cases.json")).unwrap();
    for row in vectors["cases"].as_array().unwrap() {
        let body = row["body"].as_str().unwrap();
        let refused = row["refused"].as_bool().unwrap();
        let end = row["offset"].as_u64().unwrap() as usize;
        let text = if refused { format!("/*{body}") } else { format!("/*{}#1", &body[..end]) };
        let source = TxtSnapshot::from_body(&text);
        let mut callback = |_| true;
        let mut recipient = NativeDecodeRetirementRecipient::new();
        let mut native = NativeDecodeControl::new(1024 * 1024, &mut callback);
        native.install_retirement_recipient(&mut recipient).unwrap();
        native.begin_stage(0).unwrap();
        let offset = std::cell::Cell::new(0);
        let mut body = NativeSnapshotBodyWallet::new(grant());
        let mut port = Port { native: &mut native, body: &mut body, offset: &offset };
        let mut lexer = lex::Lexer::default();
        match lexer.token(&source, &mut port) {
            Err(error) if refused => assert_eq!(error.kind, ValueRefusalKind::InvalidValue),
            Ok(token) if !refused => { assert_eq!(token.kind, b'R'); assert_eq!(token.id, 1); assert_eq!(token.start.offset, end + 2); },
            _ => panic!("comment acceptance differed from the original vector"),
        }
        retire(source);
    }
}

#[test]
fn paid_comment_before_print_directive_preserves_string_literal() {
    let text = "/*x*\n/\\N\\'a''b'";
    let source = TxtSnapshot::from_body(text);
    let mut callback = |_| true;
    let mut recipient = NativeDecodeRetirementRecipient::new();
    let mut native = NativeDecodeControl::new(1024 * 1024, &mut callback);
    native.install_retirement_recipient(&mut recipient).unwrap();
    native.begin_stage(0).unwrap();
    let offset = std::cell::Cell::new(0);
    let mut body = NativeSnapshotBodyWallet::new(grant());
    let mut port = Port { native: &mut native, body: &mut body, offset: &offset };
    let mut lexer = lex::Lexer::default();
    let token = lexer.token(&source, &mut port).unwrap();
    assert_eq!(token.kind, b'S');
    assert_eq!(token.start.offset, text.find('\'').unwrap());
    let mut decoded = String::new();
    lexer.decode(&source, token, &mut decoded, &mut port).unwrap();
    assert_eq!(decoded, "a'b");
    retire((source, decoded));
}

#[test]
fn paid_lexer_matches_original_utf8_and_txt_sources() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/lexical-source-cases.json")).unwrap();
    for row in vectors["cases"].as_array().unwrap() {
        let text = row["source"].as_str().unwrap();
        let txt = TxtSnapshot::from_body(text);
        let utf8 = lex::OriginalUtf8::new(text);
        let scan = |source: &dyn lex::StepSource| {
            let mut callback = |_| true;
            let mut recipient = NativeDecodeRetirementRecipient::new();
            let mut native = NativeDecodeControl::new(1024 * 1024, &mut callback);
            native.install_retirement_recipient(&mut recipient).unwrap();
            native.begin_stage(0).unwrap();
            let offset = std::cell::Cell::new(0);
            let mut body = NativeSnapshotBodyWallet::new(grant());
            let mut port = Port { native: &mut native, body: &mut body, offset: &offset };
            let token = lex::Lexer::default().token(source, &mut port).unwrap();
            (token.kind, token.start.offset, token.end.offset, token.length, token.id)
        };
        let actual = scan(&txt);
        assert_eq!(actual, scan(&utf8));
        assert_eq!(actual, (row["kind"].as_str().unwrap().as_bytes()[0], row["start"].as_u64().unwrap() as usize, row["end"].as_u64().unwrap() as usize, row["length"].as_u64().unwrap() as usize, row["id"].as_u64().unwrap()));
        retire(txt);
    }
}


#[test]
fn shared_utf8_cursor_matches_std_across_physical_slices() {
    use semio_framework_value::RetainedUtf8BytesCursor;
    let vectors: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/utf8-cursor-cases.json")).unwrap();
    for row in vectors["cases"].as_array().unwrap() {
        let source: Vec<u8> = row["bytes"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
        let expected = row["valid"].as_bool().unwrap();
        assert_eq!(std::str::from_utf8(&source).is_ok(), expected);
        for maximum in 1..=4 {
            let mut cursor = RetainedUtf8BytesCursor::new();
            let mut g = grant(); g.maximum_items = 1; g.maximum_copy_bytes = RetainedUtf8BytesCursor::fixed_copy_bytes() + maximum;
            let mut outcome = None;
            for _ in 0..source.len() + 2 {
                let turn = cursor.advance(&source, g, maximum as u64);
                assert!(turn.work <= maximum.max(1) as u128);
                match turn.result { Ok(step) if step.complete => { outcome = Some(true); break; }, Err(error) => { assert_eq!(error.kind, ValueRefusalKind::InvalidValue); outcome = Some(false); break; }, _ => {} }
            }
            assert_eq!(outcome, Some(expected));
            if expected { assert!(cursor.matches_source(&source)); }
        }
        retire(source);
    }
}

#[test]
fn owned_utf8_source_validates_and_retires_original_bytes() {
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;
    for (input, cancel, malformed) in [(&b"#123;"[..], false, false), (&b"#123;"[..], true, false), (&b"#\xff"[..], false, true)] {
        let original = input.to_vec();
        let pointer = original.as_ptr();
        let mut source = lex::OwnedStepUtf8::new(original);
        let stock = OriginalWorkFixture::stock();
        let mut scope = OriginalWorkFixture::hosted(1 << 44);
        for _ in 0..64 {
            let mut g = stock; g.maximum_copy_bytes = semio_framework_value::RetainedUtf8BytesCursor::fixed_copy_bytes() + 1;
            let turn = source.advance(g, 1);
            assert!(turn.work <= 1);
            match turn.result { Ok(_) => {}, Err(error) if malformed => { assert_eq!(error.kind, ValueRefusalKind::InvalidValue); break; }, Err(error) => panic!("unexpected UTF-8 refusal: {error}") }
            if cancel || source.ready() { break; }
        }
        if cancel || malformed { assert!(!source.ready()); assert!(source.original().is_none()); } else {
            let borrowed = source.original().unwrap();
            assert_eq!(borrowed.pointer(), pointer);
            let mut callback = |_| true;
            let mut recipient = NativeDecodeRetirementRecipient::new();
            let mut native = NativeDecodeControl::new(1024 * 1024, &mut callback);
            native.install_retirement_recipient(&mut recipient).unwrap();
            native.begin_stage(0).unwrap();
            let offset = std::cell::Cell::new(0);
            let mut body = NativeSnapshotBodyWallet::new(grant());
            let mut port = Port { native: &mut native, body: &mut body, offset: &offset };
            let token = lex::Lexer::default().token(&borrowed, &mut port).unwrap();
            assert_eq!((token.kind, token.id, token.start.offset, token.end.offset), (b'R', 123, 0, 4));
        }
        source.begin_close();
        for _ in 0..4096 {
            if source.terminal_is_empty() { break; }
            scope.turn(stock, |cx| {
                let demand = source.close_demand(cx.retained_grant().maximum_copy_bytes)?;
                semio_plugin::__job::close_original_effect_step(cx, demand, |effect| source.close_step(effect))?;
                Ok(())
            }).unwrap();
        }
        assert!(source.terminal_is_empty());
        drop(source); scope.finish();
    }
}

#[test]
fn paid_reader_accepts_validated_original_bytes_without_line_copy() {
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;
    let text = input("#1=A('é',#1);");
    let txt = TxtSnapshot::from_body(&text);
    let mut original = lex::OwnedStepUtf8::new(text.as_bytes().to_vec());
    {
        let mut callback = |_| true;
        let mut native = NativeDecodeControl::new(1024 * 1024, &mut callback);
        let error = read_owned(&original, &mut NativeSnapshotDecodeOwner::new(&mut native, grant())).unwrap_err();
        assert_eq!(error.cause.kind, ValueRefusalKind::InvalidValue);
        retire(error);
    }
    while !original.ready() { original.advance(grant(), 4).result.unwrap(); }
    let mut callback = |_| true;
    let mut recipient = NativeDecodeRetirementRecipient::new();
    let mut native = NativeDecodeControl::new(128 * 1024 * 1024, &mut callback);
    native.install_retirement_recipient(&mut recipient).unwrap();
    let from_bytes = read_owned(&original, &mut NativeSnapshotDecodeOwner::new(&mut native, grant())).unwrap();
    let from_txt = read(&txt, &mut NativeSnapshotDecodeOwner::new(&mut native, grant())).unwrap();
    assert_eq!(from_bytes, from_txt);
    let expected = super::super::parse_ifc4x3_step(&text).unwrap();
    assert_eq!(from_bytes, expected);
    retire((txt, from_bytes));
    retire((from_txt, expected));
    original.begin_close();
    let mut scope = OriginalWorkFixture::hosted(1 << 44);
    let stock = OriginalWorkFixture::stock();
    for _ in 0..4096 {
        if original.terminal_is_empty() { break; }
        scope.turn(stock, |cx| {
            let demand = original.close_demand(cx.retained_grant().maximum_copy_bytes)?;
            semio_plugin::__job::close_original_effect_step(cx, demand, |effect| original.close_step(effect))?;
            Ok(())
        }).unwrap();
    }
    assert!(original.terminal_is_empty());
    drop(original); scope.finish();
}

#[test]
fn paid_reference_scan_retains_id_across_physical_grants() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/reference-cursor-cases.json")).unwrap();
    for row in vectors["cases"].as_array().unwrap() {
        let source = TxtSnapshot::from_body(row["source"].as_str().unwrap());
        for maximum in 1..=4 {
            let mut callback = |_| true;
            let mut recipient = NativeDecodeRetirementRecipient::new();
            let mut native = NativeDecodeControl::new(1024 * 1024, &mut callback);
            native.install_retirement_recipient(&mut recipient).unwrap();
            native.begin_stage(0).unwrap();
            let offset = std::cell::Cell::new(0);
            let mut lexer = lex::Lexer::default();
            let mut token = lex::Token::default();
            let mut cursor = lex::ReferenceCursor::default();
            for axis in 0..3 {
                let mut g = grant();
                match axis { 0 => g.maximum_items = 0, 1 => g.maximum_copy_bytes = 0, _ => g.maximum_depth = 0 }
                let mut body = NativeSnapshotBodyWallet::new(g);
                let mut port = Port { native: &mut native, body: &mut body, offset: &offset };
                cursor.advance(&mut lexer, &source, &mut token, &mut port, 64).unwrap();
                assert_eq!((lexer.position.offset, token.id, cursor.count()), (0, 0, 0));
            }
            let mut refused = false;
            for _ in 0..=row["source"].as_str().unwrap().len() + 1 {
                if cursor.complete() { break; }
                let mut g = grant(); g.maximum_items = maximum; g.maximum_copy_bytes = maximum;
                let mut body = NativeSnapshotBodyWallet::new(g);
                let before = lexer.position.offset;
                let result = { let mut port = Port { native: &mut native, body: &mut body, offset: &offset }; cursor.advance(&mut lexer, &source, &mut token, &mut port, 64) };
                let spent = maximum - body.remaining_grant().maximum_copy_bytes;
                assert_eq!(lexer.position.offset - before, spent);
                assert_eq!(maximum - body.remaining_grant().maximum_items, spent);
                assert!(spent <= maximum);
                if let Err(error) = result { assert_eq!(error.kind, ValueRefusalKind::InvalidValue); refused = true; break; }
            }
            assert_eq!(refused, row["refused"].as_bool().unwrap());
            assert_eq!(cursor.complete(), !refused);
            assert_eq!(lexer.position.offset, row["offset"].as_u64().unwrap() as usize);
            assert_eq!(cursor.count(), row["count"].as_u64().unwrap() as usize);
            assert_eq!(token.id, row["id"].as_str().unwrap().parse::<u64>().unwrap());
            if cursor.complete() {
                let mut body = NativeSnapshotBodyWallet::new(grant());
                let mut port = Port { native: &mut native, body: &mut body, offset: &offset };
                cursor.advance(&mut lexer, &source, &mut token, &mut port, maximum).unwrap();
                assert_eq!(lexer.position.offset, row["offset"].as_u64().unwrap() as usize);
            }
        }
        retire(source);
    }
}

#[test]
fn paid_lexer_preserves_reference_offsets_and_refusals() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/reference-cursor-cases.json")).unwrap();
    for row in vectors["cases"].as_array().unwrap() {
        let source = TxtSnapshot::from_body(&format!("#{}", row["source"].as_str().unwrap()));
        let mut callback = |_| true;
        let mut recipient = NativeDecodeRetirementRecipient::new();
        let mut native = NativeDecodeControl::new(1024 * 1024, &mut callback);
        native.install_retirement_recipient(&mut recipient).unwrap();
        native.begin_stage(0).unwrap();
        let offset = std::cell::Cell::new(0);
        let mut body = NativeSnapshotBodyWallet::new(grant());
        let mut port = Port { native: &mut native, body: &mut body, offset: &offset };
        let mut lexer = lex::Lexer::default();
        let refused = row["refused"].as_bool().unwrap() || row["count"].as_u64().unwrap() == 0;
        match lexer.token(&source, &mut port) {
            Err(error) if refused => assert_eq!(error.kind, ValueRefusalKind::InvalidValue),
            Ok(token) if !refused => {
                assert_eq!((token.kind, token.start.offset, token.end.offset), (b'R', 0, 1 + row["offset"].as_u64().unwrap() as usize));
                assert_eq!(token.id, row["id"].as_str().unwrap().parse::<u64>().unwrap());
            }
            _ => panic!("reference acceptance differed from the vector"),
        }
        retire(source);
    }
}

#[test]
fn paid_census_retains_real_tokens_across_denied_and_granted_turns() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/census-token-cases.json")).unwrap();
    for row in vectors["cases"].as_array().unwrap() {
        let source = TxtSnapshot::from_body(row["source"].as_str().unwrap());
        let mut callback = |_| true;
        let mut recipient = NativeDecodeRetirementRecipient::new();
        let mut native = NativeDecodeControl::new(1024 * 1024, &mut callback);
        native.install_retirement_recipient(&mut recipient).unwrap();
        native.begin_stage(0).unwrap();
        let offset = std::cell::Cell::new(0);
        let mut lexer = lex::Lexer::default();
        let mut census = parse::CensusCounter::default();
        loop {
            let mut lex_wallet = NativeSnapshotBodyWallet::new(grant());
            let token = { let mut port = Port { native: &mut native, body: &mut lex_wallet, offset: &offset }; lexer.token(&source, &mut port).unwrap() };
            if token.kind == 0 { break; }
            let before = census;
            for axis in 0..3 {
                let mut g = grant();
                match axis { 0 => g.maximum_items = 0, 1 => g.maximum_copy_bytes = 0, _ => g.maximum_depth = 0 }
                let mut wallet = NativeSnapshotBodyWallet::new(g);
                let mut port = Port { native: &mut native, body: &mut wallet, offset: &offset };
                assert!(!census.observe(token, &mut port).unwrap());
                assert_eq!(census, before);
            }
            let mut g = grant(); g.maximum_items = 1; g.maximum_copy_bytes = std::mem::size_of::<parse::CensusCounter>();
            let mut wallet = NativeSnapshotBodyWallet::new(g);
            let mut port = Port { native: &mut native, body: &mut wallet, offset: &offset };
            assert!(census.observe(token, &mut port).unwrap());
            assert_eq!(wallet.remaining_grant().maximum_items, 0);
            assert_eq!(wallet.remaining_grant().maximum_copy_bytes, 0);
        }
        assert_eq!(census.entities, row["entities"].as_u64().unwrap() as usize);
        assert_eq!(census.references, row["references"].as_u64().unwrap() as usize);
        assert_eq!(census.lists, row["lists"].as_u64().unwrap() as usize);
        assert_eq!(census.tokens, row["tokens"].as_u64().unwrap() as usize);
        retire(source);
    }
}

#[test]
fn paid_census_refuses_token_limit_without_mutating_the_retained_count() {
    let source = TxtSnapshot::from_body("#1");
    let mut callback = |_| true;
    let mut recipient = NativeDecodeRetirementRecipient::new();
    let mut native = NativeDecodeControl::new(1024, &mut callback);
    native.install_retirement_recipient(&mut recipient).unwrap();
    native.begin_stage(0).unwrap();
    let offset = std::cell::Cell::new(0);
    let mut lexer = lex::Lexer::default();
    let mut lex_wallet = NativeSnapshotBodyWallet::new(grant());
    let token = { let mut port = Port { native: &mut native, body: &mut lex_wallet, offset: &offset }; lexer.token(&source, &mut port).unwrap() };
    let mut census = parse::CensusCounter::default();
    census.tokens = 8_000_000;
    let before = census;
    let mut wallet = NativeSnapshotBodyWallet::new(grant());
    let mut port = Port { native: &mut native, body: &mut wallet, offset: &offset };
    assert_eq!(census.observe(token, &mut port).unwrap_err().kind, ValueRefusalKind::WorkLimit);
    assert_eq!(census, before);
    retire(source);
}

#[test]
fn paid_keyword_scan_resumes_at_original_byte_boundaries() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/keyword-cursor-cases.json")).unwrap();
    for row in vectors["cases"].as_array().unwrap() {
        let source = TxtSnapshot::from_body(row["source"].as_str().unwrap());
        for maximum in 1..=4 {
            let mut callback = |_| true;
            let mut recipient = NativeDecodeRetirementRecipient::new();
            let mut native = NativeDecodeControl::new(1024 * 1024, &mut callback);
            native.install_retirement_recipient(&mut recipient).unwrap();
            native.begin_stage(0).unwrap();
            let offset = std::cell::Cell::new(0);
            let mut lexer = lex::Lexer::default();
            let mut token = lex::Token::default(); token.kind = b'K'; token.name = true;
            let mut cursor = lex::KeywordCursor::default();
            for axis in 0..3 {
                let mut g = grant();
                match axis { 0 => g.maximum_items = 0, 1 => g.maximum_copy_bytes = 0, _ => g.maximum_depth = 0 }
                let mut body = NativeSnapshotBodyWallet::new(g);
                let mut port = Port { native: &mut native, body: &mut body, offset: &offset };
                cursor.advance(&mut lexer, &source, &mut token, &mut port, 64).unwrap();
                assert_eq!((lexer.position.offset, token.length, token.name), (0, 0, true));
            }
            for _ in 0..=row["source"].as_str().unwrap().len() + 1 {
                if cursor.complete() { break; }
                let mut g = grant(); g.maximum_items = maximum; g.maximum_copy_bytes = maximum;
                let mut body = NativeSnapshotBodyWallet::new(g);
                let before = lexer.position.offset;
                { let mut port = Port { native: &mut native, body: &mut body, offset: &offset }; cursor.advance(&mut lexer, &source, &mut token, &mut port, 64).unwrap(); }
                let spent = maximum - body.remaining_grant().maximum_copy_bytes;
                assert_eq!(lexer.position.offset - before, spent);
                assert_eq!(maximum - body.remaining_grant().maximum_items, spent);
                assert!(spent <= maximum);
            }
            assert!(cursor.complete());
            assert_eq!(lexer.position.offset, row["offset"].as_u64().unwrap() as usize);
            assert_eq!(token.length, row["length"].as_u64().unwrap() as usize);
            assert_eq!(token.name, row["name"].as_bool().unwrap());
            if token.length <= 32 { assert!(token.is(row["prefix"].as_str().unwrap())); }
            let end = lexer.position.offset;
            let mut body = NativeSnapshotBodyWallet::new(grant());
            let mut port = Port { native: &mut native, body: &mut body, offset: &offset };
            cursor.advance(&mut lexer, &source, &mut token, &mut port, maximum).unwrap();
            assert_eq!(lexer.position.offset, end);
        }
        retire(source);
    }
}

#[test]
fn paid_keyword_tokens_keep_their_offsets_and_name_status() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/keyword-cursor-cases.json")).unwrap();
    for row in vectors["cases"].as_array().unwrap().iter().filter(|row| row["length"].as_u64().unwrap() > 0) {
        let source = TxtSnapshot::from_body(row["source"].as_str().unwrap());
        let mut callback = |_| true;
        let mut recipient = NativeDecodeRetirementRecipient::new();
        let mut native = NativeDecodeControl::new(1024 * 1024, &mut callback);
        native.install_retirement_recipient(&mut recipient).unwrap();
        native.begin_stage(0).unwrap();
        let offset = std::cell::Cell::new(0);
        let mut body = NativeSnapshotBodyWallet::new(grant());
        let mut port = Port { native: &mut native, body: &mut body, offset: &offset };
        let mut lexer = lex::Lexer::default();
        let token = lexer.token(&source, &mut port).unwrap();
        assert_eq!((token.kind, token.start.offset, token.end.offset), (b'K', 0, row["offset"].as_u64().unwrap() as usize));
        assert_eq!(token.length, row["length"].as_u64().unwrap() as usize);
        assert_eq!(token.name, row["name"].as_bool().unwrap());
        if token.length <= 32 { assert!(token.is(row["prefix"].as_str().unwrap())); }
        retire(source);
    }
}

#[test]
fn paid_enumeration_scan_resumes_at_original_byte_boundaries() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/enum-cursor-cases.json")).unwrap();
    for row in vectors["cases"].as_array().unwrap() {
        let source = TxtSnapshot::from_body(row["source"].as_str().unwrap());
        for maximum in 1..=4 {
            let mut callback = |_| true;
            let mut recipient = NativeDecodeRetirementRecipient::new();
            let mut native = NativeDecodeControl::new(1024 * 1024, &mut callback);
            native.install_retirement_recipient(&mut recipient).unwrap();
            native.begin_stage(0).unwrap();
            let offset = std::cell::Cell::new(0);
            let mut lexer = lex::Lexer::default();
            let mut token = lex::Token::default();
            let mut cursor = lex::EnumerationCursor::default();
            for axis in 0..3 {
                let mut g = grant();
                match axis { 0 => g.maximum_items = 0, 1 => g.maximum_copy_bytes = 0, _ => g.maximum_depth = 0 }
                let mut body = NativeSnapshotBodyWallet::new(g);
                let mut port = Port { native: &mut native, body: &mut body, offset: &offset };
                cursor.advance(&mut lexer, &source, &mut token, &mut port, 64).unwrap();
                assert_eq!((lexer.position.offset, token.length), (0, 0));
            }
            for _ in 0..=row["source"].as_str().unwrap().len() + 1 {
                if cursor.complete() { break; }
                let mut g = grant(); g.maximum_items = maximum; g.maximum_copy_bytes = maximum;
                let mut body = NativeSnapshotBodyWallet::new(g);
                let before = lexer.position.offset;
                { let mut port = Port { native: &mut native, body: &mut body, offset: &offset }; cursor.advance(&mut lexer, &source, &mut token, &mut port, 64).unwrap(); }
                let spent = maximum - body.remaining_grant().maximum_copy_bytes;
                assert_eq!(lexer.position.offset - before, spent);
                assert_eq!(maximum - body.remaining_grant().maximum_items, spent);
                assert!(spent <= maximum);
            }
            assert!(cursor.complete());
            assert_eq!(lexer.position.offset, row["offset"].as_u64().unwrap() as usize);
            assert_eq!(token.length, row["length"].as_u64().unwrap() as usize);
            let end = lexer.position.offset;
            let mut body = NativeSnapshotBodyWallet::new(grant());
            let mut port = Port { native: &mut native, body: &mut body, offset: &offset };
            cursor.advance(&mut lexer, &source, &mut token, &mut port, maximum).unwrap();
            assert_eq!(lexer.position.offset, end);
        }
        retire(source);
    }
}

#[test]
fn paid_enumeration_tokens_keep_grammar_offsets_and_decoded_values() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/enum-cursor-cases.json")).unwrap();
    for row in vectors["cases"].as_array().unwrap() {
        let source = TxtSnapshot::from_body(&format!(".{}", row["source"].as_str().unwrap()));
        let mut callback = |_| true;
        let mut recipient = NativeDecodeRetirementRecipient::new();
        let mut native = NativeDecodeControl::new(1024 * 1024, &mut callback);
        native.install_retirement_recipient(&mut recipient).unwrap();
        native.begin_stage(0).unwrap();
        let offset = std::cell::Cell::new(0);
        let mut body = NativeSnapshotBodyWallet::new(grant());
        let mut port = Port { native: &mut native, body: &mut body, offset: &offset };
        let mut lexer = lex::Lexer::default();
        let mut decoded = String::new();
        match lexer.token(&source, &mut port) {
            Ok(token) if row["valid"].as_bool().unwrap() => {
                assert_eq!((token.kind, token.start.offset, token.end.offset), (b'E', 0, 2 + row["offset"].as_u64().unwrap() as usize));
                lexer.decode(&source, token, &mut decoded, &mut port).unwrap();
                assert_eq!(decoded, row["decoded"].as_str().unwrap());
            }
            Err(error) if !row["valid"].as_bool().unwrap() => assert_eq!(error.kind, ValueRefusalKind::InvalidValue),
            _ => panic!("enumeration acceptance differed from the vector"),
        }
        retire((source, decoded));
    }
}

#[test]
fn plain_step_text_keeps_unicode_at_chunk_boundaries_in_the_real_reader() {
    let repeated = format!("{}🧱{}", "a".repeat(1023), "é".repeat(1040));
    let text = input(&format!("#1=A('{repeated}','the ''STEP'' name','first\tsecond');"));
    let source = TxtSnapshot::from_body(&text);
    let mut callback = |_| true;
    let mut recipient = NativeDecodeRetirementRecipient::new();
    let mut native = NativeDecodeControl::new(128 * 1024 * 1024, &mut callback);
    native.install_retirement_recipient(&mut recipient).unwrap();
    let graph = read(&source, &mut semio_os_kernel::NativeSnapshotDecodeOwner::new(&mut native, grant())).unwrap();
    assert_eq!(graph.entities[0].args, [
        IfcValue::String(repeated),
        IfcValue::String("the 'STEP' name".into()),
        IfcValue::String("firstsecond".into()),
    ]);
    assert!(!native.has_retirement_owner());
    retire((source, graph));
}

#[test]
fn original_entity_lookup_uses_real_source_turns_and_never_accepts_a_stale_snapshot() {
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;
    use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::semantics::{IfcEntityLookup, IfcEntityLookupStep};
    use std::sync::Arc;
    let text = input("#9=A();#42=A();#3=A();");
    let original = Arc::new(super::super::parse_ifc4x3_step(&text).unwrap());
    let replacement = Arc::new(super::super::parse_ifc4x3_step(&text).unwrap());
    let mut duplicated = original.as_ref().clone();
    let target_row = duplicated.entities.iter().position(|entity| entity.id == 42).unwrap();
    duplicated.entities.push(duplicated.entities[target_row].clone());
    let duplicate = Arc::new(duplicated);
    let mut scope = OriginalWorkFixture::hosted(1 << 20);
    let mut foreign = OriginalWorkFixture::hosted(1 << 20);
    let stock = OriginalWorkFixture::stock();
    for (snapshot, id, expected) in [
        (&original, 42, IfcEntityLookupStep::Unique { row: target_row }),
        (&original, 11, IfcEntityLookupStep::Missing),
        (&duplicate, 42, IfcEntityLookupStep::Ambiguous),
    ] {
        let mut lookup = None;
        assert!(scope.turn(stock, |cx| IfcEntityLookup::admit(id, snapshot, &mut lookup, cx)).unwrap());
        let mut lookup = lookup.unwrap();
        assert!(foreign.turn(stock, |cx| lookup.advance(snapshot, cx)).is_err());
        assert!(scope.turn(stock, |cx| lookup.advance(&replacement, cx)).is_err());
        let mut denied = stock;
        denied.maximum_copy_bytes = 0;
        assert_eq!(scope.turn(denied, |cx| lookup.advance(snapshot, cx)).unwrap(), None);
        let mut visited = 0;
        let result = loop {
            let step = scope.turn(stock, |cx| {
                let fuel = cx.fuel_remaining();
                let step = lookup.advance(snapshot, cx)?;
                assert_eq!(fuel - cx.fuel_remaining(), 1);
                Ok(step.unwrap())
            }).unwrap();
            match step {
                IfcEntityLookupStep::Scanning { visited: progress, total } => {
                    visited += 1;
                    assert_eq!((progress, total), (visited, snapshot.entities.len()));
                },
                result => break result,
            }
        };
        assert_eq!(result, expected);
        assert!(lookup.terminal());
    }
    let mut lookup = None;
    assert!(scope.turn(stock, |cx| IfcEntityLookup::admit(42, &original, &mut lookup, cx)).unwrap());
    let mut lookup = lookup.unwrap();
    assert!(scope.turn(stock, |cx| lookup.cancel(cx)).unwrap());
    assert!(lookup.terminal());
    assert!(scope.turn(stock, |cx| lookup.advance(&original, cx)).is_err());
    foreign.finish();
    scope.finish();
    retire((Arc::try_unwrap(original).unwrap(), Arc::try_unwrap(replacement).unwrap()));
    retire(Arc::try_unwrap(duplicate).unwrap());
}

#[test]
fn actual_real_receiver_preserves_binary64_rounding_with_and_without_original_controls() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("native-step-real-cases.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let spelling = row["token"].as_str().unwrap();
        let text = input(&format!("#1=A({spelling});"));
        let source = TxtSnapshot::from_body(&text);
        let mut callback = |_| true;
        let mut recipient = NativeDecodeRetirementRecipient::new();
        let mut native = NativeDecodeControl::new(1_048_576, &mut callback);
        native.install_retirement_recipient(&mut recipient).unwrap();
        let result = read(&source, &mut semio_os_kernel::NativeSnapshotDecodeOwner::new(&mut native, grant()));
        if let Some(expected) = row["bits"].as_str() {
            let graph = result.unwrap();
            let IfcValue::Real(number) = graph.entities[0].args[0] else { panic!("STEP argument must be a real"); };
            assert_eq!(format!("{:016x}", number.to_bits()), expected, "{}", row["id"]);
            retire(graph);
        } else {
            let error = result.unwrap_err();
            assert_eq!(error.offset, text.find(spelling).unwrap());
            assert!(error.cause.message.contains("finite binary64"));
            while native.has_retirement_owner() {
                native.with_retirement(grant(), |loan| loan.close_retirement_recipient(grant())).unwrap();
            }
            retire(error);
        }
        retire(source);
    }
}

#[test]
fn original_step_work_denial_precedes_owned_effects() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/retained-step-atomic-cases.json")).unwrap();
    for row in fixture["turns"].as_array().unwrap() {
        let accepted = row["accepted"].as_bool().unwrap();
        for operation in fixture["operations"].as_array().unwrap() {
            let name = operation["name"].as_str().unwrap();
            let mut allow = |event: semio_framework_value::NativeDecodeProgress| event.completed == 0 || accepted;
            let mut native = NativeDecodeControl::new(1 << 20, &mut allow);
            native.begin_stage(1).unwrap();
            let mut wallet = NativeSnapshotBodyWallet::new(grant());
            let offset = Cell::new(0);
            let mut port = Port { native: &mut native, body: &mut wallet, offset: &offset };
            let mut touched = false;
            let mut vector = Vec::<u8>::new();
            let mut text = if name == "release_text" { String::from("retained") } else { String::new() };
            let result = match name {
                "effect" => port.effect(1, || touched = true),
                "vector" => port.vector(1, &mut vector),
                "text" => port.text(8, &mut text),
                "release_text" => port.release_text(&mut text),
                _ => panic!("unknown STEP fixture operation {name}"),
            };
            assert_eq!(result.is_ok(), accepted, "{name}");
            assert_eq!(wallet.progress().copied_items, row["performedItems"].as_u64().unwrap() as usize);
            match name {
                "effect" => assert_eq!(touched, accepted),
                "vector" => assert_eq!(vector.capacity() > 0, accepted),
                "text" => assert_eq!(text.capacity() > 0, accepted),
                "release_text" => assert_eq!(text.is_empty(), accepted),
                _ => unreachable!(),
            }
            if !accepted {
                assert_eq!(result.unwrap_err().kind, ValueRefusalKind::Canceled);
                assert_eq!(native.owned_bytes(), 0);
            }
            retire((vector, text));
        }
    }
}
