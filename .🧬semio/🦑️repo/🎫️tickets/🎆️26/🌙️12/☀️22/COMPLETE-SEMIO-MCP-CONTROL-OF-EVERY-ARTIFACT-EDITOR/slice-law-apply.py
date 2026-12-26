#!/usr/bin/env python3
"""⏲️Puts the time-slice law of the guest input loop into the build copy."""
import pathlib
LIVE = pathlib.Path("/Users/ueli/Documents/semio")
P = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📥️input/🧪️tests/📏️decode-turns/🦀️.rs"
law, live = LIVE / ".cache/native-mcp/src" / P, (LIVE / P).read_text()
text = law.read_text()
if "fn slicing_clock" not in text:
    law.write_text(text + "\n" + live[live.index("thread_local! { static SLICE_STEP"):])
print("applied")
