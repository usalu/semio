//! 📦️ Large persisted archive law: the codec accepts exactly up to its ceiling and frames bytes exactly as the language-neutral law does.

use std::{future::Future, pin::pin, task::{Context, Poll, Waker}};
use semio_os_channel::{decode_document_archive_bytes, document_archive_encoded_len, document_archive_encoded_len_for_parent, encode_document_archive_bytes, DocumentArchiveArtifactRef, DocumentArchiveOwnerRef, DocumentArchivePack, OwnedDocumentMemberPackEntry, DOCUMENT_ARCHIVE_MAXIMUM_BYTES, DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS};

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) { return output; }
    }
}

fn splitmix_bytes(seed: u64, length: usize) -> Vec<u8> {
    let mut state = seed;
    let mut out = Vec::with_capacity(length + 8);
    while out.len() < length {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = (state ^ (state >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        out.extend_from_slice(&(z ^ (z >> 31)).to_le_bytes());
    }
    out.truncate(length);
    out
}

fn fnv1a64_hex(bytes: &[u8]) -> String {
    format!("{:016x}", bytes.iter().fold(0xCBF2_9CE4_8422_2325u64, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01B3)))
}

fn write_varint(out: &mut Vec<u8>, mut value: u64) {
    while value >= 0x80 {
        out.push((value & 0x7F) as u8 | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

fn frame_memberless_archive(pack: &[u8], spr: &[u8]) -> Vec<u8> {
    let mut bytes = vec![1];
    for field in [pack, spr] {
        write_varint(&mut bytes, field.len() as u64);
        bytes.extend_from_slice(field);
    }
    bytes.push(0);
    bytes
}

#[test]
fn large_document_archives_match_the_language_neutral_law() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📦️large-archive/🔣️.json")).unwrap();
    assert_eq!(law["ceiling"].as_u64().unwrap(), DOCUMENT_ARCHIVE_MAXIMUM_BYTES as u64);
    assert!(law["former"].as_u64().unwrap() < DOCUMENT_ARCHIVE_MAXIMUM_BYTES as u64);
    for case in law["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let seed = |key: &str| case[key].as_str().unwrap().parse::<u64>().unwrap();
        let pack = splitmix_bytes(seed("packSeed"), case["packBytes"].as_u64().unwrap() as usize);
        let spr = splitmix_bytes(seed("sprSeed"), case["sprBytes"].as_u64().unwrap() as usize);
        let framed = frame_memberless_archive(&pack, &spr);
        assert_eq!(framed.len() as u64, case["archiveBytes"].as_u64().unwrap(), "{name}");
        assert_eq!(fnv1a64_hex(&framed), case["fnv1a64"].as_str().unwrap(), "{name}");
        let archive = DocumentArchivePack { parent_pack: pack, parent_spr: spr, members: Vec::new() };
        if case["outcome"] == "accepted" {
            assert_eq!(encode_document_archive_bytes(&archive).expect(name), framed, "{name}");
            assert_eq!(block_on(decode_document_archive_bytes(&framed)).expect(name), archive, "{name}");
        } else {
            assert!(encode_document_archive_bytes(&archive).is_err(), "{name}");
            assert!(block_on(decode_document_archive_bytes(&framed)).is_err(), "{name}");
        }
    }
}

#[test]
fn archive_extent_matches_neutral_vectors_and_refusals() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🔬️unit/archive-extent.json")).unwrap();
    for row in law["cases"].as_array().unwrap() {
        let members = row["members"].as_array().unwrap().iter().map(|member| {
            let labels = member["labels"].as_array().unwrap();
            let label = |index: usize| labels[index].as_str().unwrap().to_string();
            OwnedDocumentMemberPackEntry {
                ordinal: member["ordinal"].as_u64().unwrap() as u32,
                reference: DocumentArchiveArtifactRef { artifact_id: label(0), artifact_kind: label(1), standard: label(2), subset: label(3) },
                owner: DocumentArchiveOwnerRef { parent: DocumentArchiveArtifactRef { artifact_id: label(4), artifact_kind: label(5), standard: label(6), subset: label(7) }, slot: label(8), child_id: label(9) },
                envelope_pack: vec![0; member["envelopeBytes"].as_u64().unwrap() as usize],
            }
        }).collect();
        let archive = DocumentArchivePack { parent_pack: vec![0; row["packBytes"].as_u64().unwrap() as usize], parent_spr: vec![0; row["sprBytes"].as_u64().unwrap() as usize], members };
        let size = row["expectedBytes"].as_u64().unwrap() as usize;
        assert_eq!(document_archive_encoded_len(&archive).unwrap(), size);
        assert_eq!(document_archive_encoded_len_for_parent(archive.parent_pack.len(), archive.parent_spr.len(), &archive.members).unwrap(), size);
        assert_eq!(encode_document_archive_bytes(&archive).unwrap().len(), size);
    }
    let too_many = DocumentArchivePack { members: vec![OwnedDocumentMemberPackEntry::default(); DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS + 1], ..Default::default() };
    assert!(document_archive_encoded_len(&too_many).is_err());
    assert!(document_archive_encoded_len_for_parent(0, 0, &too_many.members).is_err());
    assert!(encode_document_archive_bytes(&too_many).is_err());
    let too_large = DocumentArchivePack { parent_spr: vec![0; DOCUMENT_ARCHIVE_MAXIMUM_BYTES], ..Default::default() };
    assert!(document_archive_encoded_len(&too_large).is_err());
    assert!(document_archive_encoded_len_for_parent(usize::MAX, 1, &[]).is_err());
    assert!(encode_document_archive_bytes(&too_large).is_err());
}

#[test]
fn projected_archive_head_budget_matches_neutral_boundaries() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🔬️unit/archive-budget.json")).unwrap();
    let maximum = law["maximum"].as_u64().unwrap() as usize;
    for row in law["cases"].as_array().unwrap() {
        let pack = row["pack"].as_u64().unwrap() as usize;
        let fits = |spr: &str| document_archive_encoded_len_for_parent(pack, row[spr].as_u64().unwrap() as usize, &[]).is_ok_and(|bytes| bytes <= maximum);
        let actual = if fits("headed") { "headed" } else if fits("headless") { "headless" } else { "refused" };
        assert_eq!(actual, row["selection"].as_str().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn bounded_archive_cursor_preserves_the_neutral_vector_and_every_head_byte() {
    use semio_os_channel::DocumentArchiveEncoder;
    let row: serde_json::Value = serde_json::from_str(include_str!("../🔬️unit/archive-stream.json")).unwrap();
    let bytes = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as u8).collect::<Vec<_>>();
    let members = row["members"].as_array().unwrap().iter().map(|member| {
        let labels = member["labels"].as_array().unwrap();
        let label = |index: usize| labels[index].as_str().unwrap().to_string();
        OwnedDocumentMemberPackEntry { ordinal: member["ordinal"].as_u64().unwrap() as u32, reference: DocumentArchiveArtifactRef { artifact_id: label(0), artifact_kind: label(1), standard: label(2), subset: label(3) }, owner: DocumentArchiveOwnerRef { parent: DocumentArchiveArtifactRef { artifact_id: label(4), artifact_kind: label(5), standard: label(6), subset: label(7) }, slot: label(8), child_id: label(9) }, envelope_pack: bytes(&member["envelope"]) }
    }).collect();
    let archive = DocumentArchivePack { parent_pack: bytes(&row["parentPack"]), parent_spr: bytes(&row["parentSpr"]), members };
    let expected = encode_document_archive_bytes(&archive).unwrap();
    let hex = row["expectedHex"].as_str().unwrap();
    let oracle = (0..hex.len()).step_by(2).map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap()).collect::<Vec<_>>();
    assert_eq!(expected, oracle);
    for budget in row["budgets"].as_array().unwrap() {
        let mut cursor = DocumentArchiveEncoder::new(&archive).unwrap();
        assert_eq!(cursor.total(), expected.len());
        assert_eq!(cursor.read(&mut []), 0);
        let mut output = Vec::new();
        let mut page = vec![0; budget.as_u64().unwrap() as usize];
        loop {
            let count = cursor.read(&mut page);
            assert!(count <= page.len());
            if count == 0 { break; }
            output.extend_from_slice(&page[..count]);
        }
        assert_eq!(output, expected);
        assert_eq!(cursor.written(), expected.len());
        assert_eq!(block_on(decode_document_archive_bytes(&output)).unwrap(), archive);
    }
    let long = DocumentArchivePack { parent_pack: (0..129).map(|value| value as u8).collect(), parent_spr: Vec::new(), members: Vec::new() };
    let independently_framed = frame_memberless_archive(&long.parent_pack, &long.parent_spr);
    let mut cursor = DocumentArchiveEncoder::new(&long).unwrap();
    let mut actual = Vec::new();
    let mut page = [0; 7];
    loop { let count = cursor.read(&mut page); if count == 0 { break; } actual.extend_from_slice(&page[..count]); }
    assert_eq!(actual, independently_framed);
    let too_many = DocumentArchivePack { members: vec![OwnedDocumentMemberPackEntry::default(); DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS + 1], ..Default::default() };
    assert!(DocumentArchiveEncoder::new(&too_many).is_err());
    let empty = DocumentArchivePack::default();
    let mut cancelled = DocumentArchiveEncoder::new(&empty).unwrap();
    assert_eq!(cancelled.read(&mut [0; 1]), 1);
    drop(cancelled);
    assert_eq!(encode_document_archive_bytes(&empty).unwrap(), [1, 0, 0, 0]);
}
