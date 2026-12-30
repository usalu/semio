//! 🧪️ Cross-language PSD section-divider precedence law.
use super::*;

fn divider_fixture_document(spec: &str, version: u16) -> Vec<u8> {
    fn block(out: &mut Vec<u8>, key: &[u8], data: &[u8]) {
        out.extend_from_slice(b"8BIM"); out.extend_from_slice(key); out.extend_from_slice(&(data.len() as u32).to_be_bytes()); out.extend_from_slice(data);
        if data.len() & 1 != 0 { out.push(0) }
    }
    let specs: Vec<_> = if spec.is_empty() { Vec::new() } else { spec.split(';').collect() };
    let mut info = (specs.len() as i16).to_be_bytes().to_vec();
    for spec in specs {
    let mut extra = vec![0; 8]; extra.extend_from_slice(&[5, b'L', b'a', b'y', b'e', b'r', 0, 0]);
    for divider in spec.split(',') {
        let fields: Vec<_> = divider.split(':').collect(); let section: u32 = fields[1].parse().unwrap();
        let mut data = section.to_be_bytes().to_vec();
        if fields[2] != "-" { data.extend_from_slice(fields[3].as_bytes()); for pair in fields[2].as_bytes().chunks_exact(2) { data.push(u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()) } }
        block(&mut extra, fields[0].as_bytes(), &data);
    }
    let mut unicode = 5_u32.to_be_bytes().to_vec(); for unit in "Final".encode_utf16() { unicode.extend_from_slice(&unit.to_be_bytes()) } block(&mut extra, b"luni", &unicode);
    let mut layer = vec![0; 16]; layer.extend_from_slice(&0_u16.to_be_bytes()); layer.extend_from_slice(b"8BIMnorm"); layer.extend_from_slice(&[255,0,0,0]); layer.extend_from_slice(&(extra.len() as u32).to_be_bytes()); layer.extend_from_slice(&extra);
    info.extend_from_slice(&layer);
    }
    let mut layer_section = Vec::new(); if version == 2 { layer_section.extend_from_slice(&(info.len() as u64).to_be_bytes()) } else { layer_section.extend_from_slice(&(info.len() as u32).to_be_bytes()) } layer_section.extend_from_slice(&info); layer_section.extend_from_slice(&0_u32.to_be_bytes());
    let mut bytes = b"8BPS".to_vec(); bytes.extend_from_slice(&version.to_be_bytes()); bytes.extend_from_slice(&[0;6]); bytes.extend_from_slice(&3_u16.to_be_bytes()); bytes.extend_from_slice(&1_u32.to_be_bytes()); bytes.extend_from_slice(&1_u32.to_be_bytes()); bytes.extend_from_slice(&8_u16.to_be_bytes()); bytes.extend_from_slice(&3_u16.to_be_bytes());
    bytes.extend_from_slice(&0_u32.to_be_bytes()); bytes.extend_from_slice(&0_u32.to_be_bytes()); if version == 2 { bytes.extend_from_slice(&(layer_section.len() as u64).to_be_bytes()) } else { bytes.extend_from_slice(&(layer_section.len() as u32).to_be_bytes()) } bytes.extend_from_slice(&layer_section); bytes.extend_from_slice(&0_u16.to_be_bytes()); bytes.extend_from_slice(&[11,22,33]); bytes
}

#[test]
fn conflicting_section_dividers_are_noticed_without_changing_last_precedence() {
    for line in include_str!("🧫️fixtures/section-dividers.txt").lines() {
        let fields: Vec<_> = line.split('|').collect(); let section: u32 = fields[2].parse().unwrap();
        let expected_blend: Vec<u8> = fields[3].as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()).collect();
        let version = fields.get(5).map_or(1, |value| value.parse::<u16>().unwrap());
        let (document, notices) = read(&divider_fixture_document(fields[1], version)).unwrap_or_else(|error| panic!("{}: {error:?}", fields[0]));
        assert_eq!(document.version, if version == 2 { PsdVersion::Psb } else { PsdVersion::Psd }, "{}", fields[0]);
        let layer = document.layers.first().unwrap_or_else(|| panic!("{}: no layer", fields[0])); assert_eq!(layer.name, "Final", "{}", fields[0]);
        assert_eq!(layer.blend.key().as_slice(), expected_blend, "{}", fields[0]);
        assert_eq!(layer.group.as_ref().map(|group| group.open), match section { 0 => None, 1 => Some(true), 2 => Some(false), _ => panic!("fixture section") }, "{}", fields[0]);
        let matching: Vec<_> = notices.iter().filter(|notice| notice.code == "psd.read.conflicting-section-dividers").collect();
        assert_eq!(matching.len(), fields[4].parse::<usize>().unwrap(), "{}", fields[0]);
        for notice in matching { assert_eq!(notice.detail, "Final"); assert!(!notice.message(PsdLanguage::En).is_empty()); assert!(!notice.message(PsdLanguage::De).is_empty()); assert_ne!(notice.message(PsdLanguage::En), notice.message(PsdLanguage::De)); }
    }
}

