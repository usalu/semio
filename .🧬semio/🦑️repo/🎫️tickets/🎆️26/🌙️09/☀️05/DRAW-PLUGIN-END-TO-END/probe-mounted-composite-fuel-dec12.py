#!/usr/bin/env python3
"""⛽ Run the already-linked visible mounted fixture at selected fuel levels."""
import os
import subprocess
import sys
from pathlib import Path

ticket = Path(__file__).parent.resolve()
binary = ticket / "🗑️generated/composite-test/mounted-test"
manifest = Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🧵️mounted/📦️packages/🦀️rust").resolve()
assert binary.is_file() and manifest.is_dir()
for fuel in sys.argv[1:]:
    assert fuel.isdecimal() and 0 < int(fuel) <= 4096
    result = subprocess.run([str(binary), "mounted_activation_hydration_publishes_visible_inline_raster", "--nocapture", "--test-threads=1"], text=True, capture_output=True, timeout=120, env={**os.environ, "DRAW_VISIBLE_FUEL":fuel, "RUST_MIN_STACK":"8388608", "CARGO_MANIFEST_DIR":str(manifest)})
    print(f"fuel={fuel} exit={result.returncode}\n{result.stdout}{result.stderr}", flush=True)
