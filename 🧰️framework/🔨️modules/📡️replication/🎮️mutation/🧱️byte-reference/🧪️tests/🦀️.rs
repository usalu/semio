//! 🧪️ Byte trees and reference lines against the fixture written with a third-party BLAKE3.

use super::*;
use std::collections::HashMap;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture")
}

fn content(size: usize, seed: usize) -> Vec<u8> {
    (0..size).map(|at| ((at + seed + at / BYTE_CHUNK_BYTES * 7) % 251) as u8).collect()
}

fn written(bytes: &[u8], piece: usize) -> (ByteReference, HashMap<[u8; 32], Vec<u8>>, usize) {
    let (mut blobs, mut count, mut writer) = (HashMap::new(), 0, ByteTreeWriter::default());
    let mut sink = |hash, blob| {
        count += 1;
        blobs.insert(hash, blob);
    };
    for part in bytes.chunks(piece) {
        writer.push(part, &mut sink).expect("push");
    }
    let file = writer.finish(&mut sink).expect("finish");
    (file, blobs, count)
}

#[test]
fn files_have_the_third_party_roots_and_read_back() {
    for row in fixture()["files"].as_array().expect("files") {
        let size = row["byteSize"].as_u64().expect("size") as usize;
        let bytes = content(size, row["seed"].as_u64().expect("seed") as usize);
        let (file, blobs, count) = written(&bytes, 100_003);
        assert_eq!(address_text(&file.root), row["root"].as_str().expect("root"), "{}", row["name"]);
        assert_eq!(count as u64, row["blobs"].as_u64().expect("blobs"), "{}", row["name"]);
        let mut reader = ByteTreeReader::new(&file).expect("reader");
        while let Some(link) = reader.next() {
            reader.accept(&blobs[&link.hash]).expect("blob");
        }
        assert!(reader.into_bytes().expect("complete") == bytes, "{}", row["name"]);
    }
}

#[test]
fn a_damaged_or_foreign_blob_is_refused_and_the_reader_stays() {
    let bytes = content(BYTE_CHUNK_BYTES + 1, 1);
    let (file, blobs, _) = written(&bytes, BYTE_CHUNK_BYTES);
    let mut reader = ByteTreeReader::new(&file).expect("reader");
    let link = reader.next().expect("root");
    let mut damaged = blobs[&link.hash].clone();
    damaged[0] ^= 1;
    assert_eq!(reader.accept(&damaged), Err(ByteTreeError::Hash));
    assert_eq!(reader.accept(&damaged[1..]), Err(ByteTreeError::Length));
    assert_eq!(reader.next(), Some(link));
    assert_eq!(ByteTreeReader::new(&ByteReference { root: [0; 32], byte_size: 0 }).err(), Some(ByteTreeError::Size));
    assert_eq!(ByteTreeWriter::default().finish(&mut |_, _| {}), Err(ByteTreeError::Size));
}

#[test]
fn reference_lines_are_canonical() {
    let fixture = fixture();
    for row in fixture["lines"].as_array().expect("lines") {
        let references: Vec<StoredReference> = row["references"]
            .as_array()
            .expect("references")
            .iter()
            .map(|entry| {
                let root = parse_address_text(entry["root"].as_str().expect("root")).expect("address");
                match entry["byteSize"].as_u64() {
                    Some(byte_size) => ByteReference { root, byte_size }.into(),
                    None => ImageReference { root, width: entry["width"].as_u64().expect("width") as u32, height: entry["height"].as_u64().expect("height") as u32 }.into(),
                }
            })
            .collect();
        let line = row["line"].as_str().expect("line");
        assert_eq!(StoredReference::line(&references).as_deref(), Some(line), "{}", row["name"]);
        assert_eq!(StoredReference::line(&StoredReference::parse(line).expect("parse")).as_deref(), Some(line));
    }
    for line in fixture["refused"].as_array().expect("refused") {
        assert_eq!(StoredReference::parse(line.as_str().expect("line")), None, "{line}");
    }
    assert_eq!(StoredReference::line(&[]), None);
}

