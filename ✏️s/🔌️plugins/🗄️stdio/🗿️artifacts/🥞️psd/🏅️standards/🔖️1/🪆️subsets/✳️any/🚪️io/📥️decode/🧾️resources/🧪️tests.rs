//! 🧪️ Neutral borrowed resource record law.
use super::*;

fn hex(data: &[u8]) -> String { data.iter().map(|b| format!("{b:02x}")).collect() }

fn resource_document(version: u16, bytes: &[u8]) -> Vec<u8> {
    let mut document = b"8BPS".to_vec();
    document.extend_from_slice(&version.to_be_bytes());
    document.extend_from_slice(&[0; 6]);
    document.extend_from_slice(&3_u16.to_be_bytes());
    document.extend_from_slice(&1_u32.to_be_bytes());
    document.extend_from_slice(&1_u32.to_be_bytes());
    document.extend_from_slice(&8_u16.to_be_bytes());
    document.extend_from_slice(&3_u16.to_be_bytes());
    document.extend_from_slice(&0_u32.to_be_bytes());
    document.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
    document.extend_from_slice(bytes);
    if version == 1 { document.extend_from_slice(&0_u32.to_be_bytes()) } else { document.extend_from_slice(&0_u64.to_be_bytes()) }
    document.extend_from_slice(&0_u16.to_be_bytes());
    document.extend_from_slice(&[11, 22, 33]);
    document
}

#[test]
fn resource_cursor_and_decoder_follow_neutral_records() {
    for line in include_str!("../../🧪️tests/🧫️fixtures/resource-records.txt").lines() {
        let f: Vec<_> = line.split('|').collect();
        let bytes: Vec<_> = f[2].as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect();
        let maximum: usize = f[3].parse().unwrap();
        let mut cursor = PsdResourceCursor::new(&bytes, maximum); let mut found = Vec::new();
        let status = loop { match cursor.next_record() {
            Ok(Some(record)) => {
                for slice in [record.name, record.data] { let base = bytes.as_ptr() as usize; let at = slice.as_ptr() as usize; assert!(at >= base && at + slice.len() <= base + bytes.len()); }
                found.push(format!("{}:{}:{}", record.id, hex(record.name), hex(record.data)));
            },
            Ok(None) => break "ok",
            Err(PsdError::Limit { .. }) => break "limit",
            Err(PsdError::Truncated(_)) => break "truncated",
            Err(e) => panic!("{}: {e:?}", f[0]),
        }};
        assert_eq!(status, f[4], "{}", f[0]);
        assert_eq!(if found.is_empty() { "-".to_owned() } else { found.join(",") }, f[5], "{}", f[0]);
        let version: u16 = f[1].parse().unwrap();
        let document = resource_document(version, &bytes);
        let mut limits = super::super::PsdLimits::default(); limits.maximum_blocks = maximum;
        let result = super::super::PsdDecoder::new(&document, limits);
        if status == "ok" {
            let mut decoder = result.unwrap(); while !decoder.step(1024).unwrap().done {}
            let (decoded, _) = decoder.finish().unwrap();
            let got: Vec<_> = decoded.resources.iter().map(|r| format!("{}:{}:{}", r.id, hex(&r.name), hex(&r.data))).collect();
            assert_eq!(got, found, "{}", f[0]);
        } else { assert!(result.is_err(), "{}", f[0]); }
    }
}

#[test]
fn malformed_resource_precedes_a_missing_layer_section() {
    for line in include_str!("../../🧪️tests/🧫️fixtures/resource-records.txt").lines() {
        let fields: Vec<_> = line.split('|').collect();
        if fields[4] != "truncated" && fields[4] != "limit" { continue }
        let bytes: Vec<_> = fields[2].as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect();
        let maximum: usize = fields[3].parse().unwrap();
        let mut cursor = PsdResourceCursor::new(&bytes, maximum);
        let expected = loop { match cursor.next_record() { Ok(Some(_)) => {}, Ok(None) => panic!("expected malformed resource"), Err(error) => break error } };
        let mut document = b"8BPS".to_vec(); document.extend_from_slice(&1_u16.to_be_bytes()); document.extend_from_slice(&[0; 6]); document.extend_from_slice(&3_u16.to_be_bytes());
        document.extend_from_slice(&1_u32.to_be_bytes()); document.extend_from_slice(&1_u32.to_be_bytes()); document.extend_from_slice(&8_u16.to_be_bytes()); document.extend_from_slice(&3_u16.to_be_bytes());
        document.extend_from_slice(&0_u32.to_be_bytes()); document.extend_from_slice(&(bytes.len() as u32).to_be_bytes()); document.extend_from_slice(&bytes);
        let mut limits = super::super::PsdLimits::default(); limits.maximum_blocks = maximum;
        let actual = match super::super::PsdDecoder::new(&document, limits) { Ok(_) => panic!("missing layer section accepted"), Err(error) => error };
        assert_eq!(actual, expected, "{}", fields[0]);
        let batch = match super::super::decode_psd(&document, limits, &mut |_| true) { Ok(_) => panic!("missing layer section accepted"), Err(error) => error };
        assert_eq!(batch, expected, "{}", fields[0]);
    }
}

