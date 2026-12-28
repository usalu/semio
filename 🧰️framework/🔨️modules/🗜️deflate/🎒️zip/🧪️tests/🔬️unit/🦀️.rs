use super::*;
use std::io::{Cursor, Read, Write};

/// 🧫️ The language-neutral cases (`🧫️fixtures/🎒️zip-archive-cases/🔣️.json`): CRC-32 vectors, archives as named text
/// entries, and hostile mutations with the error each must raise.
#[derive(serde::Deserialize)]
struct Cases {
    crc32: Vec<CrcCase>,
    archives: Vec<ArchiveCase>,
    hostile: Vec<HostileCase>,
}

#[derive(serde::Deserialize)]
struct CrcCase {
    input: String,
    crc: String,
}

#[derive(serde::Deserialize)]
struct ArchiveCase {
    name: String,
    entries: Vec<EntryCase>,
}

#[derive(serde::Deserialize)]
struct EntryCase {
    name: String,
    text: String,
}

#[derive(serde::Deserialize)]
struct HostileCase {
    name: String,
    mutation: String,
    error: String,
}

fn cases() -> Cases {
    serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🎒️zip-archive-cases/🔣️.json")).expect("zip archive cases parse")
}

fn ours(entries: &[EntryCase]) -> Vec<u8> {
    let mut writer = ZipWriter::new();
    for entry in entries {
        writer.add(&entry.name, entry.text.as_bytes()).expect("entry fits");
    }
    writer.finish().expect("archive fits")
}

/// 🧮️ The CRC-32 vectors of the fixture, including the standard check value of `123456789`.
#[test]
fn crc32_matches_the_fixture_vectors() {
    for case in cases().crc32 {
        assert_eq!(format!("{:08x}", crc32(case.input.as_bytes())), case.crc, "crc32({:?})", case.input);
    }
}

/// 🔁️ Every fixture archive written by this module reads back entry for entry, in order, through this module.
#[test]
fn own_archives_round_trip_in_order() {
    for archive in cases().archives {
        let bytes = ours(&archive.entries);
        let parsed = ZipArchive::parse(&bytes).unwrap_or_else(|error| panic!("{}: {error}", archive.name));
        assert_eq!(parsed.entries().iter().map(|entry| entry.name.as_str()).collect::<Vec<_>>(), archive.entries.iter().map(|entry| entry.name.as_str()).collect::<Vec<_>>(), "{}", archive.name);
        for entry in &archive.entries {
            assert_eq!(parsed.read(&entry.name, entry.text.len()).expect("reads"), entry.text.as_bytes(), "{}: {}", archive.name, entry.name);
        }
        assert_eq!(ours(&archive.entries), bytes, "{}: the writer is deterministic", archive.name);
    }
}

/// 🔮️ Oracle, one direction: the third-party `zip` crate reads every archive this module writes.
#[test]
fn the_zip_crate_reads_our_archives() {
    for archive in cases().archives {
        let bytes = ours(&archive.entries);
        let mut oracle = zip::ZipArchive::new(Cursor::new(bytes)).unwrap_or_else(|error| panic!("{}: {error}", archive.name));
        assert_eq!(oracle.len(), archive.entries.len(), "{}", archive.name);
        for entry in &archive.entries {
            let mut read = Vec::new();
            oracle.by_name(&entry.name).expect("oracle finds the entry").read_to_end(&mut read).expect("oracle inflates the entry");
            assert_eq!(read, entry.text.as_bytes(), "{}: {}", archive.name, entry.name);
        }
    }
}

