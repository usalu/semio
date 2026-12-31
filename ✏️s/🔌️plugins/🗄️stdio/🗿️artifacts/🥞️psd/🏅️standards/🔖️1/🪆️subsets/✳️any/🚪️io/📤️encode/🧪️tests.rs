use super::*;

fn bytes(value: &str) -> Vec<u8> {
    value.as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect()
}

#[test]
fn raw_composite_emitter_borrows_validated_planes_and_stops_at_rows() {
    for line in include_str!("../🧪️tests/🧫️fixtures/composite-encode-planes.txt").lines() {
        let fields: Vec<_> = line.split('|').collect();
        let sample: usize = fields[0].parse().unwrap();
        let row: usize = fields[1].parse().unwrap();
        let planes: Vec<Vec<u8>> = fields[2].split(',').map(bytes).collect();
        for version in [PsdVersion::Psd, PsdVersion::Psb] {
            let document = PsdDocument { version, width: (row / sample) as u32, height: (planes[0].len() / row) as u32, depth: (sample * 8) as u16, color_mode: PsdColorMode::Rgb, composite: planes.clone(), ..PsdDocument::default() };
            let incomplete = PsdCompositeExtentPlan::new(&document, PsdCompression::Raw).unwrap();
            assert!(incomplete.into_raw_emitter().is_err());
            for budget in [1, 3, 7] {
                let mut plan = PsdCompositeExtentPlan::new(&document, PsdCompression::Raw).unwrap();
                while !plan.advance(1).unwrap().done {}
                let mut cursor = plan.into_raw_emitter().unwrap();
                let mut output = Vec::new(); let mut completed = 0; let mut rows = Vec::new(); let mut chunk = [0x55; 5];
                assert_eq!(cursor.advance(&mut chunk, 0).unwrap().written_bytes, 0);
                assert_eq!(chunk, [0x55; 5]);
                loop {
                    chunk.fill(0x55);
                    let progress = cursor.advance(&mut chunk, budget).unwrap();
                    assert!(progress.written_bytes <= budget.min(chunk.len()));
                    assert_eq!(progress.work, progress.written_bytes);
                    assert!(chunk[progress.written_bytes..].iter().all(|byte| *byte == 0x55));
                    output.extend_from_slice(&chunk[..progress.written_bytes]);
                    assert_eq!(progress.total_written, output.len() as u64);
                    if progress.completed_row_bytes != 0 { completed += progress.completed_row_bytes; rows.push(completed); }
                    if progress.done { break; }
                }
                assert_eq!(output, [&[0, 0][..], &planes.concat()].concat());
                assert_eq!(rows, (1..=planes.iter().map(Vec::len).sum::<usize>() / row).map(|n| n * row).collect::<Vec<_>>());
            }
            let mut plan = PsdCompositeExtentPlan::new(&document, PsdCompression::Raw).unwrap();
            plan.advance(usize::MAX).unwrap();
            let mut cancelled = plan.into_raw_emitter().unwrap(); let mut byte = [0; 1];
            cancelled.advance(&mut byte, 1).unwrap(); cancelled.cancel();
            assert_eq!(cancelled.advance(&mut byte, 1).unwrap_err(), PsdError::Cancelled);
            let mut zip = PsdCompositeExtentPlan::new(&document, PsdCompression::Zip).unwrap();
            zip.advance(usize::MAX).unwrap();
            assert!(zip.into_raw_emitter().is_err());
            let mut seen = Vec::new();
            let options = PsdEncodeOptions { layers: PsdCompression::Raw, composite: PsdCompression::Raw };
            encode_psd(&document, options, &mut |progress| { seen.push((progress.completed, progress.done)); true }).unwrap();
            let total = planes.iter().map(Vec::len).sum::<usize>();
            let mut expected = vec![(0, false)];
            expected.extend((1..=total / row).map(|n| ((n * row) as u64, false)));
            expected.push((total as u64, true));
            assert_eq!(seen, expected);
            let mut stopped = Vec::new();
            assert_eq!(encode_psd(&document, options, &mut |progress| { stopped.push((progress.completed, progress.done)); progress.completed < row as u64 }).unwrap_err(), PsdError::Cancelled);
            assert_eq!(stopped, vec![(0, false), (row as u64, false)]);
        }
    }
}

