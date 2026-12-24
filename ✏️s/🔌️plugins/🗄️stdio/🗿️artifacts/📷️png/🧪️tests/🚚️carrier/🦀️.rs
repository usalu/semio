use semio_s_artifact_stdio_contract::carrier::laws;

const DEMO: &[u8] = include_bytes!("../../🏅️standards/🔖️1.2/🪆️subsets/✳️any/📚️examples/🎬️demo/🖼️assets/🖼️.png");

fn pixels(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().unwrap();
    let mut buffer = vec![0; reader.output_buffer_size().unwrap()];
    let frame = reader.next_frame(&mut buffer).unwrap();
    buffer.truncate(frame.buffer_size());
    (frame.width, frame.height, buffer)
}

#[test]
fn a_real_png_file_travels_through_both_carrier_edges() {
    let written = laws::round_trip::<crate::PngCarrier>(DEMO, &[0, 8, 33, DEMO.len() / 2, DEMO.len() - 1]);
    assert_eq!(pixels(&written), pixels(DEMO));
}