#[test]
fn borrowed_plan_matches_neutral_records_and_reopens_exact_source() {
    for line in include_str!("../../🧪️tests/🧫️fixtures/resource-records.txt").lines() {
        let fields: Vec<_> = line.split('|').collect();
        let bytes: Vec<_> = fields[2].as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect();
        let maximum: usize = fields[3].parse().unwrap();
        let plan = PsdResourcePlan::new(&bytes, maximum);
        if fields[4] != "ok" { assert!(plan.is_err(), "{}", fields[0]); continue }
        let plan = plan.unwrap();
        let rows: Vec<_> = if fields[5] == "-" { Vec::new() } else { fields[5].split(',').collect() };
        let mut names = 0; let mut data = 0;
        for row in &rows { let columns: Vec<_> = row.split(':').collect(); names += columns[1].len() / 2; data += columns[2].len() / 2; }
        assert_eq!((plan.record_count(), plan.name_bytes(), plan.data_bytes()), (rows.len(), names, data), "{}", fields[0]);
        let mut cursor = plan.records(); let mut seen = 0;
        while let Some(record) = cursor.next_record().unwrap() {
            for slice in [record.name, record.data] { assert!(slice.as_ptr() as usize >= bytes.as_ptr() as usize && slice.as_ptr() as usize + slice.len() <= bytes.as_ptr() as usize + bytes.len()); }
            seen += 1;
        }
        assert_eq!(seen, rows.len());
    }
}

#[test]
fn resource_planner_turns_follow_neutral_fixture_and_preserve_errors() {
    let records = include_str!("../../🧪️tests/🧫️fixtures/resource-records.txt");
    for row in include_str!("../../🧪️tests/🧫️fixtures/resource-plan-turns.csv").lines().skip(1) {
        let fields: Vec<_> = row.split(',').collect();
        let record: Vec<_> = records.lines().find(|line| line.split('|').next() == Some(fields[0])).unwrap().split('|').collect();
        let bytes: Vec<_> = record[2].as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect();
        let maximum = record[3].parse().unwrap();
        let mut planner = PsdResourcePlanner::new(&bytes, maximum);
        let before = planner.advance(0); assert_eq!(before.work, 0); assert!(before.result.is_ok());
        let mut work = Vec::new(); let status = loop {
            let turn = planner.advance(fields[1].parse().unwrap());
            work.push(turn.work.to_string());
            match turn.result { Err(PsdError::Limit { .. }) => break "limit", Err(PsdError::Truncated(_)) => break "truncated", Err(error) => panic!("{error:?}"), Ok(()) if turn.done => break "ok", Ok(()) => {} }
        };
        assert_eq!(work.join(":"), fields[2], "{}", fields[0]);
        assert_eq!(status, fields[3], "{}", fields[0]);
        if status == "ok" {
            let plan = planner.into_plan().unwrap();
            let direct = PsdResourcePlan::new(&bytes, maximum).unwrap();
            assert_eq!((plan.record_count(), plan.name_bytes(), plan.data_bytes()), (direct.record_count(), direct.name_bytes(), direct.data_bytes()));
        } else {
            let repeated = planner.advance(1);
            assert_eq!(repeated.work, 0);
            assert!(matches!((&repeated.result, status), (Err(PsdError::Limit { .. }), "limit") | (Err(PsdError::Truncated(_)), "truncated")));
            assert!(planner.into_plan().is_err());
        }
        let mut cancelled = PsdResourcePlanner::new(&bytes, maximum); cancelled.cancel();
        assert_eq!(cancelled.advance(0).result, Err(PsdError::Cancelled));
        assert!(matches!(cancelled.into_plan(), Err(PsdError::Cancelled)));
    }
}