/// 📖️ Oracle, other direction: this module reads what the `zip` crate writes (deflated and stored), so packages
/// published before this module existed keep opening.
#[test]
fn we_read_the_zip_crate_archives() {
    for archive in cases().archives {
        for method in [zip::CompressionMethod::Deflated, zip::CompressionMethod::Stored] {
            let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
            let options = zip::write::SimpleFileOptions::default().compression_method(method);
            for entry in &archive.entries {
                writer.start_file(entry.name.as_str(), options).expect("oracle starts the entry");
                writer.write_all(entry.text.as_bytes()).expect("oracle writes the entry");
            }
            let bytes = writer.finish().expect("oracle finishes").into_inner();
            let parsed = ZipArchive::parse(&bytes).unwrap_or_else(|error| panic!("{} {method:?}: {error}", archive.name));
            for entry in &archive.entries {
                assert_eq!(parsed.read(&entry.name, entry.text.len()).expect("reads the oracle's entry"), entry.text.as_bytes(), "{} {method:?}: {}", archive.name, entry.name);
            }
        }
    }
}

/// 🚧️ Hostile archives raise the fixture's typed error instead of garbage or a panic.
#[test]
fn hostile_archives_raise_their_typed_error() {
    let fixture = cases();
    let base = ours(&fixture.archives[0].entries);
    let central = u32::from_le_bytes(base[base.len() - 6..base.len() - 2].try_into().expect("four bytes")) as usize;
    for case in fixture.hostile {
        let mut bytes = base.clone();
        match case.mutation.as_str() {
            "truncate-to-21" => bytes.truncate(21),
            "zero-last-22" => {
                let at = bytes.len() - 22;
                bytes[at..].fill(0);
            }
            "flip-central-crc" => bytes[central + 16] ^= 0xFF,
            "entry-count-ffff" => {
                let at = bytes.len() - 12;
                bytes[at..at + 2].copy_from_slice(&u16::MAX.to_le_bytes());
            }
            "set-central-encryption-flag" => bytes[central + 8] |= 1,
            other => panic!("unknown mutation {other}"),
        }
        let error = ZipArchive::parse(&bytes).and_then(|parsed| {
            let entries = parsed.entries().to_vec();
            entries.iter().try_for_each(|entry| parsed.read_entry(entry, usize::MAX).map(drop))
        });
        let kind = match error {
            Err(ZipArchiveError::Truncated(_)) => "Truncated",
            Err(ZipArchiveError::Signature(_)) => "Signature",
            Err(ZipArchiveError::Unsupported(_)) => "Unsupported",
            Err(ZipArchiveError::Crc(_)) => "Crc",
            Err(other) => panic!("{}: unexpected {other}", case.name),
            Ok(()) => panic!("{}: accepted", case.name),
        };
        assert_eq!(kind, case.error, "{}", case.name);
    }
}

/// 📏️ An entry larger than the caller's bound is refused before it is inflated.
#[test]
fn an_entry_beyond_the_bound_is_refused() {
    let bytes = ours(&[EntryCase { name: "big".into(), text: "x".repeat(4096) }]);
    assert_eq!(ZipArchive::parse(&bytes).expect("parses").read("big", 4095), Err(ZipArchiveError::TooLarge("big".into())));
}

#[derive(Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct StreamCase { name: String, method: u16, text: String, repeat: usize, compressed: Vec<u8>, raw_len: usize, crc: u32 }
#[derive(serde::Deserialize)]
struct StreamCases { cases: Vec<StreamCase> }

fn stream_archive(case: &StreamCase) -> Vec<u8> {
    let mut body = Vec::new();
    let name = case.name.as_bytes();
    put_u32(&mut body, LOCAL_HEADER);
    for value in [VERSION, FLAG_UTF8, case.method, DOS_TIME, DOS_DATE] { put_u16(&mut body, value); }
    for value in [case.crc, case.compressed.len() as u32, case.raw_len as u32] { put_u32(&mut body, value); }
    put_u16(&mut body, name.len() as u16); put_u16(&mut body, 0); body.extend_from_slice(name); body.extend_from_slice(&case.compressed);
    let central = body.len() as u32;
    put_u32(&mut body, CENTRAL_HEADER);
    for value in [VERSION, VERSION, FLAG_UTF8, case.method, DOS_TIME, DOS_DATE] { put_u16(&mut body, value); }
    for value in [case.crc, case.compressed.len() as u32, case.raw_len as u32] { put_u32(&mut body, value); }
    for value in [name.len() as u16, 0, 0, 0, 0] { put_u16(&mut body, value); }
    put_u32(&mut body, 0); put_u32(&mut body, 0); body.extend_from_slice(name);
    let central_len = body.len() as u32 - central;
    put_u32(&mut body, END_OF_CENTRAL_DIRECTORY);
    for value in [0, 0, 1, 1] { put_u16(&mut body, value); }
    put_u32(&mut body, central_len); put_u32(&mut body, central); put_u16(&mut body, 0);
    body
}

