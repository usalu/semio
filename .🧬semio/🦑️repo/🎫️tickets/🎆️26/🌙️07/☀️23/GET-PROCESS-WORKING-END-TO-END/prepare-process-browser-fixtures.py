#!/usr/bin/env python3
"""📦️ Rebuild Process upload fixtures in a fresh acceptance directory."""

import os
from pathlib import Path
import runpy
import sys

if len(sys.argv) != 2:
    raise SystemExit("Pass a fresh output directory under the ticket’s generated directory")

ticket = Path(__file__).resolve().parent
output = Path(sys.argv[1]).resolve()
generated = ticket / "🗑️generated"
if generated not in output.parents:
    raise SystemExit("Fixture output must stay under the ticket’s generated directory")
output.mkdir()
os.environ["PROCESS_BROWSER_FIXTURE_DIRECTORY"] = str(output)
os.chdir(ticket)
for generator in ("gen-actions-machines.py", "gen-actions-transfer.py", "gen-closed-glb.py"):
    runpy.run_path(generator, run_name="__main__")
