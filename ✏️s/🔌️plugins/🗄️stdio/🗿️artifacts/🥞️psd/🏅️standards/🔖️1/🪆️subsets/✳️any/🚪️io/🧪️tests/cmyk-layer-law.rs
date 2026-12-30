//! 🧪️ Verifies CMYK channel identity before a layer can be read as RGB.
use super::*;

fn document(version: u16, depth: u16, section: u32, planes: &[(i16, u16)]) -> Vec<u8> {
    fn length(out: &mut Vec<u8>, value: usize, version: u16) {
        if version == 2 {
            out.extend_from_slice(&(value as u64).to_be_bytes());
        } else {
            out.extend_from_slice(&(value as u32).to_be_bytes());
        }
    }

    let sample = usize::from(depth / 8);
    let mut extra = vec![0; 8];
    extra.extend_from_slice(&[1, b'P', 0, 0]);
    if section != 0 {
        extra.extend_from_slice(b"8BIMlsct");
        extra.extend_from_slice(&4_u32.to_be_bytes());
        extra.extend_from_slice(&section.to_be_bytes());
    }

    let mut info = 1_i16.to_be_bytes().to_vec();
    for bound in [0_i32, 0, 1, 1] {
        info.extend_from_slice(&bound.to_be_bytes());
    }
    info.extend_from_slice(&(planes.len() as u16).to_be_bytes());
    for (id, _) in planes {
        info.extend_from_slice(&id.to_be_bytes());
        length(&mut info, 2 + sample, version);
    }
    info.extend_from_slice(b"8BIMnorm");
    info.extend_from_slice(&[255, 0, 0, 0]);
    length(&mut info, extra.len(), 1);
    info.extend_from_slice(&extra);
    for (_, value) in planes {
        info.extend_from_slice(&[0, 0]);
        info.extend_from_slice(&value.to_be_bytes()[2 - sample..]);
    }

    let mut layers = Vec::new();
    length(&mut layers, info.len(), version);
    layers.extend_from_slice(&info);
    layers.extend_from_slice(&[0; 4]);
    let mut bytes = b"8BPS".to_vec();
    bytes.extend_from_slice(&version.to_be_bytes());
    bytes.extend_from_slice(&[0; 6]);
    bytes.extend_from_slice(&4_u16.to_be_bytes());
    bytes.extend_from_slice(&1_u32.to_be_bytes());
    bytes.extend_from_slice(&1_u32.to_be_bytes());
    bytes.extend_from_slice(&depth.to_be_bytes());
    bytes.extend_from_slice(&4_u16.to_be_bytes());
    bytes.extend_from_slice(&[0; 8]);
    length(&mut bytes, layers.len(), version);
    bytes.extend_from_slice(&layers);
    bytes.extend_from_slice(&[0, 0]);
    bytes.resize(bytes.len() + 4 * sample, 255);
    bytes
}

fn channels(spec: &str) -> Vec<(i16, u16)> {
    if spec == "-" {
        return Vec::new();
    }
    spec.split(',')
        .map(|pair| {
            let (id, value) = pair.split_once(':').unwrap();
            (id.parse().unwrap(), value.parse().unwrap())
        })
        .collect()
}

#[test]
fn incomplete_cmyk_plates_never_become_mislabelled_rgb() {
    for line in include_str!("🧫️fixtures/cmyk-layer-plates.txt").lines() {
        let fields: Vec<_> = line.split('|').collect();
        let depth = fields[2].parse::<u16>().unwrap();
        let bytes = document(fields[1].parse().unwrap(), depth, fields[3].parse().unwrap(), &channels(fields[4]));
        let result = read(&bytes);
        if fields[5] == "refuse" {
            let error = result.unwrap_err();
            assert_eq!(error, PsdError::IncompleteCmykLayer, "{}", fields[0]);
            assert_eq!(error.code(), "psd.malformed.cmyk-layer-plates");
            for language in [PsdLanguage::En, PsdLanguage::De] {
                assert!(error.message(language).contains("CMYK"));
            }
            assert_ne!(error.message(PsdLanguage::En), error.message(PsdLanguage::De));
            let limits = PsdLimits { composite_only: true, ..PsdLimits::default() };
            let (document, _) = decode_psd(&bytes, limits, &mut |_| true).unwrap();
            assert!(document.layers.is_empty(), "{}", fields[0]);
            assert_eq!(document.composite, vec![vec![255; usize::from(depth / 8)]; 3], "{}", fields[0]);
            continue;
        }
        let (document, _) = result.unwrap_or_else(|error| panic!("{}: {error:?}", fields[0]));
        let mut actual: Vec<_> = document.layers[0]
            .planes
            .iter()
            .map(|plane| {
                let value = if depth == 8 { u16::from(plane.data[0]) } else { u16::from_be_bytes(plane.data[..2].try_into().unwrap()) };
                (plane.id, value)
            })
            .collect();
        let mut expected = channels(fields[5]);
        actual.sort_unstable();
        expected.sort_unstable();
        assert_eq!(actual, expected, "{}", fields[0]);
    }
}