#[test]
fn decoder_consumes_only_the_original_completed_resource_plan() {
    let resource = [0x38,0x42,0x49,0x4d,0x03,0xed,0x03,0x61,0x62,0x63,0,0,0,3,1,2,3,0];
    let document = resource_document(1, &resource);
    let other = document.clone();
    let limits = super::super::PsdLimits::default();
    fn plan_for(bytes: &[u8], limits: super::super::PsdLimits) -> PsdResourcePlan<'_> {
        let mut admission = super::super::PsdAdmission::new(bytes, limits).unwrap();
        admission.next_section().unwrap();
        let Some(super::super::PsdSection::Resources(resources)) = admission.next_section().unwrap() else { panic!("resource section") };
        PsdResourcePlan::new(resources, limits.maximum_blocks).unwrap()
    }
    let plan = plan_for(&document, limits);
    let mut decoder = super::super::PsdDecoder::with_resource_plan(&document, limits, Some(plan)).unwrap();
    while !decoder.step(4).unwrap().done {}
    assert_eq!(decoder.finish().unwrap().0.resources[0].data, [1,2,3]);
    let mismatch = super::super::PsdDecoder::with_resource_plan(&other, limits, Some(plan_for(&document, limits)));
    assert!(matches!(mismatch, Err(PsdError::Malformed("the resource plan source"))));
    let mismatch = super::super::PsdDecoder::with_resource_plan(&document, super::super::PsdLimits { maximum_blocks: limits.maximum_blocks + 1, ..limits }, Some(plan_for(&document, limits)));
    assert!(matches!(mismatch, Err(PsdError::Malformed("the resource plan source"))));
}

#[test]
fn batch_decode_can_cancel_during_resource_planning() {
    let resource = [0x38,0x42,0x49,0x4d,0x03,0xed,0,0,0,0,0,0];
    let document = resource_document(1, &resource.repeat(70));
    let mut calls = 0;
    let outcome = super::super::decode_psd(&document, Default::default(), &mut |_| { calls += 1; false });
    assert!(matches!(outcome, Err(PsdError::Cancelled))); assert_eq!(calls, 1);
}

#[test]
fn resource_records_publish_only_after_their_bounded_copy_turns() {
    for line in include_str!("../../🧪️tests/🧫️fixtures/resource-records.txt").lines() {
        let fields: Vec<_> = line.split('|').collect();
        if fields[4] != "ok" || fields[5] == "-" { continue }
        let bytes: Vec<_> = fields[2].as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect();
        let document = resource_document(fields[1].parse().unwrap(), &bytes);
        let record_bytes: Vec<_> = fields[5].split(',').map(|row| row.split(':').skip(1).map(|hex| hex.len() / 2).sum::<usize>()).collect();
        let total = 3 + record_bytes.iter().map(|bytes| 1 + *bytes as u64).sum::<u64>();
        let limits = super::super::PsdLimits { maximum_decoded_bytes: total, ..Default::default() };
        let too_small = super::super::PsdLimits { maximum_decoded_bytes: total - 1, ..limits };
        assert!(matches!(super::super::PsdDecoder::new(&document, too_small), Err(PsdError::Limit { what: "decoded bytes", requested, limit }) if requested == total && limit == total - 1));
        let mut decoder = super::super::PsdDecoder::new(&document, limits).unwrap();
        assert_eq!(decoder.progress().total, total, "{}", fields[0]);
        assert!(decoder.document.resources.is_empty(), "{}", fields[0]);
        let mut completed = 0;
        for (index, resource_bytes) in record_bytes.into_iter().enumerate() {
            for turn in 0..=resource_bytes {
                let progress = decoder.step(1).unwrap();
                completed += 1;
                assert_eq!(progress.completed, completed, "{}", fields[0]);
                assert!(!progress.done, "{}", fields[0]);
                assert_eq!(decoder.document.resources.len(), index + usize::from(turn == resource_bytes), "{}", fields[0]);
            }
        }
        let mut cancelled = super::super::PsdDecoder::new(&document, Default::default()).unwrap();
        cancelled.step(1).unwrap();
        cancelled.cancel();
        assert!(cancelled.document.resources.is_empty(), "{}", fields[0]);
        assert_eq!(cancelled.step(1), Err(PsdError::Cancelled));
        assert!(matches!(cancelled.finish(), Err(PsdError::Cancelled)));
        while !decoder.step(1).unwrap().done {}
        assert_eq!(decoder.progress().completed, total, "{}", fields[0]);
        let (decoded, _) = decoder.finish().unwrap();
        assert_eq!(decoded.composite, vec![vec![11], vec![22], vec![33]]);
    }
}

#[test]
fn next_resource_turn_reports_logical_demand_without_advancing() {
    let source = [0x38,0x42,0x49,0x4d,0x03,0xed,0x03,0x61,0x62,0x63,0,0,0,3,1,2,3,0];
    let plan = PsdResourcePlan::new(&source, 1).unwrap();
    for row in include_str!("🧪️turn-demand.csv").lines().skip(1) {
        let fields: Vec<_> = row.split(',').collect();
        let budget: usize = fields[0].parse().unwrap();
        let output = Vec::new(); let mut reader = ResourceRead::new(&plan);
        let quote = reader.next_demand(&output, budget).unwrap().unwrap();
        assert_eq!((quote.table_entries,quote.name_reserve,quote.data_reserve,quote.copy_bytes,quote.work,quote.publish), (fields[1].parse().unwrap(),fields[2].parse().unwrap(),fields[3].parse().unwrap(),fields[4].parse().unwrap(),fields[5].parse().unwrap(),fields[6] == "true"), "{row}");
        assert_eq!(reader.copy(&mut Vec::new(), budget).unwrap(), quote.work, "{row}");
    }
}