#[test]
fn ranges_read_only_their_verified_leaves() {
    let fixture = fixture();
    for range in fixture["ranges"].as_array().expect("ranges") {
        let row = fixture["files"].as_array().expect("files").iter().find(|row| row["name"] == range["file"]).expect("file");
        let bytes = content(row["byteSize"].as_u64().unwrap() as usize, row["seed"].as_u64().unwrap() as usize);
        let (file, blobs, _) = written(&bytes, BYTE_CHUNK_BYTES);
        let from = range["from"].as_u64().unwrap();
        let to = range["to"].as_u64().unwrap();
        let mut reader = ByteTreeReader::range(&file, from, to).expect("range");
        let mut count = 0;
        while let Some(link) = reader.next() {
            count += 1;
            reader.accept(&blobs[&link.hash]).expect("blob");
        }
        let leaves = range["leaves"].as_u64().unwrap();
        assert_eq!(count, leaves + range["nodes"].as_u64().unwrap());
        assert_eq!(reader.into_bytes().unwrap(), bytes[from as usize..to as usize]);
    }
    let (file, blobs, _) = written(&content(BYTE_CHUNK_BYTES + 1, 1), BYTE_CHUNK_BYTES);
    assert_eq!(ByteTreeReader::range(&file, 1, 0).err(), Some(ByteTreeError::Size));
    assert_eq!(ByteTreeReader::range(&file, 0, file.byte_size + 1).err(), Some(ByteTreeError::Size));
    let mut reader = ByteTreeReader::range(&file, 0, 1).unwrap();
    let root = reader.next().unwrap();
    reader.accept(&blobs[&root.hash]).unwrap();
    let leaf = reader.next().unwrap();
    assert_eq!(reader.accept(&vec![0; BYTE_CHUNK_BYTES]), Err(ByteTreeError::Hash));
    assert_eq!(reader.next(), Some(leaf));
}

#[test]
fn range_demand_bounds_live_elements() {
    let fixture = fixture();
    for range in fixture["ranges"].as_array().unwrap() {
        let row = fixture["files"].as_array().unwrap().iter().find(|row| row["name"] == range["file"]).unwrap();
        let bytes = content(row["byteSize"].as_u64().unwrap() as usize, row["seed"].as_u64().unwrap() as usize);
        let (file, blobs, _) = written(&bytes, BYTE_CHUNK_BYTES);
        let (from, to) = (range["from"].as_u64().unwrap(), range["to"].as_u64().unwrap());
        let demand = ByteTreeReader::range_demand(&file, from, to).unwrap();
        let mut reader = ByteTreeReader::range(&file, from, to).unwrap();
        while let Some(link) = reader.next() {
            assert!(reader.open.len() <= demand.frontier_links);
            reader.accept(&blobs[&link.hash]).unwrap();
            assert!(reader.bytes.len() <= demand.output_bytes);
        }
        assert_eq!(reader.into_bytes().unwrap(), bytes[from as usize..to as usize]);
    }
    let file = ByteReference { root: [0; 32], byte_size: BYTE_FILE_MAXIMUM_BYTES };
    assert_eq!(ByteTreeReader::range_demand(&file, 1, 0), Err(ByteTreeError::Size));
    assert_eq!(ByteTreeReader::range_demand(&file, 0, file.byte_size + 1), Err(ByteTreeError::Size));
    assert_eq!(ByteTreeReader::range_demand(&file, 3, 3).unwrap(), ByteTreeRangeDemand { output_bytes: 0, frontier_links: 0 });
    assert_eq!(ByteTreeReader::range_demand(&file, BYTE_CHUNK_BYTES as u64 - 1, BYTE_CHUNK_BYTES as u64 + 1).unwrap().frontier_links, 2);
}

#[test]
fn byte_file_urls_match_the_shared_web_fixture() {
    let fixture = fixture();
    for row in fixture["urls"].as_array().unwrap() {
        let file = &row["file"];
        let expected = ByteReference {
            root: parse_address_text(file["root"].as_str().unwrap()).unwrap(),
            byte_size: file["byteSize"].as_u64().unwrap(),
        };
        assert_eq!(parse_byte_file_url(row["url"].as_str().unwrap()), Some(expected));
    }
    for row in fixture["refusedUrls"].as_array().unwrap() {
        let url = row.as_str().unwrap();
        assert_eq!(parse_byte_file_url(url), None, "{url}");
    }
}

#[test]
fn allocation_free_reference_validation_matches_the_parser() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/canonical-lines.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let line = row["line"].as_str().unwrap();
        let expected = row["canonical"].as_bool().unwrap();
        assert_eq!(StoredReference::is_canonical_line(line), expected, "{line}");
        assert_eq!(StoredReference::parse(line).is_some(), expected, "{line}");
    }
}