fn close_stream(decoder: &mut ZipEntryDecoder) -> usize {
    let mut released = 0;
    for _ in 0..10 {
        let demand = decoder.next_release_bytes().unwrap_or(0);
        match decoder.close_step(1, demand) {
            crate::RetainedInflateCloseStep::Complete => { assert!(decoder.terminal_is_empty()); return released; }
            crate::RetainedInflateCloseStep::Pending { released_bytes, .. } => released += released_bytes,
        }
    }
    panic!("decoder did not retire");
}

#[test]
fn streamed_entries_match_independent_fixture_and_zip_oracle() {
    let fixture: StreamCases = serde_json::from_str(include_str!("../🧫️fixtures/stream.json")).unwrap();
    for case in fixture.cases {
        let bytes = stream_archive(&case);
        let mut oracle = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap();
        let mut expected = Vec::new(); oracle.by_index(0).unwrap().read_to_end(&mut expected).unwrap();
        assert_eq!(expected, case.text.repeat(case.repeat).as_bytes());
        let archive = ZipArchive::parse(&bytes).unwrap();
        let mut decoder = archive.entry_decoder(&archive.entries()[0], case.raw_len).unwrap();
        if let Some(demand) = decoder.next_allocation_bytes() { assert!(decoder.reserve_history(demand).unwrap().progressed); }
        let range = decoder.data_range(); let mut output = Vec::new(); let mut turns = 0;
        loop {
            turns += 1; assert!(turns < 500_000);
            let start = range.start + decoder.compressed_read();
            let end = (start + 3).min(range.end);
            let mut block = [0u8; 7];
            let budget = crate::InflateRunBudget { actions: 64, copy_bytes: 65536, copy_overhead: 0, work: 128, read_work: 0 };
            let (step, result) = decoder.advance(&bytes[start..end], end == range.end, &mut block, budget, &mut || true);
            result.unwrap(); assert!(step.actions <= budget.actions && step.copy_bytes <= budget.copy_bytes && step.work <= budget.work);
            output.extend_from_slice(&block[..step.written]);
            if step.done { break; }
            assert!(step.actions > 0 || step.read > 0 || step.written > 0, "stalled on {}", case.name);
        }
        assert_eq!(output, expected, "{}", case.name);
        if case.raw_len > 1000 { assert!(turns > 2); }
        close_stream(&mut decoder);
    }
}

#[test]
fn cancellation_releases_retained_history_before_terminal_drop() {
    let fixture: StreamCases = serde_json::from_str(include_str!("../🧫️fixtures/stream.json")).unwrap();
    let case = fixture.cases.iter().find(|case| case.name == "large").unwrap();
    let bytes = stream_archive(case); let archive = ZipArchive::parse(&bytes).unwrap();
    let mut decoder = archive.entry_decoder(&archive.entries()[0], case.raw_len).unwrap();
    let demand = decoder.next_allocation_bytes().unwrap(); let allocated = decoder.reserve_history(demand).unwrap().allocated_bytes;
    let mut output = [0u8; 2]; let budget = crate::InflateRunBudget { actions: 8, copy_bytes: 65536, copy_overhead: 0, work: 16, read_work: 0 };
    let range = decoder.data_range(); let (step, result) = decoder.advance(&bytes[range], true, &mut output, budget, &mut || true); result.unwrap(); assert!(!step.done);
    assert!(matches!(decoder.close_step(0, 0), crate::RetainedInflateCloseStep::Pending { .. }));
    assert_eq!(close_stream(&mut decoder), allocated);
    assert!(decoder.reserve_history(demand).is_err());
}

