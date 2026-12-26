#!/usr/bin/env python3
"""🩹️ Two guest corrections the live tree already holds, taken into a build copy with their laws: a turn's capacity is cut to the address space (norm inferences), and the component snapshot authority lends its construction recipient (export)."""
import argparse
import pathlib
import sys

TURN = "🧰️framework/🔨️modules/🌱️value/🫴️receiving/🎟️turn"
SNAPSHOT = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🚪️io/🛂️authority/🪶️snapshot"
FIXES = [
    ("fn maximum_in(", "None=>capacity};", [f"{TURN}/{name}" for name in ["🦀️.rs", "🧪️tests/🦀️.rs", "🧪️tests/🧮️address-space/🦀️.rs", "🧪️tests/🧫️fixtures/🔣️.json"]]),
    ("macro_rules! lent{", "native.install_retirement_recipient(encode)?;", [f"{SNAPSHOT}/🦀️.rs"]),
]


def main():
    arguments = argparse.ArgumentParser()
    arguments.add_argument("--root", required=True, type=pathlib.Path)
    arguments.add_argument("--from", required=True, type=pathlib.Path, dest="source")
    arguments.add_argument("--check", action="store_true")
    options = arguments.parse_args()
    planned = []
    for corrected, old, files in FIXES:
        wanted = {name: (options.source / name).read_bytes() for name in files}
        if corrected.encode() not in wanted[files[0]]:
            sys.exit(f"the source tree does not hold the correction: {files[0]}")
        if all((options.root / name).is_file() and (options.root / name).read_bytes() == content for name, content in wanted.items()):
            print(f"applied already: {files[0]}")
            continue
        target = (options.root / files[0]).read_text(encoding="utf-8")
        if old not in target or corrected in target:
            sys.exit(f"the target holds neither the old state nor the source's: merge by hand: {files[0]}")
        planned.extend(wanted.items())
    for name, content in planned:
        if not options.check:
            (options.root / name).parent.mkdir(parents=True, exist_ok=True)
            (options.root / name).write_bytes(content)
        print(f"{'would change' if options.check else 'changed'}: {name}")


if __name__ == "__main__":
    main()