#[test]
fn bounded_range_io_geometry_matches_neutral_vectors_and_verified_reads() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/range-io.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let n = |key: &str| row[key].as_u64().unwrap();
        let file = ByteReference { root: [0; 32], byte_size: n("size") };
        let demand = ByteTreeReader::bounded_range_io_demand(&file, n("from"), n("to")).unwrap();
        assert_eq!(demand.node_blobs as u64, n("nodes"));
        assert_eq!(demand.chunk_blobs as u64, n("chunks"));
        assert_eq!(demand.input_bytes, n("inputBytes"));
        assert_eq!(demand.output_bytes as u64, n("outputBytes"));
        assert_eq!(demand.maximum_blob_bytes as u64, n("maximumBlobBytes"));
    }
    for size in [1, BYTE_CHUNK_BYTES, BYTE_CHUNK_BYTES + 1, BYTE_CHUNK_BYTES * 2] {
        let bytes = content(size, 17);
        let (file, blobs, _) = written(&bytes, BYTE_CHUNK_BYTES);
        for from in [0, size.saturating_sub(1)] {
            let to = size.min(from + BYTE_CHUNK_BYTES);
            let demand = ByteTreeReader::bounded_range_io_demand(&file, from as u64, to as u64).unwrap();
            let mut reader = ByteTreeReader::range(&file, from as u64, to as u64).unwrap();
            let (mut nodes, mut chunks, mut input, mut maximum) = (0, 0, 0, 0);
            while let Some(link) = reader.next() {
                match link.kind { ByteTreeKind::Node { .. } => nodes += 1, ByteTreeKind::Chunk { .. } => chunks += 1 }
                let blob = &blobs[&link.hash];
                input += blob.len() as u64;
                maximum = maximum.max(blob.len());
                reader.accept(blob).unwrap();
            }
            assert_eq!((demand.node_blobs, demand.chunk_blobs, demand.input_bytes), (nodes, chunks, input));
            assert_eq!(demand.maximum_blob_bytes, maximum);
            assert_eq!(reader.into_bytes().unwrap(), bytes[from..to]);
        }
    }
    let file = ByteReference { root: [0; 32], byte_size: BYTE_FILE_MAXIMUM_BYTES };
    assert_eq!(ByteTreeReader::bounded_range_io_demand(&file, 0, BYTE_CHUNK_BYTES as u64 + 1), Err(ByteTreeError::Size));
    assert_eq!(ByteTreeReader::bounded_range_io_demand(&file, 2, 1), Err(ByteTreeError::Size));
    assert_eq!(ByteTreeReader::bounded_range_io_demand(&file, 0, file.byte_size + 1), Err(ByteTreeError::Size));
}

#[test]
fn bounded_range_geometry_crosses_a_verified_node_boundary() {
    let full = vec![17; BYTE_CHUNK_BYTES];
    let last = vec![29];
    let full_hash = *semio_framework_hash::hash(&full).as_bytes();
    let last_hash = *semio_framework_hash::hash(&last).as_bytes();
    let left = full_hash.repeat(BYTE_NODE_CHILDREN);
    let right = last_hash.to_vec();
    let left_hash = *semio_framework_hash::hash(&left).as_bytes();
    let right_hash = *semio_framework_hash::hash(&right).as_bytes();
    let root = [left_hash.as_slice(), right_hash.as_slice()].concat();
    let file = ByteReference { root: *semio_framework_hash::hash(&root).as_bytes(), byte_size: 134_217_729 };
    let blobs: HashMap<[u8; 32], Vec<u8>> = [(file.root, root), (left_hash, left), (right_hash, right), (full_hash, full), (last_hash, last)].into_iter().collect();
    let demand = ByteTreeReader::bounded_range_io_demand(&file, 134_217_727, 134_217_729).unwrap();
    let mut reader = ByteTreeReader::range(&file, 134_217_727, 134_217_729).unwrap();
    let (mut nodes, mut chunks, mut input, mut maximum) = (0, 0, 0, 0);
    while let Some(link) = reader.next() {
        match link.kind { ByteTreeKind::Node { .. } => nodes += 1, ByteTreeKind::Chunk { .. } => chunks += 1 }
        let blob = &blobs[&link.hash];
        input += blob.len() as u64;
        maximum = maximum.max(blob.len());
        reader.accept(blob).unwrap();
    }
    assert_eq!((nodes, chunks, input, maximum), (demand.node_blobs, demand.chunk_blobs, demand.input_bytes, demand.maximum_blob_bytes));
    assert_eq!(reader.into_bytes().unwrap(), [17, 29]);
    let mut bounded = ByteTreeBoundedReader::range(&file, 134_217_727, 134_217_729).unwrap();
    let mut result = Vec::new();
    let mut count = 0;
    while let Some(link) = bounded.next() {
        let prepared = bounded.prepare(&blobs[&link.hash]).unwrap();
        if let Some(part) = prepared.output() { result.extend_from_slice(part); }
        prepared.commit();
        count += 1;
    }
    assert_eq!(count, demand.node_blobs + demand.chunk_blobs);
    assert_eq!(result, [17, 29]);
}

