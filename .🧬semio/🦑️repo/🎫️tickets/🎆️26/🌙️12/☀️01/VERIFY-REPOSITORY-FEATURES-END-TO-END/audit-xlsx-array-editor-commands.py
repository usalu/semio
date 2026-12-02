"""🎯 Compile and exercise the live XLSX cell command transport."""

import os
from pathlib import Path
import re
import subprocess


ROOT = Path(__file__).resolve().parent
EDITOR = Path.cwd() / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🦀️.rs"
STUBS = r'''
mod protocol {
    #[derive(Debug)]
    pub enum ProtocolError { Malformed { what: &'static str, offset: u64, detail: String } }
    pub trait OpBinary: Sized { fn encode_op(&self) -> Result<Vec<u8>, ProtocolError>; fn decode_op(bytes: &[u8]) -> Result<Self, ProtocolError>; }
}
mod store {
    pub mod pack_rt {
        pub const OP_BINARY_FORMAT: u8 = 3;
        pub fn write_varint_u64(out: &mut Vec<u8>, mut n: u64) {
            while n >= 128 { out.push((n as u8 & 127) | 128); n >>= 7; }
            out.push(n as u8);
        }
    }
    pub struct ByteReader<'a> { bytes: &'a [u8], position: usize }
    impl<'a> ByteReader<'a> {
        pub fn new(bytes: &'a [u8]) -> Self { Self { bytes, position: 0 } }
        pub fn position(&self) -> usize { self.position }
        pub fn read_bytes(&mut self, length: usize) -> Result<&'a [u8], &'static str> {
            let end = self.position.checked_add(length).ok_or("length overflow")?;
            let result = self.bytes.get(self.position..end).ok_or("unexpected end")?;
            self.position = end;
            Ok(result)
        }
        pub fn read_u8(&mut self) -> Result<u8, &'static str> { Ok(self.read_bytes(1)?[0]) }
        pub fn read_varint_u64(&mut self) -> Result<u64, &'static str> {
            let mut n = 0;
            for shift in (0..64).step_by(7) {
                let b = self.read_u8()?;
                n |= u64::from(b & 127) << shift;
                if b < 128 { return Ok(n); }
            }
            Err("varint overflow")
        }
    }
}
use protocol::OpBinary;
'''
CHECKS = r'''
fn main() {
    let ordinary = XlsxEditorCommand::SetCell { sheet_name: "Données".into(), row: 3, column: 1, revision: "0123456789abcdef".into(), value: "5".into() };
    let array = XlsxEditorCommand::SetArrayFormula { sheet_name: "Données".into(), row: 2, column: 1, revision: "0123456789abcdef".into(), value: "=A2:A4*3".into(), range: "B2:B4".into() };
    let create = XlsxEditorCommand::CreateArrayFormula { sheet_name: "Données".into(), range: "B2:B4".into(), value: "=A2:A4*3".into() };
    for (command, action) in [(ordinary, "set-cell"), (array, "set-array-formula"), (create, "create-array-formula")] {
        assert_eq!(command.action_id(), action);
        let wire = command.encode_op().unwrap();
        assert_eq!(XlsxEditorCommand::decode_op(&wire).unwrap(), command);
        for length in 0..wire.len() { assert!(XlsxEditorCommand::decode_op(&wire[..length]).is_err()); }
        let mut trailing = wire.clone();
        trailing.push(0);
        assert!(XlsxEditorCommand::decode_op(&trailing).is_err());
        if action != "create-array-formula" {
            let row = 3 + "Données".len();
            let mut overflow = wire[..row].to_vec();
            store::pack_rt::write_varint_u64(&mut overflow, u64::from(u32::MAX) + 2);
            overflow.extend_from_slice(&wire[row + 1..]);
            assert!(XlsxEditorCommand::decode_op(&overflow).is_err());
        }
        let mut malformed = wire;
        malformed[1] = 9;
        assert!(XlsxEditorCommand::decode_op(&malformed).is_err());
    }
    println!("Cell, array edit and array creation commands round-trip; malformed payloads are refused");
}
'''


def main():
    """🧪 Exercise actual current codec bodies with bounded byte-reader stand-ins."""
    text = EDITOR.read_text(encoding="utf-8")
    keys = (r"^pub enum XlsxEditorCommand", r"^impl XlsxEditorCommand", r"^impl protocol::OpBinary for XlsxEditorCommand")
    sections = [re.search(start + r"\b.*?^\}", text, re.MULTILINE | re.DOTALL).group() for start in keys]
    generated = ROOT / "🗑️generated"
    source = generated / "xlsx-array-editor-commands.rs"
    binary = generated / ("xlsx-array-editor-commands.exe" if os.name == "nt" else "xlsx-array-editor-commands")
    source.write_text("#![allow(dead_code)]\n" + STUBS + "#[derive(Debug, PartialEq)]\n" + "\n".join(sections) + CHECKS, encoding="utf-8")
    subprocess.run(["rustc", "--crate-name", "xlsx_array_editor_commands", "--edition=2024", str(source), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)


if __name__ == "__main__":
    main()
