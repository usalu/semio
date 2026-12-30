extern crate self as serde_json;
use std::io::{self, Write};

const CLIPBOARD_TEXT_MAX_BYTES: usize = 1_048_576;
type ClipboardError = String;
fn invalid(message: impl std::fmt::Display) -> ClipboardError { message.to_string() }
enum XlsxCellValue { Number(f64), Empty, Boolean(bool), InlineString(String), SharedString(usize), Error(String), Formula { expr: String, cached: Option<Box<XlsxCellValue>> } }

trait Json {
    fn write_json(&self, out: &mut impl Write) -> io::Result<()>;
}
impl Json for str {
    fn write_json(&self, out: &mut impl Write) -> io::Result<()> {
        out.write_all(b"\"")?;
        for character in self.chars() {
            match character {
                '"' => out.write_all(b"\\\"")?,
                '\\' => out.write_all(b"\\\\")?,
                c if c < '\u{20}' => write!(out, "\\u{:04x}", c as u32)?,
                c => out.write_all(c.encode_utf8(&mut [0; 4]).as_bytes())?,
            }
        }
        out.write_all(b"\"")
    }
}
impl Json for f64 { fn write_json(&self, out: &mut impl Write) -> io::Result<()> { write!(out, "{self}") } }
impl Json for bool { fn write_json(&self, out: &mut impl Write) -> io::Result<()> { write!(out, "{self}") } }
impl Json for u32 { fn write_json(&self, out: &mut impl Write) -> io::Result<()> { write!(out, "{self}") } }
fn to_writer(mut out: impl Write, value: &(impl Json + ?Sized)) -> io::Result<()> { value.write_json(&mut out) }

#[path = __OWNER__]
mod clipboard;
use clipboard::PacketWriter;

fn main() {
    let mut packet = PacketWriter::default();
    let prefix = vec![b'x'; CLIPBOARD_TEXT_MAX_BYTES - 1];
    packet.frame(&prefix[..16]).unwrap();
    packet.frame(&prefix[16..]).unwrap();
    assert!(packet.write(&[b'x', b'y']).is_err());
    packet.frame(b"z").unwrap();
    assert!(packet.frame(b"next").is_err());
    let bytes = packet.finish();
    assert_eq!(bytes.len(), CLIPBOARD_TEXT_MAX_BYTES);
    assert!(bytes.capacity() <= CLIPBOARD_TEXT_MAX_BYTES);
    assert_eq!(bytes.last(), Some(&b'z'));

    let expression = XlsxCellValue::Formula { expr: format!("\"{}\"", "a".repeat(8190)), cached: None };
    let mut packet = PacketWriter::default();
    packet.frame(b"[").unwrap();
    let mut admitted = 0;
    for _ in 0..130 {
        if packet.cell(&expression, &[]).is_err() { break; }
        packet.frame(b",").unwrap();
        admitted += 1;
    }
    assert!(admitted > 100 && admitted < 130);
    assert!(packet.finish().capacity() <= CLIPBOARD_TEXT_MAX_BYTES);

    let mut packet = PacketWriter::default();
    packet.frame(b"{\"arrays\":[").unwrap();
    packet.array([0, 0, 1, 0], "B19*2").unwrap();
    packet.frame(b"],\"cells\":[[").unwrap();
    packet.cell(&XlsxCellValue::Formula { expr: "B19*2".into(), cached: None }, &[]).unwrap();
    packet.frame(b",").unwrap();
    packet.cell(&XlsxCellValue::SharedString(0), &["A\t\"é\r\n\0".into()]).unwrap();
    packet.frame(b",").unwrap();
    packet.cell(&XlsxCellValue::Number(-17.25), &[]).unwrap();
    packet.frame(b"],[24,true,null]],\"column\":2,\"row\":19,\"sheet\":").unwrap();
    packet.string("Sheet1").unwrap();
    packet.frame(b"}").unwrap();
    println!("{}", String::from_utf8(packet.finish()).unwrap());
}
