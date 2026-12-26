#!/usr/bin/env python3
"""⏲️The guest input loop with calls that end only between a return claim and the next, and its two laws, into the build copy."""
import pathlib, subprocess, sys
LIVE = pathlib.Path("/Users/ueli/Documents/semio")
COPY = LIVE / ".cache/native-mcp/src"
P = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📥️input/"
here = pathlib.Path(__file__).parent
subprocess.run([sys.executable, str(here / "input-loop-apply.py")], check=True)
subprocess.run([sys.executable, str(here / "slice-law-apply.py")], check=True)
source, live = COPY / (P + "🦀️.rs"), (LIVE / (P + "🦀️.rs")).read_text()
text = source.read_text()
start, end = "    /// ⏩️ Drives consecutive paid decoder steps", "    /// 🪜️ Readiness follows actual parser"
text = text.replace(text[text.index(start):text.index(end)], live[live.index(start):live.index(end)])
old = "if !self.capture.settle_return(cx)?{return Ok(InputAdmission::Pending)}"
new = "if !self.capture.settle_return(cx)?{*decoder_progress=false;return Ok(InputAdmission::Pending)}"
if new not in text:
    assert text.count(old) == 1
    text = text.replace(old, new)
source.write_text(text)
law = COPY / (P + "🧪️tests/📏️decode-turns/🦀️.rs")
rows, old = law.read_text(), "let(tally,turns,value,_)=measure(&wire,grant_of(row));\n            assert_eq!(serde_json::to_vec"
new = "let(tally,turns,value,_)=measure(&wire,grant_of(row));\n            eprintln!(\"{name}: work {}, front {}, phases (steps, work) {:?}\",tally.work,tally.front,tally.phases);\n            assert_eq!(serde_json::to_vec"
if new not in rows:
    assert rows.count(old) == 1
    law.write_text(rows.replace(old, new))
print("applied")
