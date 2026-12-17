import hashlib
import json
from pathlib import Path

root = Path(__file__).parent / "🗑️generated"
out = root / "native-paste-text-work"
out.mkdir(exist_ok=True)
overlay = Path("/Users/ueli/.lv/o/3f08/st-agent-fe948b")
native = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base") / "📋️native"
entries = []

def edit(relative, name, transform):
    before = (overlay / relative).read_bytes()
    after = transform(before.decode()).encode()
    assert before != after
    (out / name).write_bytes(after)
    entries.append({"file": name, "path": str(relative),
                    "preimage": hashlib.sha256(before).hexdigest(),
                    "candidate": hashlib.sha256(after).hexdigest()})

def replace(text, old, new, count=1):
    assert text.count(old) == count, (old, text.count(old))
    return text.replace(old, new)

def grammar(text):
    text = replace(text, "use semio_framework_kernel::{ClipboardError, CLIPBOARD_TEXT_MAX_BYTES};",
                   "use semio_framework_kernel::CLIPBOARD_TEXT_MAX_BYTES;")
    text = replace(text, "fn invalid(message: impl std::fmt::Display) -> ClipboardError { ClipboardError::ParseFailed(message.to_string()) }", """
/// 🧾 Original clipboard grammar refusals retain a typed reason without allocating message text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipboardTextFault { Capacity, ForeignSource, TrailingQuotedText, UnterminatedQuote }

impl std::fmt::Display for ClipboardTextFault {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Capacity => "the clipboard exceeds the paste capacity",
            Self::ForeignSource => "clipboard text source changed",
            Self::TrailingQuotedText => "unexpected text after a quoted field",
            Self::UnterminatedQuote => "unterminated quoted field",
        })
    }
}
impl std::error::Error for ClipboardTextFault {}
""")
    for literal, tag, count in [
        ("the clipboard holds more than the paste capacity", "Capacity", 1),
        ("clipboard text source changed", "ForeignSource", 1),
        ("unexpected text after a quoted field", "TrailingQuotedText", 2),
        ("unterminated quoted field", "UnterminatedQuote", 1),
    ]:
        text = replace(text, 'invalid("' + literal + '")', "ClipboardTextFault::" + tag, count)
    return replace(text, "ClipboardError>", "ClipboardTextFault>", 2)

def funded(text):
    text = replace(text, "ClipboardError", "ClipboardTextFault", 3)
    text = replace(text, "invalid, ", "")
    text = replace(text, 'invalid("the clipboard text exceeds the clipboard capacity")', "ClipboardTextFault::Capacity")
    return replace(text, 'invalid("clipboard text source changed")', "ClipboardTextFault::ForeignSource")

def rows(text):
    text = replace(text, "ClipboardError", "ClipboardTextFault", 2)
    needle = "pub fn step(packet:"
    added = """impl semio_framework_value::retirement::RetireOwned for TextFailure {
    type RetirementCursor = <String as semio_framework_value::retirement::RetireOwned>::RetirementCursor;

    fn retirement_seed(self) -> Self::RetirementCursor {
        use semio_framework_value::retirement::RetireOwned;
        match self.kind {
            TextFailureKind::Action(error) => error.retirement_seed(),
            TextFailureKind::Rows(PagedClipboardFailure::Retained(error)) => error.retirement_seed(),
            TextFailureKind::Clipboard(_) | TextFailureKind::Rows(PagedClipboardFailure::Clipboard(_, _)) => String::new().retirement_seed(),
        }
    }

    fn retirement_birth_bytes(&self) -> Option<usize> { Some(size_of::<Self::RetirementCursor>()) }

    fn controlled_retirement_supported() -> bool { true }
}

"""
    return replace(text, needle, added + needle)

edit(native/"text.rs", "text.rs", grammar)
edit(native/"text/funded-rows.rs", "funded-rows.rs", funded)
edit(native/"text/text-rows.rs", "text-rows.rs", rows)
(out/"text-fault.json").write_text(json.dumps(entries, ensure_ascii=False, indent=2)+"\n")
print(entries)