#[test]
fn raw_layer_channel_emitter_bounds_bytes_and_preserves_rows() {
    for line in include_str!("../🧪️tests/🧫️fixtures/composite-encode-planes.txt").lines() {
        let fields: Vec<_> = line.split('|').collect();
        let sample: usize = fields[0].parse().unwrap();
        let row: usize = fields[1].parse().unwrap();
        for plane in fields[2].split(',').map(bytes) {
            let rect = PsdRect { top: 0, left: 0, bottom: (plane.len() / row) as i32, right: (row / sample) as i32 };
            let layer = PsdLayer { rect, planes: vec![PsdPlane { id: 0, data: plane.clone() }], ..PsdLayer::default() };
            for version in [PsdVersion::Psd, PsdVersion::Psb] {
                for budget in [1, 3, 7] {
                    let mut cursor = PsdRawLayerChannelEmitCursor::new(&layer, 0, (sample * 8) as u16, version).unwrap();
                    let mut output = Vec::new(); let mut completed = 0; let mut rows = Vec::new(); let mut chunk = [0x55; 5];
                    assert_eq!(cursor.advance(&mut chunk, 0).unwrap().written_bytes, 0);
                    assert_eq!(chunk, [0x55; 5]);
                    loop {
                        let progress = cursor.advance(&mut chunk, budget).unwrap();
                        assert!(progress.written_bytes <= budget.min(chunk.len()));
                        assert_eq!(progress.work, progress.written_bytes);
                        output.extend_from_slice(&chunk[..progress.written_bytes]);
                        assert_eq!(progress.total_written, output.len() as u64);
                        if progress.completed_row_bytes != 0 { completed += progress.completed_row_bytes; rows.push(completed); }
                        if progress.done { break; }
                    }
                    assert_eq!(output, [&[0, 0][..], &plane].concat());
                    assert_eq!(rows, (1..=plane.len() / row).map(|n| n * row).collect::<Vec<_>>());
                }
                let mut cancelled = PsdRawLayerChannelEmitCursor::new(&layer, 0, (sample * 8) as u16, version).unwrap();
                let mut chunk = [0; 1]; cancelled.advance(&mut chunk, 1).unwrap(); cancelled.cancel();
                assert_eq!(cancelled.advance(&mut chunk, 1).unwrap_err(), PsdError::Cancelled);
                assert!(PsdRawLayerChannelEmitCursor::new(&layer, 1, (sample * 8) as u16, version).is_err());
            }
        }
    }
    let empty = PsdLayer { planes: vec![PsdPlane { id: 0, data: Vec::new() }], ..PsdLayer::default() };
    let mut cursor = PsdRawLayerChannelEmitCursor::new(&empty, 0, 8, PsdVersion::Psd).unwrap();
    let mut header = [9; 2]; let progress = cursor.advance(&mut header, 2).unwrap();
    assert_eq!(header, [0, 0]); assert!(progress.done); assert_eq!(progress.completed_row_bytes, 0);
    let layer = PsdLayer { rect: PsdRect { top: 0, left: 0, bottom: 2, right: 3 }, planes: vec![PsdPlane { id: 0, data: vec![1; 6] }], ..PsdLayer::default() };
    let flat = Flat { layer: std::borrow::Cow::Borrowed(&layer), section: None };
    let mut seen = Vec::new();
    {
        let mut go = |progress: PsdProgress| { seen.push(progress.completed); true };
        let mut writer = Writer { out: Vec::new(), version: PsdVersion::Psd, sample: 1, completed: 0, total: 6, keep_going: &mut go };
        layer_info(&mut writer, &[flat], false, PsdCompression::Raw).unwrap();
    }
    assert_eq!(seen, vec![3, 6]);
    let flat = Flat { layer: std::borrow::Cow::Borrowed(&layer), section: None };
    let mut stopped = Vec::new();
    {
        let mut go = |progress: PsdProgress| { stopped.push(progress.completed); false };
        let mut writer = Writer { out: Vec::new(), version: PsdVersion::Psd, sample: 1, completed: 0, total: 6, keep_going: &mut go };
        assert_eq!(layer_info(&mut writer, &[flat], false, PsdCompression::Raw).unwrap_err(), PsdError::Cancelled);
    }
    assert_eq!(stopped, vec![3]);
}

#[test]
fn raw_document_layout_matches_real_writer_offsets() {
    for line in include_str!("../🧪️tests/🧫️fixtures/raw-document-layout.txt").lines() {
        let fields: Vec<_> = line.split('|').collect();
        let version = if fields[0] == "psb" { PsdVersion::Psb } else { PsdVersion::Psd };
        let depth: u16 = fields[1].parse().unwrap();
        let rect = PsdRect { top: 0, left: 0, bottom: 2, right: 3 };
        let child = PsdLayer { name: "A".into(), rect, planes: vec![PsdPlane { id: 0, data: vec![5; 6 * usize::from(depth / 8)] }], ..PsdLayer::default() };
        let layers = match fields[2] { "empty" => Vec::new(), "one" => vec![child], "group" => vec![PsdLayer { name: "G".into(), group: Some(PsdGroup { open: true, children: vec![child] }), ..PsdLayer::default() }], _ => unreachable!() };
        let resources = if fields[3] == "-" { Vec::new() } else { fields[3].split(',').map(|item| { let (name, length) = item.split_once(':').unwrap(); let name = match name { "abc" => b"abc".to_vec(), "utf8" => vec![0xc3, 0xa9], "repeat260" => vec![65; 260], _ => unreachable!() }; PsdResource { signature: *b"8BIM", id: 1000, name, data: vec![7; length.parse().unwrap()] } }).collect() };
        let blocks = if fields[5] == "-" { Vec::new() } else { fields[5].split(',').map(|item| { let (key, length) = item.split_once(':').unwrap(); PsdBlock::new(key.as_bytes().try_into().unwrap(), vec![7; length.parse().unwrap()]) }).collect() };
        let document = PsdDocument { version, width: 3, height: 2, depth, color_mode: PsdColorMode::Rgb, layers, resources, global_mask: vec![0; fields[4].parse().unwrap()], blocks, composite: vec![vec![0; 6 * usize::from(depth / 8)]; 3], ..PsdDocument::default() };
        let mut resources = PsdResourcesExtentPlan::new(&document.resources);
        while !resources.advance(1).unwrap().done {}
        let mut flat = Vec::new(); flatten(&document.layers, 0, &mut flat).unwrap();
        let mut info = PsdRawLayerInfoExtentPlan::new(flat.len(), document.merged_alpha, version).unwrap();
        for (index, entry) in flat.iter().enumerate() {
            let mut layer = PsdRawLayerExtentPlan::new(&entry.layer, depth, version, entry.section.map(|(kind, _)| kind)).unwrap();
            while !layer.advance(1).unwrap().done {}
            info.advance(index, layer.extent().unwrap(), 1).unwrap();
        }
        let mut mask = PsdRawLayerMaskExtentPlan::new(&document, flat.len(), info.extent().unwrap()).unwrap();
        while !mask.advance(1).unwrap().done {}
        let mut composite = PsdCompositeExtentPlan::new(&document, PsdCompression::Raw).unwrap();
        while !composite.advance(1).unwrap().done {}
        let layout = psd_raw_document_layout(&document, resources.extent().unwrap(), mask.extent().unwrap(), composite.extent().unwrap()).unwrap();
        assert_eq!([layout.resources_offset, layout.layer_mask_offset, layout.composite_offset, layout.total_bytes], [fields[6].parse::<u64>().unwrap(), fields[7].parse().unwrap(), fields[8].parse().unwrap(), fields[9].parse().unwrap()]);
        let output = encode_psd(&document, PsdEncodeOptions { layers: PsdCompression::Raw, composite: PsdCompression::Raw }, &mut |_| true).unwrap();
        assert_eq!(output.len() as u64, layout.total_bytes);
        assert_eq!(&output[..4], b"8BPS");
        assert_eq!(&output[26..30], &[0, 0, 0, 0]);
        let resources_length = u32::from_be_bytes(output[30..34].try_into().unwrap()) as u64;
        assert_eq!(layout.layer_mask_offset, layout.resources_offset + 4 + resources_length);
        let at = layout.layer_mask_offset as usize;
        let field = if version == PsdVersion::Psb { 8 } else { 4 };
        let mask_length = if field == 8 { u64::from_be_bytes(output[at..at + 8].try_into().unwrap()) } else { u64::from(u32::from_be_bytes(output[at..at + 4].try_into().unwrap())) };
        assert_eq!(layout.composite_offset, layout.layer_mask_offset + field as u64 + mask_length);
        assert_eq!(&output[layout.composite_offset as usize..layout.composite_offset as usize + 2], &[0, 0]);
    }
    assert!(raw_document_framing(u64::MAX, 4, 2).is_err());
    let document = PsdDocument { width: 1, height: 1, depth: 8, color_mode: PsdColorMode::Rgb, composite: vec![vec![0]; 3], ..PsdDocument::default() };
    let malformed = PsdResourcesExtent { body_bytes: 1, framed_bytes: 5 };
    let mask = PsdRawLayerMaskExtent { body_bytes: 8, padded_body_bytes: 8, framed_bytes: 12 };
    let composite = psd_composite_shape_extent(PsdCompositeShape { version: document.version, width: 1, height: 1, depth: 8, color_mode: PsdColorMode::Rgb, planes: 3 }, PsdCompression::Raw).unwrap();
    assert!(psd_raw_document_layout(&document, malformed, mask, composite).is_err());
}