fn stream_error(case: &StreamCase) -> ZipEntryDecodeError {
    let bytes = stream_archive(case); let archive = ZipArchive::parse(&bytes).unwrap();
    let mut decoder = archive.entry_decoder(&archive.entries()[0], case.raw_len).unwrap();
    if let Some(demand) = decoder.next_allocation_bytes() { decoder.reserve_history(demand).unwrap(); }
    let range = decoder.data_range(); let mut output = [0u8; 31];
    let budget = crate::InflateRunBudget { actions: 64, copy_bytes: 65536, copy_overhead: 0, work: 128, read_work: 0 };
    for _ in 0..100_000 {
        let start = range.start + decoder.compressed_read();
        let (step, result) = decoder.advance(&bytes[start..range.end], true, &mut output, budget, &mut || true);
        if let Err(error) = result { close_stream(&mut decoder); return error; }
        assert!(!step.done, "corrupt entry accepted");
    }
    close_stream(&mut decoder); panic!("corrupt entry stalled")
}

#[test]
fn streamed_entry_refuses_bad_crc_lengths_and_truncation() {
    let fixture: StreamCases = serde_json::from_str(include_str!("../🧫️fixtures/stream.json")).unwrap();
    let original = fixture.cases.iter().find(|case| case.name == "small").unwrap();
    let mut changed = original.clone(); changed.crc ^= 1; assert_eq!(stream_error(&changed), ZipEntryDecodeError::Crc);
    let mut changed = original.clone(); changed.raw_len += 1; assert_eq!(stream_error(&changed), ZipEntryDecodeError::Crc);
    let mut changed = original.clone(); changed.raw_len -= 1; assert_eq!(stream_error(&changed), ZipEntryDecodeError::Inflate(DeflateError::OutputLimitExceeded));
    let mut changed = original.clone(); changed.compressed.truncate(1); assert!(matches!(stream_error(&changed), ZipEntryDecodeError::Inflate(_)));
    let mut stored = fixture.cases.iter().find(|case| case.name == "stored").unwrap().clone(); stored.raw_len += 1; assert_eq!(stream_error(&stored), ZipEntryDecodeError::Crc);
    let bytes = stream_archive(original); let archive = ZipArchive::parse(&bytes).unwrap();
    assert!(matches!(archive.entry_decoder(&archive.entries()[0], original.raw_len - 1), Err(ZipArchiveError::TooLarge(_))));
}

#[test]
fn streamed_entry_obeys_cancel_and_allocation_backpressure() {
    let fixture: StreamCases = serde_json::from_str(include_str!("../🧫️fixtures/stream.json")).unwrap();
    let case = fixture.cases.iter().find(|case| case.name == "large").unwrap(); let bytes = stream_archive(case); let archive = ZipArchive::parse(&bytes).unwrap();
    let mut decoder = archive.entry_decoder(&archive.entries()[0], case.raw_len).unwrap(); let demand = decoder.next_allocation_bytes().unwrap();
    assert!(!decoder.reserve_history(demand - 1).unwrap().progressed);
    let mut output = [0xA5; 8]; let budget = crate::InflateRunBudget { actions: 64, copy_bytes: 65536, copy_overhead: 0, work: 128, read_work: 0 };
    let range = decoder.data_range();
    let (waiting, result) = decoder.advance(&bytes[range.clone()], true, &mut output, budget, &mut || true);
    assert!(result.is_ok()); assert_eq!(waiting, ZipEntryProgress::default()); assert_eq!(decoder.compressed_read(), 0);
    let (step, result) = decoder.advance(&bytes[range.clone()], true, &mut output, budget, &mut || false);
    assert!(result.is_ok()); assert_eq!(step, ZipEntryProgress::default()); assert_eq!(output, [0xA5; 8]); assert_eq!(decoder.compressed_read(), 0);
    assert!(decoder.next_step_budget(true, true, 0, 0).is_none());
    decoder.reserve_history(demand).unwrap();
    let minimum = decoder.next_step_budget(true, true, 0, 0).unwrap();
    let (progress, result) = decoder.advance(&bytes[range.clone()], true, &mut output, minimum, &mut || true);
    assert!(result.is_ok()); assert!(progress.actions > 0); assert!(progress.work <= minimum.work && progress.copy_bytes <= minimum.copy_bytes);
    let start = range.start + decoder.compressed_read();
    let (step, result) = decoder.advance(&bytes[start..range.end], true, &mut output, crate::InflateRunBudget { copy_overhead: usize::MAX, ..budget }, &mut || true);
    assert_eq!(step, ZipEntryProgress::default()); assert_eq!(result, Err(ZipEntryDecodeError::InvalidBudget));
    close_stream(&mut decoder);
}

