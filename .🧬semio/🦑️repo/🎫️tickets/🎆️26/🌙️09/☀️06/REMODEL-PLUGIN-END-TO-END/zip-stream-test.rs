#[path = "../../../../../../../🧰️framework/🔨️modules/🗜️deflate/🎒️zip/🧵️stream/🦀️.rs"]
mod stream;

#[test]
fn stream_records_and_guards() {
    let mut stream = stream::StoredZipStream::default();
    assert!(stream.write_chunk(b"bad").is_err());
    let mut bytes = stream.begin_entry("Zeichnung-ü.png").unwrap();
    assert!(stream.begin_entry("other").is_err());
    bytes.extend(stream.write_chunk(b"1234").unwrap());
    bytes.extend(stream.write_chunk(b"56789").unwrap());
    bytes.extend(stream.end_entry().unwrap());
    while let Some(part) = stream.finish_one().unwrap() { bytes.extend(part); }
    assert_eq!(stream.finish_one().unwrap(), None);
    assert!(stream.begin_entry("later").is_err());
    let desc = 30 + "Zeichnung-ü.png".len() + 9;
    assert_eq!(&bytes[desc..desc + 8], &[0x50, 0x4b, 0x07, 0x08, 0x26, 0x39, 0xf4, 0xcb]);
    assert_eq!(bytes.len(), 22 + 30 + 16 + 46 + 2 * "Zeichnung-ü.png".len() + 9);
    std::fs::write(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/native.zip", bytes).unwrap();
}