#[test]
fn raw_layer_mask_extent_matches_actual_outer_section() {
    for line in include_str!("../🧪️tests/🧫️fixtures/layer-mask-extent.txt").lines() {
        let fields: Vec<_> = line.split('|').collect();
        let version = if fields[0] == "psb" { PsdVersion::Psb } else { PsdVersion::Psd };
        let depth: u16 = fields[1].parse().unwrap();
        let rect = PsdRect { top: 0, left: 0, bottom: 2, right: 3 };
        let child = PsdLayer { name: "A".into(), rect, planes: vec![PsdPlane { id: 0, data: vec![5; 6 * usize::from(depth / 8)] }], ..PsdLayer::default() };
        let layers = match fields[2] { "empty" => Vec::new(), "one" => vec![child], "group" => vec![PsdLayer { name: "G".into(), group: Some(PsdGroup { open: true, children: vec![child] }), ..PsdLayer::default() }], _ => unreachable!() };
        let mut flat = Vec::new();
        flatten(&layers, 0, &mut flat).unwrap();
        let mut info = PsdRawLayerInfoExtentPlan::new(flat.len(), false, version).unwrap();
        for (index, entry) in flat.iter().enumerate() {
            let mut layer = PsdRawLayerExtentPlan::new(&entry.layer, depth, version, entry.section.map(|(kind, _)| kind)).unwrap();
            while !layer.advance(1).unwrap().done {}
            info.advance(index, layer.extent().unwrap(), 1).unwrap();
        }
        let layer_count = flat.len();
        let info = info.extent().unwrap();
        drop(flat);
        let blocks = if fields[4] == "-" { Vec::new() } else { fields[4].split(',').map(|item| { let (key, length) = item.split_once(':').unwrap(); PsdBlock::new(key.as_bytes().try_into().unwrap(), vec![7; length.parse().unwrap()]) }).collect() };
        let document = PsdDocument { version, width: 3, height: 2, depth, color_mode: PsdColorMode::Rgb, layers, global_mask: vec![0; fields[3].parse().unwrap()], blocks, composite: vec![vec![0; 6 * usize::from(depth / 8)]; 3], ..PsdDocument::default() };
        let mut plan = PsdRawLayerMaskExtentPlan::new(&document, layer_count, info).unwrap();
        assert_eq!(plan.advance(0).unwrap().work, 0);
        while !plan.advance(1).unwrap().done {}
        let extent = plan.extent().unwrap();
        assert_eq!(extent.body_bytes, fields[5].parse::<u64>().unwrap());
        assert_eq!(extent.padded_body_bytes, fields[6].parse::<u64>().unwrap());
        assert_eq!(extent.framed_bytes, fields[7].parse::<u64>().unwrap());
        let output = encode_psd(&document, PsdEncodeOptions { layers: PsdCompression::Raw, composite: PsdCompression::Raw }, &mut |_| true).unwrap();
        let mut at = 26;
        for _ in 0..2 { let length = u32::from_be_bytes(output[at..at + 4].try_into().unwrap()) as usize; at += 4 + length; }
        let field = if version == PsdVersion::Psb { 8 } else { 4 };
        let length = if field == 8 { u64::from_be_bytes(output[at..at + 8].try_into().unwrap()) } else { u64::from(u32::from_be_bytes(output[at..at + 4].try_into().unwrap())) };
        assert_eq!(length, extent.padded_body_bytes);
        assert_eq!(field as u64 + length, extent.framed_bytes);
        let mut cancelled = PsdRawLayerMaskExtentPlan::new(&document, layer_count, info).unwrap();
        cancelled.cancel();
        assert_eq!(cancelled.advance(1).unwrap_err(), PsdError::Cancelled);
    }
    if let Ok(overflow) = usize::try_from(u64::from(u32::MAX) + 1) { assert!(global_mask_length(overflow).is_err()); }
}

