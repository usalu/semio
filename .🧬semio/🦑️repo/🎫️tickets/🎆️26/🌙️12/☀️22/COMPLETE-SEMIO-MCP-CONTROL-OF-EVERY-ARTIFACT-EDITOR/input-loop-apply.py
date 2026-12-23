#!/usr/bin/env python3
"""📞️Puts the guest input loop rule and its law into the build copy (for the round after set 2): one call decodes while input, budget and time
remain. `--check` verifies the anchors, `--list` names the files, `--to DIR` rehearses on copies."""
import pathlib, sys

LIVE = pathlib.Path("/Users/ueli/Documents/semio")
COPY = pathlib.Path(sys.argv[sys.argv.index("--to") + 1]) if "--to" in sys.argv else LIVE / ".cache/native-mcp/src"
P = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📥️input/"
SOURCE, LAW = P + "🦀️.rs", P + "🧪️tests/📏️decode-turns/🦀️.rs"
if "--list" in sys.argv:
    print("\n".join([SOURCE, LAW])); sys.exit()

def between(text, start, end):
    a = text.index(start)
    return text[a:text.index(end, a)]

def swap(path, start, end, live):
    text = (COPY / path).read_text()
    if text.count(start) != 1:
        sys.exit(f"anchor {text.count(start)} times in {path}: {start[:80]!r}")
    old = between(text, start, end)
    return text.replace(old, between(live, start, end))

live = (LIVE / SOURCE).read_text()
source = swap(SOURCE, "    /// ⏩️ Drives consecutive paid decoder steps", "    /// 🪜️ Readiness follows actual parser", live)
if "const INPUT_SLICE_US" not in source:
    constant = between(live, "/// ⏱️ How long one input call keeps decoding", "const INPUT_SLICE_US") + "const INPUT_SLICE_US: u64 = 8_000;\n\n"
    at = source.index("impl OriginalActorInputReceiving {\n")
    at = source.rfind("\n\n", 0, at) + 2
    source = source[:at] + constant + source[at:]
law = (COPY / LAW).read_text()
if "fn an_input_call_goes_on_while_input_budget_and_time_remain" not in law:
    text = (LIVE / LAW).read_text()
    law += "\n" + text[text.index("thread_local! { static ADVANCING"):]
if "--check" not in sys.argv:
    (COPY / SOURCE).write_text(source)
    (COPY / LAW).write_text(law)
print("anchors hold" if "--check" in sys.argv else "applied")