#[test]
fn partial_resource_quotes_only_remaining_copy_without_new_reservations() {
    let source = [0x38,0x42,0x49,0x4d,0x03,0xed,0x03,0x61,0x62,0x63,0,0,0,3,1,2,3,0];
    let plan = PsdResourcePlan::new(&source, 1).unwrap();
    let mut output = Vec::new(); let mut reader = ResourceRead::new(&plan);
    assert_eq!(reader.copy(&mut output, 4).unwrap(), 4);
    let quote = reader.next_demand(&output, 8).unwrap().unwrap();
    assert_eq!((quote.table_entries,quote.name_reserve,quote.data_reserve,quote.copy_bytes,quote.work,quote.publish),(0,0,0,3,3,true));
    assert_eq!(reader.copy(&mut output, 8).unwrap(), 3);
    assert_eq!(reader.next_demand(&output, 8).unwrap(), None);
    assert_eq!(output[0].name, b"abc"); assert_eq!(output[0].data, [1,2,3]);
}

#[test]
fn zero_budget_preserves_resource_frontier_and_cancel_refusal() {
    let source = [0x38,0x42,0x49,0x4d,0x03,0xed,0x03,0x61,0x62,0x63,0,0,0,3,1,2,3,0];
    let mut document = b"8BPS".to_vec(); document.extend_from_slice(&1_u16.to_be_bytes()); document.extend_from_slice(&[0; 6]); document.extend_from_slice(&3_u16.to_be_bytes());
    document.extend_from_slice(&1_u32.to_be_bytes()); document.extend_from_slice(&1_u32.to_be_bytes()); document.extend_from_slice(&8_u16.to_be_bytes()); document.extend_from_slice(&3_u16.to_be_bytes());
    document.extend_from_slice(&0_u32.to_be_bytes()); document.extend_from_slice(&(source.len() as u32).to_be_bytes()); document.extend_from_slice(&source);
    document.extend_from_slice(&0_u32.to_be_bytes()); document.extend_from_slice(&0_u16.to_be_bytes()); document.extend_from_slice(&[11,22,33]);
    let mut decoder = super::super::PsdDecoder::new(&document, Default::default()).unwrap();
    let before = decoder.progress(); let demand = decoder.resource_turn_demand(4).unwrap();
    assert_eq!(decoder.step(0).unwrap(), before); assert_eq!(decoder.resource_turn_demand(4).unwrap(), demand);
    assert_eq!(decoder.step(1).unwrap().completed, before.completed + 1);
    let before = decoder.progress(); let demand = decoder.resource_turn_demand(4).unwrap();
    assert_eq!(decoder.step(0).unwrap(), before); assert_eq!(decoder.resource_turn_demand(4).unwrap(), demand);
    decoder.cancel(); assert_eq!(decoder.step(0).unwrap_err(), PsdError::Cancelled);
}

#[test]
fn owned_source_resumes_resource_offsets_from_neutral_records() {
    for line in include_str!("../../🧪️tests/🧫️fixtures/resource-records.txt").lines() {
        let f: Vec<_> = line.split('|').collect();
        let bytes: Vec<_> = f[2].as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect();
        let mut limits = super::super::PsdLimits::default(); limits.maximum_blocks = f[3].parse().unwrap();
        let mut source = super::super::PsdOwnedAdmission::new(resource_document(f[1].parse().unwrap(), &bytes), limits).unwrap();
        source.advance(1).unwrap(); source.advance(1).unwrap();
        assert_eq!(source.advance_resource(0).unwrap().work, 0);
        let mut found = Vec::new();
        let status = loop { match source.advance_resource(1) {
            Ok(turn) => { if let Some(record) = turn.record { found.push(format!("{}:{}:{}", record.id, hex(&source.bytes()[record.name.start..record.name.end]), hex(&source.bytes()[record.data.start..record.data.end]))); } if turn.done { break "ok" } },
            Err(super::super::PsdSourceFailure { work: 1, error: PsdError::Limit { .. } }) => break "limit", Err(super::super::PsdSourceFailure { work: 1, error: PsdError::Truncated(_) }) => break "truncated", Err(e) => panic!("{e:?}"),
        }};
        assert_eq!(status, f[4], "{}", f[0]);
        assert_eq!(if found.is_empty() { "-".to_owned() } else { found.join(",") }, f[5], "{}", f[0]);
        source.cancel(); assert!(matches!(source.advance_resource(1), Err(super::super::PsdSourceFailure { work: 0, error: PsdError::Cancelled })));
    }
}
