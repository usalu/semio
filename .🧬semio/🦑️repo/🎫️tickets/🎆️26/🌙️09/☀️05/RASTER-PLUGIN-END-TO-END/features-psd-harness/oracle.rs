use psd::*;
fn main() {
    let folder = std::env::args().nth(1).unwrap();
    let (w, h) = (37_u32, 23_u32);
    for (version, ext) in [(PsdVersion::Psd, "psd"), (PsdVersion::Psb, "psb")] {
        for depth in [8_u16, 16] {
            for (mode, name, alpha) in [(PsdColorMode::Rgb, "rgb", false), (PsdColorMode::Rgb, "rgba", true), (PsdColorMode::Grayscale, "gray", false)] {
                let sample = usize::from(depth / 8);
                let channels = mode.channels() + usize::from(alpha);
                let plane = |k: usize| -> Vec<u8> {
                    (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).flat_map(|(x, y)| {
                        let value = if k == 3 { 255 } else { ((x / 3 * 17 + y * 5 + k as u32 * 70) % 256) as u8 };
                        std::iter::repeat(value).take(sample)
                    }).collect()
                };
                let composite: Vec<Vec<u8>> = (0..channels).map(plane).collect();
                let layer = PsdLayer { name: "Ebene Ä".into(), rect: PsdRect { top: 0, left: 0, bottom: h as i32, right: w as i32 }, planes: (0..mode.channels()).map(|k| PsdPlane { id: k as i16, data: plane(k) }).collect(), ..PsdLayer::default() };
                let group = PsdLayer { name: "Group".into(), blend: PsdBlend::PassThrough, group: Some(PsdGroup { open: true, children: vec![layer] }), ..PsdLayer::default() };
                let document = PsdDocument { version, width: w, height: h, depth, color_mode: mode, source_color_mode: mode, layers: vec![group], merged_alpha: alpha, composite, ..PsdDocument::default() };
                for method in PsdCompression::ALL {
                    let bytes = encode_psd(&document, PsdEncodeOptions { layers: method, composite: method }, &mut |_| true).unwrap();
                    std::fs::write(format!("{folder}/{name}{depth}-{}.{ext}", method.code()), bytes).unwrap();
                }
            }
        }
    }
}
