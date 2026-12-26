#!/usr/bin/env python3
"""🔌️ The demo store's operation wire encodes what it receives: replacements are recorded as `OpBinary::encode_op` bytes, so the same codec is its encoding source.

Usage: fixture-wire.py --root <tree> [--check]
"""
import argparse
import pathlib

DOUBLES = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️testing/🎭️doubles/🗄️store/🦀️.rs"
OLD = "owners.operation_wire = owners.operation_wire.with_original_binary_receiving();"
NEW = "owners.operation_wire = owners.operation_wire.with_original_encoded_binary_receiving();"

parser = argparse.ArgumentParser()
parser.add_argument("--root", required=True)
parser.add_argument("--check", action="store_true")
arguments = parser.parse_args()
path = pathlib.Path(arguments.root) / DOUBLES
text = path.read_text()
assert text.count(OLD) in (0, 2) and text.count(OLD) + text.count(NEW) == 2, (text.count(OLD), text.count(NEW))
if not arguments.check:
    path.write_text(text.replace(OLD, NEW))
print("checked" if arguments.check else "applied")
