#[derive(Clone, Copy)]
enum PdfColorSpace { DeviceGray, DeviceRgb, DeviceCmyk }
struct PdfSnapshot;
fn inspector_colour(snapshot: &PdfSnapshot, values: &[f64], rgb: impl Fn(&PdfSnapshot, &PdfColorSpace, &[f64]) -> Option<[f64; 3]>) -> Option<[f64; 3]> {
    let space = match values.len() {
        0 => return Some([0.0; 3]),
        1 => PdfColorSpace::DeviceGray,
        3 => PdfColorSpace::DeviceRgb,
        4 => PdfColorSpace::DeviceCmyk,
        _ => return None,
    };
    rgb(snapshot, &space, values)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn routes_pdf_colour_space() {
        let snapshot = PdfSnapshot;
        let rgb = |_: &PdfSnapshot, space: &PdfColorSpace, values: &[f64]| match space {
            PdfColorSpace::DeviceGray => Some([values[0]; 3]),
            PdfColorSpace::DeviceRgb => Some([values[0], values[1], values[2]]),
            PdfColorSpace::DeviceCmyk => Some([0.1, 0.2, 0.3]),
        };
        assert_eq!(inspector_colour(&snapshot, &[0.5], rgb), Some([0.5; 3]));
        assert_eq!(inspector_colour(&snapshot, &[0.2, 0.4, 0.6], rgb), Some([0.2, 0.4, 0.6]));
        assert_eq!(inspector_colour(&snapshot, &[0.1, 0.2, 0.3, 0.4], rgb), Some([0.1, 0.2, 0.3]));
        assert_eq!(inspector_colour(&snapshot, &[0.1, 0.2], rgb), None);
    }
}
