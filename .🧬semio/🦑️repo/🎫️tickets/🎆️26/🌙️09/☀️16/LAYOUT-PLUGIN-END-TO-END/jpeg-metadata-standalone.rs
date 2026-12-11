#[path = "../../../../../../../✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import-job/🖼️jpeg-metadata.rs"] mod jpeg;
fn main() {
    let source = include_bytes!("🗑️generated/jpeg-stream-fixture.jpg");
    for size in [1,3,4096] {
        let mut parser = jpeg::JpegMetadata::new();
        let result = source[2..].chunks(size).map(|part| parser.advance(part)).find(|result| *result != jpeg::Result::More);
        assert_eq!(result, Some(jpeg::Result::Image { width: 1, height: 1 }));
    }
    assert_eq!(jpeg::JpegMetadata::new().advance(&[255, 225, 0, 1]), jpeg::Result::Invalid);
    assert_eq!(jpeg::JpegMetadata::new().advance(&[255, 218]), jpeg::Result::Invalid);
    assert_eq!(jpeg::JpegMetadata::new().advance(&[255, 192, 0, 7, 8, 0, 0, 0, 1]), jpeg::Result::Invalid);
    println!("Actual Layout Rust JPEG parser passed standalone fixture.");
}
