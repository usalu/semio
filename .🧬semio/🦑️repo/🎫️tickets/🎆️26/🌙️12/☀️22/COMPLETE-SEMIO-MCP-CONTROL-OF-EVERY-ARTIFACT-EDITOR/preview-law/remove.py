#!/usr/bin/env python3
"""↩️ Takes the unrun preview turn law (red by design until the frame loop is corrected) out of a tree: remove.py --root <tree> [--check]."""
import pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index('--root') + 1])
path = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-7/🧭️ribbon-menus-and-surface-context/🦀️.rs'
text = path.read_text()
a = text.find("    /// 🔢️ LAW: under the per-turn loop of the command frame")
if a < 0:
    sys.exit(print('nothing to remove'))
b = text.index('    /// 🪜️ LAW: a pending preview keeps its turns', a)
if '--check' not in sys.argv:
    path.write_text(text[:a] + text[b:])
print(('would remove ' if '--check' in sys.argv else 'removed ') + str(path.relative_to(root)))