#[test]
fn strict_topology_follows_neutral_cases() {
    for line in include_str!("🧫️fixtures/strict-topology.txt").lines() {
        let fields: Vec<_> = line.split('|').collect();
        let spec = if fields[2] == "-" { String::new() } else { fields[2].split(',').map(|s| s.split('+').map(|n| format!("lsct:{n}:-:8BIM")).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join(";") };
        let bytes = divider_fixture_document(&spec, fields[1].parse().unwrap());
        let mut limits = PsdLimits::default(); limits.composite_only = fields[5] == "1";
        let mut decoder = PsdDecoder::new(&bytes, limits).unwrap();
        assert!(decoder.strict_topology(32).is_err(), "{}", fields[0]);
        while !decoder.step(1024).unwrap().done {}
        let depth = fields[3].parse().unwrap();
        if fields[7] == "unavailable" { assert!(decoder.strict_topology(depth).is_err(), "{}", fields[0]); continue }
        let mut topology = decoder.strict_topology(depth).unwrap();
        if fields[2] != "-" { assert_eq!(topology.step(0).work, 0, "{}", fields[0]); }
        let cancel_at: Option<usize> = fields[4].parse().ok();
        let mut events = Vec::new();
        let status = loop {
            if cancel_at == Some(events.len()) { topology.cancel(); assert!(!topology.complete()); break "cancelled" }
            let turn = topology.step(1);
            if turn.result.is_err() { break "error" }
            if let Some(event) = turn.event { events.push(match event {
                PsdTopologyEvent::BeginGroup { depth } => format!("B{depth}"),
                PsdTopologyEvent::Layer { depth, .. } => format!("L{depth}"),
                PsdTopologyEvent::EndGroup { depth, open, .. } => format!("E{depth}{}", if open { 'o' } else { 'c' }),
            }); }
            if turn.done && cancel_at != Some(events.len()) { break "complete" }
        };
        assert_eq!(status, fields[7], "{}", fields[0]);
        assert_eq!(if events.is_empty() { "-".to_owned() } else { events.join(",") }, fields[6], "{}", fields[0]);
        assert_eq!(topology.complete(), status == "complete", "{}", fields[0]);
    }
}

#[test]
fn rle_composite_plane_offsets_follow_psd_and_psb_count_tables() {
    for version in [1_u16, 2] {
        let mut bytes = divider_fixture_document("lsct:0:-:8BIM", version);
        bytes.truncate(bytes.len() - 5);
        bytes.extend_from_slice(&1_u16.to_be_bytes());
        for _ in 0..3 {
            if version == 1 { bytes.extend_from_slice(&2_u16.to_be_bytes()) } else { bytes.extend_from_slice(&2_u32.to_be_bytes()) }
        }
        bytes.extend_from_slice(&[0, 11, 0, 22, 0, 33]);
        let (document, _) = read(&bytes).unwrap();
        assert_eq!(document.composite, vec![vec![11], vec![22], vec![33]]);
    }
}

#[test]
fn zip_empty_prefix_yields_and_decoder_can_cancel() {
    let fields: Vec<_> = include_str!("🧫️fixtures/zlib-turns.txt").lines().next().unwrap().split('|').collect();
    let stream: Vec<_> = fields[1].as_bytes().chunks_exact(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap()).collect();
    let mut bytes = divider_fixture_document("lsct:0:-:8BIM", 1); bytes.truncate(bytes.len() - 5);
    bytes.extend_from_slice(&2_u16.to_be_bytes()); bytes.extend_from_slice(&stream);
    let mut decoder = PsdDecoder::new(&bytes, PsdLimits::default()).unwrap();
    for _ in 0..16 { let progress = decoder.step(1).unwrap(); assert!(!progress.done); assert_eq!(progress.completed, 0); }
    decoder.cancel(); assert!(matches!(decoder.step(1), Err(PsdError::Cancelled)));
}

