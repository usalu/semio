"""🧳️ Brings live's per-action import limit into a framework tree: media-jobs whole, and the two `admit_args` calls of the staging actions. Usage (repo root): import-limit-rm.py <tree>"""
import pathlib
import sys

tree = pathlib.Path(sys.argv[1])
media = "🧰️framework/🔨️modules/🎠️kernel/🎞️media-jobs/🦀️.rs"
actions = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs"
live = [line for line in pathlib.Path(actions).read_text().split("\n") if ".admit_args(" in line]
lines = (tree / actions).read_text().split("\n")
rows = [index for index, line in enumerate(lines) if ".admit_args(" in line]
if len(live) != 2 or len(rows) != 2:
    sys.exit(f"expected two admit_args calls, live {len(live)}, tree {len(rows)}")
for index, line in zip(rows, live):
    lines[index] = line
(tree / actions).write_text("\n".join(lines))
(tree / media).write_bytes(pathlib.Path(media).read_bytes())
