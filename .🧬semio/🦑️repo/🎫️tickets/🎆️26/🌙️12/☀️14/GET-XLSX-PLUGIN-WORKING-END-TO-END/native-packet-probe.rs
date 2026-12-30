extern crate self as semio_framework_value;
extern crate self as semio_framework_pack_json;
use std::{fmt, io::{self, Read}};
#[macro_export]
macro_rules! artifact_retire_leaf { ($($token:tt)*) => {} }

#[derive(Debug)]
enum JsonError {
    InvalidNumber(usize), UnexpectedByte { found: u8, offset: usize }, InvalidUnicodeEscape(usize),
    UnexpectedEof, InvalidUtf8, UnpairedSurrogate(usize), InvalidEscape(usize),
    ControlCharacterInString { byte: u8, offset: usize },
}
impl fmt::Display for JsonError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result { write!(out, "{self:?}") }
}
trait JsonReadSource {
    fn byte_len(&self) -> usize;
    fn byte_at(&self, index: usize) -> Option<u8>;
}
impl JsonReadSource for str {
    fn byte_len(&self) -> usize { self.len() }
    fn byte_at(&self, index: usize) -> Option<u8> { self.as_bytes().get(index).copied() }
}
mod borrowed_read_source { use super::*; __BORROWED__ }
#[path = __NUMBER__]
mod number;
use number::Number;
#[path = __LEXER__]
mod lexer;
use lexer::{Lexer, Token};
fn json_character(lexer: &mut Lexer<'_>) -> Result<Option<char>, JsonError> {
    borrowed_read_source::json_character(lexer.input, &mut lexer.pos)
}

const CLIPBOARD_TEXT_MAX_BYTES: usize = 1_048_576;
const MAX_CELLS: usize = 16_384;
const XLSX_MAX_COLUMN: u32 = 16_383;
const XLSX_MAX_ROW: u32 = 1_048_576;
type ClipboardError = String;
fn invalid(message: impl fmt::Display) -> ClipboardError { message.to_string() }
enum XlsxCellValue { Number(f64), Empty, Boolean(bool), InlineString(String), Error(String), Formula { expr: String, cached: Option<Box<XlsxCellValue>> } }
struct ArrayPacket { top: u32, left: u32, bottom: u32, right: u32, formula: String }
#[path = __PACKET__]
mod clipboard;

fn hex(text: &str) { for byte in text.bytes() { print!("{byte:02x}"); } }
fn main() {
    let mut bytes = Vec::new();
    io::stdin().read_to_end(&mut bytes).unwrap();
    match clipboard::decode(&bytes) {
        Err(error) => println!("!{error}"),
        Ok(packet) => {
            println!("{} {} {} {} {}", packet.rows.len(), packet.rows[0].len(), packet.origin.0, packet.origin.1, packet.arrays.len());
            for row in packet.rows {
                for (index, cell) in row.into_iter().enumerate() {
                    if index != 0 { print!("\t"); }
                    match cell {
                        XlsxCellValue::Number(value) => print!("d{value}"),
                        XlsxCellValue::Empty => print!("n"),
                        XlsxCellValue::Boolean(value) => print!("b{}", u8::from(value)),
                        XlsxCellValue::InlineString(text) => { print!("s"); hex(&text); }
                        XlsxCellValue::Error(text) => { print!("e"); hex(&text); }
                        XlsxCellValue::Formula { expr, cached: None } => { print!("f"); hex(&expr); }
                        XlsxCellValue::Formula { cached: Some(_), .. } => panic!("native copy must clear cached formula results"),
                    }
                }
                println!();
            }
        }
    }
}
