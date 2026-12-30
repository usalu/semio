"""🧭️ Check frozen diagnostic paths against neutral vectors and the Node path library."""

import json
from pathlib import Path
import runpy
import subprocess
import sys

TICKET = Path(__file__).resolve().parent
WORKSPACE = next(parent for parent in TICKET.parents if (parent / "🧰️framework").is_dir())
SIBLING = next((WORKSPACE / ".🧬semio").glob("*/🎫️tickets/*/*/*/SHOOTING-PLUGIN-END-TO-END"))
source_folder = runpy.run_path(str(SIBLING / "site-settle.py"))["source_folder"]
fixture = json.loads((TICKET / "site-settle-path-vectors.json").read_bytes())
root = Path(sys.argv[1]).absolute()
checks = []
for row in fixture["cases"]:
    module = row["module"].replace("@ROOT@", str(root))
    actual = source_folder(root, root / fixture["base"], module, row["importer"], row["relative"])
    normalized = None if actual is None else Path(actual).as_posix()
    if normalized != row["folder"]:
        raise AssertionError((row["case"], normalized, row["folder"]))
    checks.append({**row, "module": module})

program = """
import path from 'node:path';
import { readFileSync } from 'node:fs';
const { root, base, checks } = JSON.parse(readFileSync(0, 'utf8'));
for (const row of checks) {
  const origin = row.relative && row.module.startsWith('.') ? path.dirname(path.resolve(base, row.importer)) : base;
  const relative = path.relative(root, path.dirname(path.resolve(origin, row.module)));
  const actual = !relative || relative === '..' || relative.startsWith('..' + path.sep) || path.isAbsolute(relative)
    ? null : relative.split(path.sep).join('/');
  if (actual !== row.folder) throw Error(JSON.stringify([row.case, actual, row.folder]));
}
console.log(`${checks.length} frozen path vectors passed in Python and Node`);
"""
subprocess.run(
    ["repo", "tools", "exec", "--light", "node", "--", "--input-type=module", "-e", program],
    input=json.dumps({"root": str(root), "base": str(root / fixture["base"]), "checks": checks}),
    text=True,
    check=True,
)
