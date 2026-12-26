#!/usr/bin/env python3
"""🔕️ Fallback: the gateway offers no actor succession (an instance then lives on its first stock). Usage:
offer-off.py live|copy|gateway [--check|--revert]."""
import sys

ROOT = "/Users/ueli/Documents/semio"
if len(sys.argv) not in (2, 3) or sys.argv[1] not in ("live", "copy", "gateway") or sys.argv[2:] not in ([], ["--check"], ["--revert"]):
    sys.exit("usage: offer-off.py live|copy|gateway [--check|--revert]")
BASE = {"live": ROOT, "copy": ROOT + "/.cache/native-mcp/src", "gateway": ROOT + "/.cache/native-mcp/gateway-src"}[sys.argv[1]]
PATH = BASE + "/🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🔁️exchange-turns/🦀️.rs"
ON = "let offered = guest.offer_succession();"
OFF = "let offered = false;"
text = open(PATH, encoding="utf-8").read()
if sys.argv[2:] == ["--check"]:
    print("offer", "off" if OFF in text else "on" if ON in text else "absent", sys.argv[1])
    sys.exit(0)
old, new = (OFF, ON) if sys.argv[2:] == ["--revert"] else (ON, OFF)
if new not in text:
    if text.count(old) != 1:
        sys.exit(f"anchor {text.count(old)}x: {old}")
    open(PATH, "w", encoding="utf-8").write(text.replace(old, new))
print("ok", sys.argv[1], "offer", "on" if new == ON else "off")
