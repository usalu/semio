use super::{decode_clipboard_image_borrow, ClipboardContentBorrow, ClipboardUtf8Page};

#[test]
fn native_clipboard_page_decodes_exact_rgba() {
    let mut image = Vec::new();
    image.extend_from_slice(&1u32.to_le_bytes());
    image.extend_from_slice(&2u32.to_le_bytes());
    image.extend_from_slice(&[255, 0, 0, 255, 0, 255, 0, 255]);
    match decode_clipboard_image_borrow(&image).expect("RGBA clipboard page") {
        ClipboardContentBorrow::ImageRgba8 { width, height, bytes } => {
            assert_eq!((width, height), (1, 2));
            assert_eq!(bytes, [255, 0, 0, 255, 0, 255, 0, 255]);
        }
        ClipboardContentBorrow::Text(_) => panic!("image page decoded as text"),
    }
    image.pop();
    assert!(decode_clipboard_image_borrow(&image).is_none());
}

#[test]
fn native_clipboard_text_accepts_exact_utf8_across_payload_pages() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🔣️text-stream.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let chunks: Vec<Vec<u8>> = serde_json::from_value(case["chunks"].clone()).unwrap();
        let mut output = String::new();
        let mut decoder = ClipboardUtf8Page::default();
        let result = chunks.iter().try_for_each(|chunk| decoder.append(chunk, &mut output)).and_then(|_| decoder.finish());
        assert_eq!(result.map(|_| output).ok().as_deref(), case["text"].as_str());
    }
}