#[test]
fn raw_direct_rows_match_buffered_planes_and_progress() {
    for line in include_str!("../🧪️tests/🧫️fixtures/composite-encode-planes.txt").lines() {
        let fields: Vec<_> = line.split('|').collect();
        let sample: usize = fields[0].parse().unwrap();
        let row: usize = fields[1].parse().unwrap();
        let planes: Vec<Vec<u8>> = fields[2].split(',').map(bytes).collect();
        for version in [PsdVersion::Psd, PsdVersion::Psb] {
            let total = planes.iter().map(Vec::len).sum::<usize>() as u64;
            let mut first_progress = Vec::new();
            let mut first = |progress: PsdProgress| { first_progress.push(progress.completed); true };
            let mut baseline = Writer { out: Vec::new(), version, sample, completed: 0, total, keep_going: &mut first };
            let mut expected = Vec::new();
            for plane in &planes { expected.extend(baseline.channel(plane, row, PsdCompression::Raw).unwrap().1); }
            let mut second_progress = Vec::new();
            let mut second = |progress: PsdProgress| { second_progress.push(progress.completed); true };
            let mut direct = Writer { out: Vec::new(), version, sample, completed: 0, total, keep_going: &mut second };
            for plane in &planes { direct.raw_rows(plane, row).unwrap(); }
            assert_eq!(direct.out, expected);
            assert_eq!(first_progress, second_progress);
            let mut buffered_stop = Vec::new();
            {
                let mut stop = |progress: PsdProgress| { buffered_stop.push(progress.completed); progress.completed < row as u64 };
                let mut cancelled = Writer { out: Vec::new(), version, sample, completed: 0, total, keep_going: &mut stop };
                assert_eq!(cancelled.channel(&planes[0], row, PsdCompression::Raw).unwrap_err(), PsdError::Cancelled);
            }
            let mut direct_stop = Vec::new();
            {
                let mut stop = |progress: PsdProgress| { direct_stop.push(progress.completed); progress.completed < row as u64 };
                let mut cancelled = Writer { out: Vec::new(), version, sample, completed: 0, total, keep_going: &mut stop };
                assert_eq!(cancelled.raw_rows(&planes[0], row).unwrap_err(), PsdError::Cancelled);
            }
            assert_eq!(buffered_stop, direct_stop);
            let mut go = |_: PsdProgress| true;
            let mut empty = Writer { out: Vec::new(), version, sample, completed: 0, total: 0, keep_going: &mut go };
            empty.raw_rows(&[], 0).unwrap();
            assert!(empty.out.is_empty());
        }
    }
}