#[test]
fn streamed_entry_detects_a_missing_source_fragment() {
    let fixture: StreamCases = serde_json::from_str(include_str!("../🧫️fixtures/stream.json")).unwrap();
    let case = fixture.cases.iter().find(|case| case.name == "small").unwrap(); let bytes = stream_archive(case); let archive = ZipArchive::parse(&bytes).unwrap();
    let mut decoder = archive.entry_decoder(&archive.entries()[0], case.raw_len).unwrap();
    if let Some(demand) = decoder.next_allocation_bytes() { decoder.reserve_history(demand).unwrap(); }
    let range = decoder.data_range(); let mut output = [0u8; 8]; let budget = crate::InflateRunBudget { actions: 64, copy_bytes: 65536, copy_overhead: 0, work: 128, read_work: 0 };
    let (step, result) = decoder.advance(&bytes[range.start..range.start + 1], true, &mut output, budget, &mut || true);
    assert_eq!(step, ZipEntryProgress::default()); assert_eq!(result, Err(ZipEntryDecodeError::Truncated));
    close_stream(&mut decoder);
}

#[test]
fn failing_inflate_turn_reports_all_bytes_it_touched() {
    let fixture: StreamCases = serde_json::from_str(include_str!("../🧫️fixtures/stream.json")).unwrap();
    let mut case = fixture.cases.iter().find(|case| case.name == "small").unwrap().clone(); case.compressed.pop(); case.raw_len += 1;
    let bytes = stream_archive(&case); let archive = ZipArchive::parse(&bytes).unwrap();
    let mut decoder = archive.entry_decoder(&archive.entries()[0], case.raw_len).unwrap();
    if let Some(demand) = decoder.next_allocation_bytes() { decoder.reserve_history(demand).unwrap(); }
    let range = decoder.data_range(); let mut output = [0u8; 100]; let budget = crate::InflateRunBudget { actions: 10000, copy_bytes: 10_000_000, copy_overhead: 0, work: 20000, read_work: 0 };
    let (step, result) = decoder.advance(&bytes[range], true, &mut output, budget, &mut || true);
    assert!(matches!(result, Err(ZipEntryDecodeError::Inflate(_)))); assert!(step.written > 0);
    assert_eq!(step.written, decoder.decoded_len()); assert_eq!(&output[..step.written], &case.text.as_bytes()[..step.written]);
    close_stream(&mut decoder);
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct DirectoryFixture { archive: Vec<u8>, names: Vec<String>, total_bytes: usize }

#[test]
fn directory_cursor_enumerates_independent_zip_under_single_byte_grants() {
    let fixture: DirectoryFixture = serde_json::from_str(include_str!("../🧫️fixtures/directory.json")).unwrap();
    let mut oracle = zip::ZipArchive::new(Cursor::new(&fixture.archive)).unwrap();
    let expected: Vec<String> = (0..oracle.len()).map(|index| oracle.by_index(index).unwrap().name().to_string()).collect();
    assert_eq!(expected, fixture.names);
    let mut cursor = ZipDirectoryCursor::new(fixture.archive.len(), 3, fixture.total_bytes).unwrap();
    let mut names = Vec::new(); let mut decoded = Vec::new(); let mut turns = 0;
    loop {
        turns += 1; assert!(turns < 100_000);
        let (step, result) = cursor.advance(&fixture.archive, ZipDirectoryBudget { reads: 1, items: 1, copy_bytes: usize::MAX, work: 1, read_work: 0 }, &mut || true);
        result.unwrap(); assert!(step.reads <= 1 && step.items <= 1 && step.work <= 1);
        if let Some(entry) = step.entry {
            names.push(std::str::from_utf8(&fixture.archive[entry.name_range()]).unwrap().to_string());
            if !entry.is_directory() {
                decoded.push(entry.raw_len());
                let mut decoder = entry.entry_decoder(entry.raw_len()).unwrap().unwrap();
                if let Some(demand) = decoder.next_allocation_bytes() { decoder.reserve_history(demand).unwrap(); }
                let range = entry.data_range().unwrap(); let mut content = Vec::new();
                for _ in 0..10_000 {
                    let start = range.start + decoder.compressed_read(); let mut output = [0u8; 3];
                    let budget = crate::InflateRunBudget { actions: 64, copy_bytes: 65536, copy_overhead: 0, work: 128, read_work: 0 };
                    let (turn, result) = decoder.advance(&fixture.archive[start..range.end], true, &mut output, budget, &mut || true);
                    result.unwrap(); content.extend_from_slice(&output[..turn.written]); if turn.done { break; }
                }
                assert_eq!(content.len(), entry.raw_len());
                let mut independent = Vec::new(); oracle.by_name(names.last().unwrap()).unwrap().read_to_end(&mut independent).unwrap();
                assert_eq!(content, independent); close_stream(&mut decoder);
            }
        }
        if step.done { break; }
    }
    assert!(turns > 10); assert_eq!(names, expected); assert_eq!(decoded, vec![3,4]);
}

#[test]
fn directory_cursor_refuses_limits_before_emitting_an_extra_entry() {
    let fixture: DirectoryFixture = serde_json::from_str(include_str!("../🧫️fixtures/directory.json")).unwrap();
    for (entries, raw, expected) in [(2, 100, ZipDirectoryError::TooManyEntries), (3, 6, ZipDirectoryError::TooLarge)] {
        let mut cursor = ZipDirectoryCursor::new(fixture.archive.len(), entries, raw).unwrap();
        let mut refusal = None;
        for _ in 0..100_000 {
            let (step, result) = cursor.advance(&fixture.archive, ZipDirectoryBudget { reads: 8, items: 8, copy_bytes: usize::MAX, work: 8, read_work: 0 }, &mut || true);
            if let Err(error) = result { refusal = Some(error); break; }
            assert!(!step.done);
        }
        assert_eq!(refusal, Some(expected));
    }
}

#[test]
fn directory_cursor_enforces_large_declared_count_before_scanning_headers() {
    let fixture: DirectoryFixture = serde_json::from_str(include_str!("../🧫️fixtures/directory.json")).unwrap();
    let mut bytes = fixture.archive; let count_at = bytes.len() - 12; bytes[count_at..count_at + 2].copy_from_slice(&60_000u16.to_le_bytes());
    let mut cursor = ZipDirectoryCursor::new(bytes.len(), 4096, usize::MAX).unwrap();
    let (step, result) = cursor.advance(&bytes, ZipDirectoryBudget { reads: 64, items: 64, copy_bytes: usize::MAX, work: 64, read_work: 0 }, &mut || true);
    assert_eq!(result, Err(ZipDirectoryError::TooManyEntries)); assert!(step.entry.is_none()); assert_eq!(step.reads, 22);
}

#[test]
fn directory_cursor_stops_on_cancel_source_change_and_invalid_utf8() {
    let fixture: DirectoryFixture = serde_json::from_str(include_str!("../🧫️fixtures/directory.json")).unwrap();
    let mut cursor = ZipDirectoryCursor::new(fixture.archive.len(), 3, 10).unwrap();
    let budget = ZipDirectoryBudget { reads: 16, items: 16, copy_bytes: usize::MAX, work: 32, read_work: 1 };
    let minimum = cursor.next_step_budget(1).unwrap();
    assert_eq!((minimum.reads, minimum.items, minimum.work), (1, 1, 2));
    let (inert, result) = cursor.advance(&fixture.archive, ZipDirectoryBudget { work: 1, ..minimum }, &mut || true);
    assert!(result.is_ok()); assert_eq!(inert.reads, 0); assert_eq!(inert.work, 0);
    let (step, result) = cursor.advance(&fixture.archive, budget, &mut || false);
    assert!(result.is_ok()); assert_eq!(step.reads, 0); assert_eq!(step.work, 0);
    let (step, result) = cursor.advance(&fixture.archive, budget, &mut || true);
    assert!(result.is_ok()); assert_eq!(step.items, step.reads); assert!(step.copy_bytes <= step.items * (2 + std::mem::size_of::<ZipIndexedEntry>())); assert_eq!(step.work, step.reads * 2); assert!(step.reads > 0);
    let shortened = &fixture.archive[..fixture.archive.len() - 1];
    assert_eq!(cursor.advance(shortened, budget, &mut || true).1, Err(ZipDirectoryError::SourceChanged));
    let mut broken = fixture.archive; let position = broken.windows("folder/α.txt".len()).rposition(|window| window == "folder/α.txt".as_bytes()).unwrap(); broken[position + 7] = 0xff;
    let mut cursor = ZipDirectoryCursor::new(broken.len(), 3, 10).unwrap(); let mut failure = None;
    for _ in 0..100_000 { let (step, result) = cursor.advance(&broken, budget, &mut || true); if let Err(error) = result { failure = Some(error); break; } assert!(!step.done); }
    assert_eq!(failure, Some(ZipDirectoryError::NameNotUtf8));
}

#[test]
fn synchronous_index_refuses_entry_count_before_parsing_headers() {
    let fixture: DirectoryFixture = serde_json::from_str(include_str!("../🧫️fixtures/directory.json")).unwrap();
    let mut broken = fixture.archive; let count_at = broken.len() - 12; broken[count_at..count_at + 2].copy_from_slice(&60_000u16.to_le_bytes());
    assert!(matches!(ZipArchive::parse_with_entry_limit(&broken, 4096), Err(ZipArchiveError::EntryLimit { count: 60_000, maximum: 4096 })));
    assert!(ZipArchive::parse(&broken).is_err());
}

#[test]
fn stored_length_mismatch_is_refused_before_copying() {
    let fixture: StreamCases = serde_json::from_str(include_str!("../🧫️fixtures/stream.json")).unwrap();
    let mut case = fixture.cases.iter().find(|case| case.name == "stored").unwrap().clone(); case.raw_len += 1;
    let bytes = stream_archive(&case); let archive = ZipArchive::parse(&bytes).unwrap();
    assert!(matches!(archive.read_entry(&archive.entries()[0], case.raw_len), Err(ZipArchiveError::Crc(_))));
}

#[test]
fn header_pass_defers_local_validation_until_range_admission() {
    let fixture: DirectoryFixture = serde_json::from_str(include_str!("../🧫️fixtures/directory.json")).unwrap();
    let mut broken = fixture.archive;
    let local = ZipArchive::parse(&broken).unwrap().entries()[1].local_offset as usize; broken[local] ^= 0xff;
    let mut directory = ZipDirectoryCursor::new_headers(broken.len(), 3, 7).unwrap();
    let budget = ZipDirectoryBudget { reads: 4, items: 4, copy_bytes: 4096, work: 4, read_work: 0 };
    let mut count = 0;
    for _ in 0..100_000 {
        let (step, result) = directory.advance(&broken, budget, &mut || true); result.unwrap();
        if let Some(entry) = step.entry {
            count += 1;
            if !entry.is_directory() {
                assert!(matches!(entry.entry_decoder(7), Err(ZipEntryOpenError::Unvalidated)));
                if std::str::from_utf8(&broken[entry.name_range()]).unwrap() == "folder/α.txt" {
                    let mut range = entry.into_range_cursor().unwrap(); let mut failure = None;
                    for _ in 0..1000 {
                        let (turn, result) = range.advance(&broken, budget, &mut || true);
                        if let Err(error) = result { failure = Some(error); break; }
                        assert!(!turn.done);
                    }
                    assert_eq!(failure, Some(ZipDirectoryError::Signature));
                }
            }
        }
        if step.done { break; }
    }
    assert_eq!(count, 3);
    let mut eager = ZipDirectoryCursor::new(broken.len(), 3, 7).unwrap(); let mut refused = None;
    for _ in 0..100_000 {
        let (step, result) = eager.advance(&broken, budget, &mut || true);
        if let Err(error) = result { refused = Some(error); break; }
        if step.done { break; }
    }
    assert_eq!(refused, Some(ZipDirectoryError::Signature));
}

#[test]
fn deflated_zip_history_reservation_uses_original_funding_marker() {
    use semio_framework_value::{effect_fixture, RetainedCloneGrant};
    let fixture: StreamCases = serde_json::from_str(include_str!("../🧫️fixtures/stream.json")).unwrap();
    let case = fixture.cases.iter().find(|case| case.method == METHOD_DEFLATED && case.raw_len > 0).unwrap();
    let bytes = stream_archive(case); let archive = ZipArchive::parse(&bytes).unwrap();
    let mut decoder = archive.entry_decoder(&archive.entries()[0], case.raw_len).unwrap(); let needed = decoder.next_allocation_bytes().unwrap();
    let (demand, work) = decoder.history_funding_demand().unwrap(); assert_eq!(demand.capacity_bytes, needed); assert_eq!(work, 1);
    let mut marker = None; let denied = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: needed - 1, maximum_release_bytes: 0, maximum_depth: demand.depth };
    let turn = effect_fixture::with_effect(denied, 64, &mut marker, |effect| decoder.reserve_history_funded(effect));
    assert_eq!(turn.work, 0); assert_eq!(turn.result.unwrap(), Default::default()); assert_eq!(marker, None);
    let grant = RetainedCloneGrant { maximum_capacity_bytes: needed, ..denied };
    let turn = effect_fixture::with_effect(grant, 64, &mut marker, |effect| decoder.reserve_history_funded(effect));
    let progress = turn.result.unwrap(); assert_eq!(marker, Some(progress.retained_capacity_bytes)); assert_eq!(progress.retained_capacity_bytes, needed);
    let range = decoder.data_range(); let mut output = Vec::new();
    for _ in 0..500_000 {
        let start = range.start + decoder.compressed_read(); let end = (start + 3).min(range.end); let mut block = [0u8; 7];
        let budget = crate::InflateRunBudget { actions: 64, copy_bytes: 65536, copy_overhead: 0, work: 128, read_work: 0 };
        let (step, result) = decoder.advance(&bytes[start..end], end == range.end, &mut block, budget, &mut || true); result.unwrap(); output.extend_from_slice(&block[..step.written]);
        if step.done { break; }
    }
    assert_eq!(output, case.text.repeat(case.repeat).as_bytes());
    let mut oracle = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap(); let mut reference = Vec::new(); oracle.by_index(0).unwrap().read_to_end(&mut reference).unwrap(); assert_eq!(output, reference);
    assert_eq!(close_stream(&mut decoder), needed);
}
