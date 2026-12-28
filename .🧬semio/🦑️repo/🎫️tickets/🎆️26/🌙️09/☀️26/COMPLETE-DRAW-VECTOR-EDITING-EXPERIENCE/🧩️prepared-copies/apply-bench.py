#!/usr/bin/env python3
"""Mounts the two Rust budget benchmarks; run before any other script for the "before" numbers. `check` or `apply`."""
import os, sys

ROOT = os.path.abspath(__file__).split("/.🧬semio/")[0]
ANY = f"{ROOT}/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any"
MOUNTS = [
    (f"{ANY}/🧬️schema/🔺️diff/🦀️.rs", '#[cfg(test)]\n#[path = "🧪️tests/🏋️bulk-bench/🦀️.rs"]\nmod bulk_bench;\n'),
    (f"{ANY}/🧬️schema/🔺️diff/🦀️.rs", '#[cfg(test)]\n#[path = "🧪️tests/🏋️budget-bench/🦀️.rs"]\nmod budget_bench;\n'),
    (f"{ANY}/✏️editor/📌️panels/🗂️layers/🦀️.rs", '#[cfg(test)]\n#[path = "🧪️tests/🏋️bench/🦀️.rs"]\nmod bench;\n'),
]
mode = sys.argv[1] if len(sys.argv) > 1 else "check"
for path, block in MOUNTS:
    source = open(path, encoding="utf-8").read()
    if block in source:
        print(f"already mounted: {path}")
    elif mode == "apply":
        open(path, "w", encoding="utf-8").write(source.rstrip("\n") + "\n\n" + block)
        print(f"mounted: {path}")
    else:
        print(f"would mount: {path}")