#[test]
fn resource_extent_is_metered_and_matches_writer() {
    for line in include_str!("../🧪️tests/🧫️fixtures/resource-extent.txt").lines() {
        let fields: Vec<_> = line.split('|').collect();
        let version = if fields[0] == "psb" { PsdVersion::Psb } else { PsdVersion::Psd };
        let resources: Vec<_> = if fields[1] == "-" { Vec::new() } else { fields[1].split(',').map(|item| {
            let (name, length) = item.split_once(':').unwrap();
            let name = match name { "empty" => Vec::new(), "repeat260" => vec![65; 260], _ => bytes(name) };
            PsdResource { signature: *b"8BIM", id: 1000, name, data: vec![7; length.parse().unwrap()] }
        }).collect() };
        let mut plan = PsdResourcesExtentPlan::new(&resources);
        assert_eq!(plan.advance(0).unwrap().work, 0);
        while !plan.advance(1).unwrap().done {}
        let extent = plan.extent().unwrap();
        assert_eq!(extent.body_bytes, fields[2].parse::<u64>().unwrap());
        assert_eq!(extent.framed_bytes, fields[3].parse::<u64>().unwrap());
        let document = PsdDocument { version, width: 1, height: 1, depth: 8, color_mode: PsdColorMode::Rgb, resources, composite: vec![vec![0]; 3], ..PsdDocument::default() };
        let output = encode_psd(&document, PsdEncodeOptions { layers: PsdCompression::Raw, composite: PsdCompression::Raw }, &mut |_| true).unwrap();
        assert_eq!(u64::from(u32::from_be_bytes(output[30..34].try_into().unwrap())), extent.body_bytes);
        assert_eq!(4 + extent.body_bytes, extent.framed_bytes);
        let mut at = 34;
        for resource in &document.resources {
            assert_eq!(&output[at..at + 4], &resource.signature);
            assert_eq!(u16::from_be_bytes(output[at + 4..at + 6].try_into().unwrap()), resource.id);
            at += 6;
            let name = &resource.name[..resource.name.len().min(255)];
            assert_eq!(usize::from(output[at]), name.len()); at += 1;
            assert_eq!(&output[at..at + name.len()], name); at += name.len();
            if (name.len() + 1) % 2 != 0 { assert_eq!(output[at], 0); at += 1; }
            assert_eq!(u32::from_be_bytes(output[at..at + 4].try_into().unwrap()) as usize, resource.data.len()); at += 4;
            assert_eq!(&output[at..at + resource.data.len()], resource.data.as_slice()); at += resource.data.len();
            if resource.data.len() % 2 != 0 { assert_eq!(output[at], 0); at += 1; }
        }
        assert_eq!(at as u64, 34 + extent.body_bytes);
        for budget in [1, 3, 7] {
            let mut quoted = PsdResourcesExtentPlan::new(&document.resources);
            while !quoted.advance(1).unwrap().done {}
            let mut cursor = quoted.into_emitter().unwrap();
            let mut output_bytes = Vec::new();
            let mut chunk = [0x55; 5];
            assert_eq!(cursor.advance(&mut chunk, 0).unwrap().written_bytes, 0);
            assert_eq!(chunk, [0x55; 5]);
            loop {
                let progress = cursor.advance(&mut chunk, budget).unwrap();
                assert!(progress.written_bytes <= budget.min(chunk.len()));
                assert_eq!(progress.work, progress.written_bytes);
                output_bytes.extend_from_slice(&chunk[..progress.written_bytes]);
                assert_eq!(progress.total_written, output_bytes.len() as u64);
                assert_eq!(progress.total_bytes, extent.framed_bytes);
                if progress.done { break; }
            }
            assert_eq!(output_bytes, output[30..34 + extent.body_bytes as usize]);
        }
        let mut quoted = PsdResourcesExtentPlan::new(&document.resources);
        while !quoted.advance(1).unwrap().done {}
        let mut cancelled = quoted.into_emitter().unwrap();
        let mut chunk = [0; 1];
        assert_eq!(cancelled.advance(&mut chunk, 1).unwrap().written_bytes, 1);
        cancelled.cancel();
        assert_eq!(cancelled.advance(&mut chunk, 1).unwrap_err(), PsdError::Cancelled);
        let mut checkpoints = Vec::new();
        assert_eq!(encode_psd(&document, PsdEncodeOptions { layers: PsdCompression::Raw, composite: PsdCompression::Raw }, &mut |progress| { checkpoints.push((progress.completed, progress.done)); false }).unwrap_err(), PsdError::Cancelled);
        assert_eq!(checkpoints, vec![(0, false)]);
        if !document.resources.is_empty() {
            let mut cancelled = PsdResourcesExtentPlan::new(&document.resources);
            cancelled.cancel();
            assert_eq!(cancelled.advance(1).unwrap_err(), PsdError::Cancelled);
            assert!(matches!(cancelled.into_emitter(), Err(PsdError::Cancelled)));
        }
    }
    if let Ok(overflow) = usize::try_from(u64::from(u32::MAX) + 1) { assert!(resource_framing(0, overflow).is_err()); }
}

#[test]
fn raw_layer_info_matches_flattened_group_and_section_bytes() {
    for line in include_str!("../🧪️tests/🧫️fixtures/raw-layer-info.txt").lines() {
        let fields: Vec<_> = line.split('|').collect();
        let version = if fields[0] == "psb" { PsdVersion::Psb } else { PsdVersion::Psd };
        let merged = fields[2] == "true";
        let rect = PsdRect { top: 0, left: 0, bottom: 2, right: 3 };
        let child = PsdLayer { name: "A".into(), rect, planes: vec![PsdPlane { id: 0, data: vec![5; 6] }], ..PsdLayer::default() };
        let layers = if fields[1] == "empty" { Vec::new() } else { vec![PsdLayer { name: "G".into(), group: Some(PsdGroup { open: true, children: vec![child] }), ..PsdLayer::default() }] };
        let mut flat = Vec::new();
        flatten(&layers, 0, &mut flat).unwrap();
        assert_eq!(flat.len(), fields[3].parse::<usize>().unwrap());
        let mut plan = PsdRawLayerInfoExtentPlan::new(flat.len(), merged, version).unwrap();
        for (index, entry) in flat.iter().enumerate() {
            let mut layer = PsdRawLayerExtentPlan::new(&entry.layer, 8, version, entry.section.map(|(kind, _)| kind)).unwrap();
            while !layer.advance(1).unwrap().done {}
            assert_eq!(plan.advance(index, layer.extent().unwrap(), 0).unwrap().work, 0);
            assert_eq!(plan.advance(index, layer.extent().unwrap(), 1).unwrap().work, 1);
        }
        let extent = plan.extent().unwrap();
        assert_eq!(extent.signed_layer_count, if fields[4] == "none" { None } else { Some(fields[4].parse().unwrap()) });
        assert_eq!(extent.body_bytes, fields[5].parse::<u64>().unwrap());
        assert_eq!(extent.padded_body_bytes, fields[6].parse::<u64>().unwrap());
        assert_eq!(extent.framed_bytes, fields[7].parse::<u64>().unwrap());
        let mut go = |_: PsdProgress| true;
        let mut writer = Writer { out: Vec::new(), version, sample: 1, completed: 0, total: 0, keep_going: &mut go };
        writer.sized(version == PsdVersion::Psb, 4, |writer| if flat.is_empty() { Ok(()) } else { layer_info(writer, &flat, merged, PsdCompression::Raw) }).unwrap();
        assert_eq!(writer.out.len() as u64, extent.framed_bytes);
        if let Some(count) = extent.signed_layer_count { let at = if version == PsdVersion::Psb { 8 } else { 4 }; assert_eq!(i16::from_be_bytes(writer.out[at..at + 2].try_into().unwrap()), count); }
    }
}

