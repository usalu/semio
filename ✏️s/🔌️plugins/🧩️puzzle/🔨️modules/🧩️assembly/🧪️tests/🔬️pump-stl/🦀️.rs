use super::*;
use crate::glb_ranges::{GlbRanges, mesh_accessor_ranges};
use crate::glb_triangles::{GlbTriangleCursor, TrianglePlacement};

fn fixture() -> (serde_json::Value, Vec<u8>, Vec<crate::glb_ranges::MeshAccessorRange>) {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/glb-stl-pump.json")).unwrap();
    let hex = fixture["glbHex"].as_str().unwrap();
    let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
    let mut scan = GlbRanges::new(bytes.len()).unwrap();
    let mut chunks = Vec::new();
    while let Some(range) = scan.next_range() { if let Some(chunk) = scan.accept(range.start, &bytes[range.clone()]).unwrap() { chunks.push(chunk); } }
    let ranges = mesh_accessor_ranges(&bytes[chunks[0].offset..chunks[0].offset+chunks[0].length], chunks[1]).unwrap();
    (fixture, bytes, ranges)
}

fn primitive(ranges: &[crate::glb_ranges::MeshAccessorRange]) -> GlbTriangleCursor {
    let placement = TrianglePlacement::new([1.0,0.0,0.0,0.0,0.0,1.0,0.0,0.0,0.0,0.0,1.0,0.0,0.0,0.0,0.0,1.0], [0.0;3], [0.0,0.0,0.0,1.0], [1.0;3]).unwrap();
    GlbTriangleCursor::new(&ranges[0], Some(&ranges[1]), 4, placement).unwrap()
}

#[test]
fn pump_streams_ordered_primitives_across_pages() {
    let (fixture, source, ranges) = fixture();
    let hex = fixture["expectedStlHex"].as_str().unwrap();
    let expected: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
    let (_, buffers, _) = gltf::import_slice(&source).unwrap();
    assert!(!buffers.is_empty());
    for input_size in fixture["sourcePageSizes"].as_array().unwrap() {
        for output_size in fixture["outputPageSizes"].as_array().unwrap() {
            let input_size = input_size.as_u64().unwrap() as usize;
            let mut output = vec![0; output_size.as_u64().unwrap() as usize];
            let mut result = Vec::new();
            let mut pump = StreamingStlPump::new(fixture["faceCount"].as_u64().unwrap() as u32, fixture["unitsPerMetre"].as_f64().unwrap()).unwrap();
            while pump.has_output() { let n = pump.drain(&mut output); result.extend_from_slice(&output[..n]); }
            for _ in 0..2 {
                assert!(pump.needs_primitive());
                pump.begin_primitive(primitive(&ranges)).unwrap();
                loop {
                    while pump.has_output() { let n = pump.drain(&mut output); result.extend_from_slice(&output[..n]); }
                    let Some(range) = pump.next_range() else { break };
                    let page_end = ((range.start / input_size) + 1) * input_size;
                    let end = range.end.min(page_end);
                    assert!(pump.advance(range.start, &source[range.start..end]).unwrap() > 0);
                }
            }
            pump.finish().unwrap();
            assert_eq!(result, expected);
            let independent = stl_io::read_stl(&mut std::io::Cursor::new(&result)).unwrap();
            assert_eq!(independent.faces.len(), 2);
        }
    }
}

#[test]
fn pump_refuses_wrong_counts_and_source_offsets() {
    let (_, source, ranges) = fixture();
    assert!(StreamingStlPump::new(1, 0.0).is_err());
    assert!(StreamingStlPump::new(1, f64::NAN).is_err());
    let mut pump = StreamingStlPump::new(1, 1000.0).unwrap();
    assert!(pump.begin_primitive(primitive(&ranges)).is_err());
    let mut header = [0;84];
    assert_eq!(pump.drain(&mut header), 84);
    pump.begin_primitive(primitive(&ranges)).unwrap();
    assert!(pump.finish().is_err());
    let range = pump.next_range().unwrap();
    assert!(pump.advance(range.start + 1, &source[range.start..range.end]).is_err());
    assert!(pump.finish().is_err());
    let mut incomplete = StreamingStlPump::new(2, 1000.0).unwrap();
    incomplete.drain(&mut header);
    incomplete.begin_primitive(primitive(&ranges)).unwrap();
    let mut record = [0; 50];
    while let Some(range) = incomplete.next_range() { incomplete.advance(range.start, &source[range.clone()]).unwrap(); }
    while incomplete.has_output() { incomplete.drain(&mut record); }
    assert!(incomplete.needs_primitive());
    assert!(incomplete.finish().is_err());
    let mut underspecified = StreamingStlPump::new(0, 1000.0).unwrap();
    underspecified.drain(&mut header);
    assert!(underspecified.begin_primitive(primitive(&ranges)).is_err());
}
