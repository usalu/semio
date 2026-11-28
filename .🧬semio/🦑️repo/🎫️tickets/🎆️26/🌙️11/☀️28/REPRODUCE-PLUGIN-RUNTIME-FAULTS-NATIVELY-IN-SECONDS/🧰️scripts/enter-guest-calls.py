"""🚪 Makes every actor-world export of the plugin SDK enter a named guest call, so a panic names the export it interrupted.

Usage: python3 -I enter-guest-calls.py <stage tree root>
Rewrites `🔌️plugin/📣️macros/⚛️wp4-reactor/🦀️.rs` in place: each `Guest` impl fn and each `semio_owned_*_v1` export opens with
`let _call=$crate::guest_fault::enter("<interface>.<name>");`, and the runtime ensures install the typed panic report.
"""
import re, sys
from pathlib import Path

PLUGIN = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
path = Path(sys.argv[1]) / PLUGIN / "📣️macros/⚛️wp4-reactor/🦀️.rs"
text = path.read_text(encoding="utf-8")
impl = re.compile(r"impl \$crate::component::wasip2::exports::semio::framework::(\w+)::Guest for \$guest \{")
guest_fn = re.compile(r"\n(\s*)(?:async )?fn (\w+)\(")
owned_fn = re.compile(r"\n(\s*)pub (?:unsafe )?extern \"C\" fn semio_owned_(\w+)_v1\(")

def enter(interface, name):
    return f'let _call=$crate::guest_fault::enter("{interface}.{name.replace("_", "-")}");'

def open_body(source, start, statement):
    brace = source.index("{", start)
    return source[: brace + 1] + statement + source[brace + 1 :]

out, cursor, count = [], 0, 0
blocks = list(impl.finditer(text))
for index, block in enumerate(blocks):
    end = blocks[index + 1].start() if index + 1 < len(blocks) else text.index("$crate::__semio_export_component_guest!", block.end())
    out.append(text[cursor : block.end()])
    body = text[block.end() : end]
    offset = 0
    for match in list(guest_fn.finditer(body)):
        position = match.end() + offset
        before = len(body)
        body = open_body(body, position, enter(block.group(1), match.group(2)))
        offset += len(body) - before
        count += 1
    out.append(body)
    cursor = end
text = "".join(out) + text[cursor:]

offset, matches = 0, list(owned_fn.finditer(text))
for match in matches:
    if match.group(2) in ("alloc", "dealloc"):
        continue
    before = len(text)
    text = open_body(text, match.end() + offset, enter("owned", match.group(2)))
    offset += len(text) - before
    count += 1

assert text.count("$crate::plugin_runtime::install_guest_panic_report();") == 2
text = text.replace("$crate::plugin_runtime::install_guest_panic_report();", "$crate::guest_fault::install_panic_report();")
path.write_text(text, encoding="utf-8")
print(f"entered {count} exports")