#[test]
fn raw_layer_extent_matches_actual_record_and_channels() {
    for line in include_str!("../🧪️tests/🧫️fixtures/raw-layer-records.txt").lines() {
        let fields: Vec<_> = line.split('|').collect();
        let version = if fields[0] == "psb" { PsdVersion::Psb } else { PsdVersion::Psd };
        let rect = PsdRect { top: 0, left: 0, bottom: 2, right: 3 };
        let mask_rect = PsdRect { top: 0, left: 0, bottom: 1, right: 2 };
        let mask = if fields[2] == "none" { None } else { Some(PsdMask { rect: mask_rect, parameters: vec![0; fields[2].parse().unwrap()], ..PsdMask::default() }) };
        let blocks = if fields[5] == "-" { Vec::new() } else { fields[5].split(',').map(|item| { let (key, length) = item.split_once(':').unwrap(); PsdBlock::new(key.as_bytes().try_into().unwrap(), vec![7; length.parse().unwrap()]) }).collect() };
        let planes = fields[6].split(',').map(|item| { let (id, length) = item.split_once(':').unwrap(); PsdPlane { id: id.parse().unwrap(), data: vec![5; length.parse().unwrap()] } }).collect();
        let layer = PsdLayer { name: fields[1].into(), rect, mask, blending_ranges: vec![0; fields[3].parse().unwrap()], blocks, planes, ..PsdLayer::default() };
        let section = if fields[4] == "none" { None } else { Some(fields[4].parse::<u32>().unwrap()) };
        let mut plan = PsdRawLayerExtentPlan::new(&layer, 8, version, section).unwrap();
        assert_eq!(plan.advance(0).unwrap().work, 0);
        let mut turns = 0;
        while !plan.advance(1).unwrap().done { turns += 1; assert!(turns < 1000); }
        let extent = plan.extent().unwrap();
        assert_eq!(extent.record_bytes, fields[7].parse::<u64>().unwrap());
        assert_eq!(extent.channel_bytes, fields[8].parse::<u64>().unwrap());
        assert_eq!(extent.total_bytes, fields[9].parse::<u64>().unwrap());
        let flat = Flat { layer: std::borrow::Cow::Borrowed(&layer), section: section.map(|kind| (kind, PsdBlend::Normal)) };
        let mut go = |_: PsdProgress| true;
        let mut writer = Writer { out: Vec::new(), version, sample: 1, completed: 0, total: 0, keep_going: &mut go };
        layer_info(&mut writer, &[flat], false, PsdCompression::Raw).unwrap();
        assert_eq!(writer.out.len() as u64, extent.total_bytes + 2);
        let marker = section.map(|kind| if kind == 3 { PsdRawLayerSection::Divider } else { PsdRawLayerSection::Folder { open: kind == 1, blend: PsdBlend::Normal } });
        let channels = layer.planes.iter().map(|plane| psd_raw_layer_channel_extent(&layer, plane.id, plane.data.len(), 8, version).unwrap()).collect::<Vec<_>>();
        let bound = extent.record_bytes as usize;
        let mut record = Vec::with_capacity(bound);
        assert!(psd_raw_layer_record_into(&layer, version, 8, marker, &channels, &mut record, bound - 1).is_err());
        assert_eq!(psd_raw_layer_record_into(&layer, version, 8, marker, &channels, &mut record, bound).unwrap(), bound);
        assert_eq!(record, writer.out[2..2 + bound]);
        let mut borrowed = layer.clone();
        let name = std::mem::take(&mut borrowed.name);
        psd_raw_layer_record_into_named(&borrowed, &name, version, 8, marker, &channels, &mut record, bound).unwrap();
        assert_eq!(record, writer.out[2..2 + bound]);
        let mut cancelled = PsdRawLayerExtentPlan::new(&layer, 8, version, section).unwrap();
        cancelled.cancel();
        assert_eq!(cancelled.advance(1).unwrap_err(), PsdError::Cancelled);
    }
}

#[test]
fn layer_extra_extent_is_metered_and_matches_writer() {
    for line in include_str!("../🧪️tests/🧫️fixtures/layer-extra-extent.txt").lines() {
        let fields: Vec<_> = line.split('|').collect();
        let version = if fields[0] == "psb" { PsdVersion::Psb } else { PsdVersion::Psd };
        let name = if fields[1] == "repeat260" { "x".repeat(260) } else { fields[1].to_owned() };
        let mask = if fields[2] == "none" { None } else { Some(PsdMask { parameters: vec![0; fields[2].parse().unwrap()], ..PsdMask::default() }) };
        let blocks = if fields[5] == "-" { Vec::new() } else { fields[5].split(',').map(|item| { let (key, length) = item.split_once(':').unwrap(); PsdBlock::new(key.as_bytes().try_into().unwrap(), vec![7; length.parse().unwrap()]) }).collect() };
        let layer = PsdLayer { name, mask, blending_ranges: vec![0; fields[3].parse().unwrap()], blocks, ..PsdLayer::default() };
        let section = if fields[4] == "none" { None } else { Some(fields[4].parse::<u32>().unwrap()) };
        let mut plan = PsdLayerExtraExtentPlan::new(&layer, version, section).unwrap();
        assert_eq!(plan.advance(0).unwrap().work, 0);
        let mut turns = 0;
        while !plan.advance(1).unwrap().done { turns += 1; assert!(turns < 1000); }
        let extent = plan.extent().unwrap();
        assert_eq!(extent.body_bytes, fields[6].parse::<u64>().unwrap());
        assert_eq!(extent.framed_bytes, fields[7].parse::<u64>().unwrap());
        let flat = Flat { layer: std::borrow::Cow::Borrowed(&layer), section: section.map(|kind| (kind, PsdBlend::Normal)) };
        let mut go = |_: PsdProgress| true;
        let mut writer = Writer { out: Vec::new(), version, sample: 1, completed: 0, total: 0, keep_going: &mut go };
        layer_record(&mut writer, &flat.layer, &flat.layer.name, flat.section, std::iter::empty()).unwrap();
        assert_eq!(writer.out.len() as u64, 30 + extent.framed_bytes);
        assert_eq!(u64::from(u32::from_be_bytes(writer.out[30..34].try_into().unwrap())), extent.body_bytes);
        let mut cancelled = PsdLayerExtraExtentPlan::new(&layer, version, section).unwrap();
        cancelled.cancel();
        assert_eq!(cancelled.advance(1).unwrap_err(), PsdError::Cancelled);
    }
}

