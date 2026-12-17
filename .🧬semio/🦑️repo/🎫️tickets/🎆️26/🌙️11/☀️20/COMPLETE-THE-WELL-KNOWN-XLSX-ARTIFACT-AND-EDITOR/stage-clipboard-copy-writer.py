"""Compose the bounded copy producer on independently verified local and coordinator bases."""
from difflib import unified_diff
from hashlib import sha256
from pathlib import Path
import json
import sys

ticket = Path(sys.argv[1])
standard = Path(sys.argv[2])
clipboard = standard / "✏️editor/📋️clipboard"
path = clipboard / "🦀️.rs"
output = ticket / "🗑️generated/copy-writer"
module = (output / "copy-packet.rs").read_text()
local = "0612a431eccb4995eecea3018a9228c194ff6b2bb90d6ebdcd998e279ad66dac"
peer = "6aa56eb95ca74d15c159c15918f5e0235243b4c0bf617ab632a901ef0cd84f97"
store = Path("/Volumes/semio-store/v1/blobs") / peer[:2] / peer
module_path = clipboard / "copy-packet.rs"
assert not module_path.exists()

def replace_once(text, before, after):
    assert text.count(before) == 1, before
    return text.replace(before, after, 1)

def compose(text, variant):
    at = text.index("fn packet_cell(")
    next_fn = text.index("fn decode_packet_cell", at)
    shared = "&'a impl SharedStringSource" if variant == "local" else "&'a [String]"
    lookup = ("shared.text(*index)" if variant == "local" else
        "shared.get(*index).map(|text| std::borrow::Cow::Borrowed(text.as_str()))")
    text = text[:at] + f'''#[path = "copy-packet.rs"]
mod copy_packet;

fn packet_cell<'a>(value: &'a XlsxCellValue, shared: {shared}) -> Result<copy_packet::ClipboardPacketCell<'a>, ClipboardError> {{
    use copy_packet::ClipboardPacketCell as Cell;
    Ok(match value {{
        XlsxCellValue::Empty => Cell::Empty,
        XlsxCellValue::Boolean(flag) => Cell::Boolean(*flag),
        XlsxCellValue::Number(number) => Cell::Number(*number),
        XlsxCellValue::SharedString(index) => Cell::Text({lookup}
            .ok_or_else(|| invalid("invalid clipboard shared string"))?),
        XlsxCellValue::InlineString(text) => Cell::Text(std::borrow::Cow::Borrowed(text.as_str())),
        XlsxCellValue::Error(error) => Cell::Error(error),
        XlsxCellValue::Formula {{ expr, .. }} => Cell::Formula(expr),
    }})
}}

fn clipboard_packet_error(error: std::io::Error) -> ClipboardError {{
    if error.kind() == std::io::ErrorKind::InvalidData {{
        invalid("invalid clipboard number")
    }} else {{
        invalid("the selection exceeds the clipboard capacity")
    }}
}}

''' + text[next_fn:]
    begin = text.index("pub fn copy(")
    stop = text.index("\n}\n", begin) + len("\n}\n")
    body = text[begin:stop]
    body = replace_once(body, "    use serde_json::Value as Json;\n", "")
    body = replace_once(body, "    let mut arrays = Vec::new();", """    let mut packet = copy_packet::ClipboardPacketWriter::new(CLIPBOARD_TEXT_MAX_BYTES).map_err(clipboard_packet_error)?;
    let mut array_ordinal = 0;""")
    declaration = next(line for line in body.splitlines() if "arrays.push(serde_json::json!" in line)
    body = replace_once(body, declaration, """        let bounds = [
            group.first_row - range.top,
            group.first_col - range.left,
            group.last_row - range.top,
            group.last_col - range.left,
        ];
        packet.array(array_ordinal, bounds, expr).map_err(clipboard_packet_error)?;
        array_ordinal += 1;""")
    body = replace_once(body, "    let rows = (range.bottom - range.top + 1) as usize;\n", "")
    body = replace_once(body, "    let mut packet_rows = Vec::with_capacity(rows);", "    packet.begin_rows().map_err(clipboard_packet_error)?;")
    body = replace_once(body, "        let mut packet = Vec::with_capacity(columns);", "        packet.begin_row((row - range.top) as usize).map_err(clipboard_packet_error)?;")
    if variant == "local":
        body = replace_once(body, "typed.as_str()", "typed.text()")
        body = replace_once(body, "            packet.push(typed);", "            packet.cell((column - range.left) as usize, &typed).map_err(clipboard_packet_error)?;")
    else:
        body = replace_once(body, "            packet.push(packet_cell(value, &sheet.shared_strings)?);", """            let typed = packet_cell(value, &sheet.shared_strings)?;
            packet.cell((column - range.left) as usize, &typed).map_err(clipboard_packet_error)?;""")
    body = replace_once(body, "        packet_rows.push(Json::Array(packet));", "        packet.end_row().map_err(clipboard_packet_error)?;")
    begin_wire = body.index("    let packet = Json::Object")
    end_wire = body.index("    let label", begin_wire)
    body = body[:begin_wire] + """    let pack_bytes = packet.finish(sheet_name, range.top, range.left).map_err(clipboard_packet_error)?;
""" + body[end_wire:]
    return text[:begin] + body + text[stop:]

rows = {}
for variant, initial, digest in (("local", path, local), ("peer", store, peer)):
    blob = initial.read_bytes()
    assert sha256(blob).hexdigest() == digest, f"source changed: {initial}"
    before = blob.decode()
    after = compose(before, variant)
    patch = "".join(unified_diff(before.splitlines(keepends=True),
        after.splitlines(keepends=True), f"a/{path}", f"b/{path}"))
    patch += "".join(unified_diff([], module.splitlines(keepends=True), "/dev/null", f"b/{module_path}"))
    (output / f"{variant}-copy.patch").write_text(patch)
    (output / f"{variant}-before.rs").write_bytes(blob)
    (output / f"{variant}-after.rs").write_text(after)
    rows[variant] = {"base": digest, "candidate": sha256(after.encode()).hexdigest(),
                     "new_module": sha256(module.encode()).hexdigest(),
                     "patch": sha256(patch.encode()).hexdigest()}
(output / "preimages.json").write_text(json.dumps(rows, indent=2) + "\n")
print(json.dumps(rows, indent=2))