#[test]
fn bounded_range_walker_reads_supplied_verified_blobs_without_retaining_output() {
    for size in [1, BYTE_CHUNK_BYTES, BYTE_CHUNK_BYTES + 1, BYTE_CHUNK_BYTES * 2 + 19] {
        let bytes = content(size, 37);
        let (file, blobs, _) = written(&bytes, BYTE_CHUNK_BYTES);
        for from in [0, size.saturating_sub(1), size.min(BYTE_CHUNK_BYTES - 1)] {
            let to = size.min(from + BYTE_CHUNK_BYTES);
            let mut reader = ByteTreeBoundedReader::range(&file, from as u64, to as u64).unwrap();
            let mut result = Vec::new();
            while let Some(link) = reader.next() {
                let blob = &blobs[&link.hash];
                let mut damaged = blob.clone();
                damaged[0] ^= 1;
                assert!(matches!(reader.prepare(&damaged), Err(ByteTreeError::Hash)));
                assert_eq!(reader.next(), Some(link));
                drop(reader.prepare(blob).unwrap());
                assert_eq!(reader.next(), Some(link));
                let prepared = reader.prepare(blob).unwrap();
                if let Some(part) = prepared.output() { result.extend_from_slice(part); }
                prepared.commit();
            }
            assert_eq!(result, bytes[from..to]);
            assert!(matches!(reader.prepare(&[]), Err(ByteTreeError::Length)));
        }
        let reader = ByteTreeBoundedReader::range(&file, size as u64, size as u64).unwrap();
        assert_eq!(reader.next(), None);
    }
    let file = ByteReference { root: [0; 32], byte_size: BYTE_FILE_MAXIMUM_BYTES };
    assert!(matches!(ByteTreeBoundedReader::range(&file, 1, 0), Err(ByteTreeError::Size)));
    assert!(matches!(ByteTreeBoundedReader::range(&file, 0, BYTE_CHUNK_BYTES as u64 + 1), Err(ByteTreeError::Size)));
}

#[test]
fn bounded_range_walker_matches_third_party_tree_fixture() {
    let fixture = fixture();
    for range in fixture["ranges"].as_array().unwrap() {
        let from = range["from"].as_u64().unwrap();
        let to = range["to"].as_u64().unwrap();
        if to - from > BYTE_CHUNK_BYTES as u64 { continue; }
        let row = fixture["files"].as_array().unwrap().iter().find(|row| row["name"] == range["file"]).unwrap();
        let bytes = content(row["byteSize"].as_u64().unwrap() as usize, row["seed"].as_u64().unwrap() as usize);
        let (file, blobs, _) = written(&bytes, BYTE_CHUNK_BYTES);
        assert_eq!(address_text(&file.root), row["root"].as_str().unwrap());
        let mut reader = ByteTreeBoundedReader::range(&file, from, to).unwrap();
        let mut result = Vec::new();
        let mut count = 0;
        while let Some(link) = reader.next() {
            let step = reader.prepare(&blobs[&link.hash]).unwrap();
            if let Some(part) = step.output() { result.extend_from_slice(part); }
            step.commit();
            count += 1;
        }
        assert_eq!(count, range["nodes"].as_u64().unwrap() + range["leaves"].as_u64().unwrap());
        assert_eq!(result, bytes[from as usize..to as usize]);
    }
}

#[test]
fn bounded_range_walker_obeys_neutral_commit_law() {
    let events: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/range-walker.json")).unwrap();
    let bytes = content(BYTE_CHUNK_BYTES + 1, 23);
    let (file, blobs, _) = written(&bytes, BYTE_CHUNK_BYTES);
    let mut reader = ByteTreeBoundedReader::range(&file, (BYTE_CHUNK_BYTES - 1) as u64, file.byte_size).unwrap();
    let (mut committed, mut result) = (0, Vec::new());
    for event in events.as_array().unwrap() {
        assert_eq!(committed, event["before"].as_u64().unwrap());
        let link = reader.next().unwrap();
        let blob = &blobs[&link.hash];
        match event["action"].as_str().unwrap() {
            "corrupt" => {
                let mut damaged = blob.clone();
                damaged[0] ^= 1;
                assert!(matches!(reader.prepare(&damaged), Err(ByteTreeError::Hash)));
            }
            action => {
                let step = reader.prepare(blob).unwrap();
                assert_eq!(step.output().map_or(0, |part| part.len()), event["output"].as_u64().unwrap() as usize);
                if action == "commit" {
                    if let Some(part) = step.output() { result.extend_from_slice(part); }
                    step.commit();
                    committed += 1;
                } else {
                    assert_eq!(action, "abandon");
                    drop(step);
                }
            }
        }
        assert_eq!(committed, event["after"].as_u64().unwrap());
        if event["action"] != "commit" { assert_eq!(reader.next(), Some(link)); }
    }
    assert!(reader.next().is_none());
    assert_eq!(result, bytes[BYTE_CHUNK_BYTES - 1..]);
}