#[test]
fn raw_layer_channel_extent_matches_record_framing() {
    for line in include_str!("../🧪️tests/🧫️fixtures/raw-layer-channel.txt").lines() {
        let fields: Vec<_> = line.split('|').collect();
        let version = if fields[0] == "psb" { PsdVersion::Psb } else { PsdVersion::Psd };
        let depth: u16 = fields[1].parse().unwrap();
        let id: i16 = fields[2].parse().unwrap();
        let rect: Vec<i32> = fields[3].split(',').map(|value| value.parse().unwrap()).collect();
        let size = fields[4].parse::<u64>().unwrap();
        let Ok(size) = usize::try_from(size) else { continue };
        let rect = PsdRect { top: rect[0], left: rect[1], bottom: rect[2], right: rect[3] };
        let mask = if fields[7] == "mask" { Some(PsdMask { rect, ..PsdMask::default() }) } else { None };
        let layer = PsdLayer { rect, mask, ..PsdLayer::default() };
        let result = psd_raw_layer_channel_extent(&layer, id, size, depth, version);
        if matches!(fields[7], "ok" | "mask") {
            let extent = result.unwrap();
            assert_eq!(extent.channel_id, id);
            assert_eq!(extent.record_entry_bytes, fields[5].parse::<u8>().unwrap());
            assert_eq!(extent.channel_bytes, fields[6].parse::<u64>().unwrap());
        } else { assert!(result.is_err(), "{line}"); }
    }
}

#[test]
fn raw_layer_extent_matches_emitted_psd_and_psb_channel() {
    for version in [PsdVersion::Psd, PsdVersion::Psb] {
        let rect = PsdRect { top: 0, left: 0, bottom: 2, right: 3 };
        let plane = PsdPlane { id: -1, data: vec![0, 1, 2, 3, 4, 5] };
        let layer = PsdLayer { rect, planes: vec![plane], ..PsdLayer::default() };
        let extent = psd_raw_layer_channel_extent(&layer, -1, 6, 8, version).unwrap();
        let document = PsdDocument { version, width: 3, height: 2, depth: 8, color_mode: PsdColorMode::Rgb, layers: vec![layer], composite: vec![vec![0; 6]; 3], ..PsdDocument::default() };
        let output = encode_psd(&document, PsdEncodeOptions { layers: PsdCompression::Raw, composite: PsdCompression::Raw }, &mut |_| true).unwrap();
        let mut at = 26;
        for _ in 0..2 { let length = u32::from_be_bytes(output[at..at + 4].try_into().unwrap()) as usize; at += 4 + length; }
        let wide = version == PsdVersion::Psb;
        let field = if wide { 8 } else { 4 };
        at += field * 2 + 2 + 16;
        assert_eq!(u16::from_be_bytes(output[at..at + 2].try_into().unwrap()), 1);
        at += 2;
        assert_eq!(i16::from_be_bytes(output[at..at + 2].try_into().unwrap()), extent.channel_id);
        at += 2;
        let length = if wide { u64::from_be_bytes(output[at..at + 8].try_into().unwrap()) } else { u64::from(u32::from_be_bytes(output[at..at + 4].try_into().unwrap())) };
        assert_eq!(length, extent.channel_bytes);
        at += field + 12;
        let extra = u32::from_be_bytes(output[at..at + 4].try_into().unwrap()) as usize;
        at += 4 + extra;
        assert_eq!(&output[at..at + 8], &[0, 0, 0, 1, 2, 3, 4, 5]);
    }
}

#[test]
fn composite_extent_is_budgeted_and_matches_neutral_vectors() {
    for line in include_str!("../🧪️tests/🧫️fixtures/composite-extent.txt").lines() {
        let fields: Vec<_> = line.split('|').collect();
        let depth: u16 = fields[1].parse().unwrap();
        let width: u32 = fields[2].parse().unwrap();
        let height: u32 = fields[3].parse().unwrap();
        let count: usize = fields[4].parse().unwrap();
        let method = match fields[5] { "raw" => PsdCompression::Raw, "rle" => PsdCompression::Rle, "zip" => PsdCompression::Zip, _ => unreachable!() };
        let length = width as usize * height as usize * usize::from(depth / 8);
        let document = PsdDocument { version: if fields[0] == "psb" { PsdVersion::Psb } else { PsdVersion::Psd }, width, height, depth, color_mode: PsdColorMode::Rgb, composite: vec![vec![0; length]; count], ..PsdDocument::default() };
        let mut plan = PsdCompositeExtentPlan::new(&document, method).unwrap();
        assert_eq!(plan.advance(0).unwrap().checked_planes, 0);
        for expected in 1..=count { assert_eq!(plan.advance(1).unwrap().checked_planes, expected); }
        let extent = plan.extent().unwrap();
        assert_eq!(extent.exact_bytes, if fields[6] == "-" { None } else { Some(fields[6].parse().unwrap()) });
        assert_eq!(extent.maximum_bytes, Some(fields[7].parse().unwrap()));
        let encoded = encode_psd(&document, PsdEncodeOptions { layers: PsdCompression::Raw, composite: method }, &mut |_| true).unwrap();
        let mut at = 26;
        for _ in 0..2 { let size = u32::from_be_bytes(encoded[at..at + 4].try_into().unwrap()) as usize; at += 4 + size; }
        let wide = document.version == PsdVersion::Psb;
        let field = if wide { 8 } else { 4 };
        let size = if wide { u64::from_be_bytes(encoded[at..at + 8].try_into().unwrap()) as usize } else { u32::from_be_bytes(encoded[at..at + 4].try_into().unwrap()) as usize };
        at += field + size;
        let actual = (encoded.len() - at) as u64;
        assert!(actual <= extent.maximum_bytes.unwrap());
        if let Some(exact) = extent.exact_bytes { assert_eq!(actual, exact); }
        let mut cancelled = PsdCompositeExtentPlan::new(&document, method).unwrap();
        cancelled.cancel();
        assert_eq!(cancelled.advance(1).unwrap_err(), PsdError::Cancelled);
    }
}

