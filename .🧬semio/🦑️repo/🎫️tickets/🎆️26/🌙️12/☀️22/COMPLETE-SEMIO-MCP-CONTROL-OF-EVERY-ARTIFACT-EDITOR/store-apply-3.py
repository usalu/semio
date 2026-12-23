#!/usr/bin/env python3
"""🩺️ Adds or removes, in the build copy only, the two temporary prints that name what an open retirement refusal demanded: store-apply-3.py add|remove."""
import pathlib
import sys

VALUE = pathlib.Path("/Users/ueli/Documents/semio/.cache/native-mcp/src/🧰️framework/🔨️modules/🌱️value")
PROBES = [
    (VALUE / "🛫️encode/🦀️.rs", "if !crate::retained_clone::retained_clone_grant_admits(grant,d){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,\"encoder retirement exceeds original physical grant\"))}", 'eprintln!("PROBE encoder demand={d:?} grant={grant:?}");'),
    (VALUE / "🛬️decode/♻️retirement/🦀️.rs", "if !retained_clone_grant_admits(quoted,demand){return Step::Complete(", 'eprintln!("PROBE decoder demand={demand:?} grant={grant:?} quoted={quoted:?} capacity={} spent={}",self.capacity,self.spent);'),
]
for path, anchor, probe in PROBES:
    text = path.read_text(encoding="utf-8")
    if sys.argv[1] == "remove":
        path.write_text(text.replace(probe, ""), encoding="utf-8")
    elif probe not in text:
        assert text.count(anchor) == 1, path
        if path.name == "🦀️.rs" and "encode" in path.parent.name:
            text = text.replace(anchor, "if !crate::retained_clone::retained_clone_grant_admits(grant,d){" + probe + anchor.split("{", 1)[1])
        else:
            text = text.replace(anchor, probe + anchor)
        path.write_text(text, encoding="utf-8")
