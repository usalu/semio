from pathlib import Path
import json
import os
import subprocess

root = Path(__file__).resolve().parents[7]
editor = next(root.glob("✏*/🔌*/🗄*/🗿*/📕*/🏅*/🔖*/🪆*/🧱*/✏*"))
source = next(editor.glob("🎮*/🦀*")).read_text()
fixture = json.loads(next(editor.glob("🧪*/🧫*/workbook-commands.json")).read_text())
output = Path(__file__).parent / "🗑️generated"
output.mkdir(exist_ok=True)
binary = output / ("xlsx-command-wire.exe" if os.name == "nt" else "xlsx-command-wire")
enum_source = source[source.index("pub enum XlsxEditorCommand"):source.index("#[path")]
methods = source[source.index("impl XlsxEditorCommand"):source.index("semio_s_artifact_stdio_contract::snapshot_editing_command_roster!")]
prelude = r'''
mod protocol {
    #[derive(Debug)]
    pub enum ProtocolError { Malformed { what: &'static str, offset: u64, detail: String } }
    pub trait OpBinary: Sized {
        fn encode_op(&self) -> Result<Vec<u8>, ProtocolError>;
        fn decode_op(bytes: &[u8]) -> Result<Self, ProtocolError>;
    }
}
mod store {
    pub mod os_store {
        pub mod one_item {
            pub const ARTIFACT_STORE_ONE_ITEM_INVERTIBLE_WORK_ITEMS: usize = 2;
            pub const ARTIFACT_STORE_ONE_ITEM_MAXIMUM_WORK_ITEMS: usize = 128;
        }
    }
    pub mod pack_rt {
        pub const OP_BINARY_FORMAT: u8 = 1;
        pub fn write_varint_u64(target: &mut Vec<u8>, mut number: u64) {
            while number >= 128 { target.push(number as u8 | 128); number >>= 7; }
            target.push(number as u8);
        }
    }
    pub struct ByteReader<'a> { bytes: &'a [u8], offset: usize }
    impl<'a> ByteReader<'a> {
        pub fn new(bytes: &'a [u8]) -> Self { Self { bytes, offset: 0 } }
        pub fn position(&self) -> usize { self.offset }
        pub fn read_bytes(&mut self, length: usize) -> Result<&'a [u8], &'static str> {
            let end = self.offset.checked_add(length).ok_or("offset overflow")?;
            let result = self.bytes.get(self.offset..end).ok_or("truncated bytes")?;
            self.offset = end;
            Ok(result)
        }
        pub fn read_u8(&mut self) -> Result<u8, &'static str> { Ok(self.read_bytes(1)?[0]) }
        pub fn read_varint_u64(&mut self) -> Result<u64, &'static str> {
            let mut value = 0;
            for shift in (0..64).step_by(7) {
                let byte = self.read_u8()?;
                value |= u64::from(byte & 127) << shift;
                if byte < 128 { return Ok(value); }
            }
            Err("invalid varint")
        }
    }
}
mod semio_s_artifact_stdio_contract {
    pub mod editing {
        pub enum SnapshotEditingCommand<C> { Native(C), Other }
    }
}
'''
checks = []
for case in fixture:
    action = case["action"]
    args = case["args"]
    fields = f'sheet_name: {json.dumps(args["name"], ensure_ascii=False)}.into()'
    kind = {"add-worksheet": 3, "rename-worksheet": 4, "move-worksheet": 5, "remove-worksheet": 6}[action]
    if "newName" in args:
        fields += f', new_name: {json.dumps(args["newName"], ensure_ascii=False)}.into()'
    if "position" in args:
        fields += f', position: {args["position"]}'
    variant = action.title().replace("-", "")
    checks.append(f'''
    let command = XlsxEditorCommand::{variant} {{ {fields} }};
    assert_eq!(command.action_id(), "{action}");
    let payload = command.encode_op().unwrap();
    assert_eq!(payload[1], {kind});
    assert_eq!(XlsxEditorCommand::decode_op(&payload).unwrap(), command);
    assert_eq!(xlsx_native_edit_encoded_size(&SnapshotEditingCommand::Native(command)), Some(payload.len() + 1));
    assert!(XlsxEditorCommand::decode_op(&payload[..payload.len() - 1]).is_err());
    let mut invalid = payload;
    invalid.push(0);
    assert!(XlsxEditorCommand::decode_op(&invalid).is_err());
''')
pin = editor.parent / "📌️worksheet-pin"
pin_fixture = json.loads((pin / "🧪️tests/🧫️fixtures/🔣️.json").read_text())
resolver = (pin / "🦀️.rs").read_text()
resolver = resolver[resolver.index("pub struct WorksheetPin"):resolver.index("pub const SHEETS_DOMAIN")]
for case in pin_fixture["cases"]:
    quote = lambda value: json.dumps(value, ensure_ascii=False)
    option = lambda value: "None" if value is None else f"Some({quote(value)})"
    rows = ", ".join(f"({quote(key)}.into(), {quote(name)}.into())" for key, name in case["index"])
    checks.append(f'''
    let relationship = {option(case["pin"])}.map(str::to_owned);
    let command = XlsxEditorCommand::SetWorksheetPin {{ relationship_id: relationship.clone() }};
    let payload = command.encode_op().unwrap();
    assert_eq!(command.action_id(), "set-worksheet-pin");
    assert_eq!(payload[1], 7);
    assert_eq!(XlsxEditorCommand::decode_op(&payload).unwrap(), command);
    assert_eq!(xlsx_native_edit_encoded_size(&SnapshotEditingCommand::Native(command)), Some(payload.len() + 1));
    assert!(XlsxEditorCommand::decode_op(&payload[..payload.len() - 1]).is_err());
    let index = vec![{rows}];
    let flag = WorksheetPin {{ relationship_id: relationship }};
    let actual = resolve(&index, Some(&flag), {option(case["navigator"])}).map(|pos| index[pos].0.as_str());
    assert_eq!(actual, {option(case["expected"])});
''')
harness = prelude + resolver + "#[derive(Debug, PartialEq)]\n" + enum_source + methods + r'''
use protocol::OpBinary;
use semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand;
fn main() {
''' + "".join(checks) + "\n}\n"
rustc = subprocess.check_output(["repo", "tools", "exec", "rustup", "--", "which", "rustc"], text=True).strip().splitlines()[-1]
try:
    subprocess.run([rustc, "--edition", "2024", "-o", str(binary), "-"], input=harness, text=True, check=True)
    subprocess.run([str(binary)], check=True)
finally:
    binary.unlink(missing_ok=True)
    if not any(output.iterdir()):
        output.rmdir()
print(f"Verified the command IDs, native wire lengths, round trips, and malformed inputs for {len(fixture)} worksheet commands and {len(pin_fixture['cases'])} worksheet pin cases.")