#[test]
fn composite_planes_match_original_joined_zip_and_cancellation() {
    let mut go = |_: PsdProgress| true;
    let mut empty = Writer { out: Vec::new(), version: PsdVersion::Psd, sample: 1, completed: 0, total: 0, keep_going: &mut go };
    assert_eq!(empty.channel(&[], 0, PsdCompression::Zip).unwrap(), (Vec::new(), Vec::new()));
    for line in include_str!("../🧪️tests/🧫️fixtures/composite-encode-planes.txt").lines() {
        let fields: Vec<_> = line.split('|').collect();
        let sample: usize = fields[0].parse().unwrap();
        let row: usize = fields[1].parse().unwrap();
        let planes: Vec<Vec<u8>> = fields[2].split(',').map(bytes).collect();
        let joined = planes.concat();
        for compression in [PsdCompression::Zip, PsdCompression::ZipPrediction] {
            let mut predicted = Vec::new();
            let mut first_progress = Vec::new();
            for bytes in joined.chunks(row) {
                let start = predicted.len();
                predicted.extend_from_slice(bytes);
                if matches!(compression, PsdCompression::ZipPrediction) { predict(&mut predicted[start..], sample); }
                first_progress.push(predicted.len() as u64);
            }
            let expected = zlib(&predicted, &mut || { first_progress.push(joined.len() as u64); true }).unwrap();
            let mut second_progress = Vec::new();
            let mut second = |progress: PsdProgress| { second_progress.push(progress.completed); true };
            let mut split = Writer { out: Vec::new(), version: PsdVersion::Psd, sample, completed: 0, total: joined.len() as u64, keep_going: &mut second };
            assert_eq!(split.channel_planes(planes.iter().map(Vec::as_slice), row, compression).unwrap(), (Vec::new(), expected));
            assert_eq!(first_progress, second_progress);
            let mut stop = |progress: PsdProgress| progress.completed < row as u64;
            let mut cancelled = Writer { out: Vec::new(), version: PsdVersion::Psd, sample, completed: 0, total: joined.len() as u64, keep_going: &mut stop };
            assert_eq!(cancelled.channel_planes(planes.iter().map(Vec::as_slice), row, compression).unwrap_err(), PsdError::Cancelled);
        }
    }
}

#[test]
fn raw_rgb_frames_equal_the_complete_writer() {
    for line in include_str!("raw-rgb-frames.tsv").lines() {
        let fields = line.split('\t').collect::<Vec<_>>();
        let version = if fields[0] == "psd" { PsdVersion::Psd } else { PsdVersion::Psb };
        let alpha = fields[1] == "4";
        let layered = fields[2] == "1";
        let rect = PsdRect { top: 0, left: 0, bottom: 1, right: 3 };
        let composite = if alpha { vec![vec![31, 32, 33]; 4] } else { vec![vec![31, 32, 33]; 3] };
        let mut document = PsdDocument { version, width: 3, height: 1, depth: 8, color_mode: PsdColorMode::Rgb, merged_alpha: alpha, composite, ..PsdDocument::default() };
        if layered {
            document.layers.push(PsdLayer { name: "One".into(), rect, planes: vec![PsdPlane { id: 0, data: vec![1, 2, 3] }], ..PsdLayer::default() });
        }
        let mut records = Vec::new();
        let mut payload = Vec::new();
        for layer in &document.layers {
            let channel = psd_raw_layer_channel_extent(layer, 0, 3, 8, version).unwrap();
            records.reserve_exact(1024);
        psd_raw_layer_record_into(layer, version, 8, None, &[channel], &mut records, 1024).unwrap();
            payload.extend_from_slice(&[0, 0, 1, 2, 3]);
        }
        let frames = PsdRawRgbFrames::new(version, 3, 1, alpha, document.layers.len(), records.len() as u64, payload.len() as u64).unwrap();
        let expected = encode_psd(&document, PsdEncodeOptions { layers: PsdCompression::Raw, composite: PsdCompression::Raw }, &mut |_| true).unwrap();
        let mut emitted = frames.prefix().to_vec();
        emitted.extend_from_slice(&records);
        emitted.extend_from_slice(&payload);
        emitted.extend_from_slice(frames.before_composite());
        for plane in &document.composite { emitted.extend_from_slice(plane); }
        let hex = |bytes: &[u8]| bytes.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
        assert_eq!(hex(frames.prefix()), fields[3]);
        assert_eq!(hex(frames.before_composite()), fields[4]);
        assert_eq!(frames.total_bytes, fields[5].parse::<u64>().unwrap());
        assert_eq!(frames.total_bytes, emitted.len() as u64);
        assert_eq!(emitted, expected);
    }
}
