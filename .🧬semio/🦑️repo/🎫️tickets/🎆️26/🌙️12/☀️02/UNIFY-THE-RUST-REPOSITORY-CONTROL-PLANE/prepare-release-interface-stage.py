"""📦 Prepare one private physical release fixture stage with verified client dependencies."""
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
cut, packages, typescript = (Path(arg).resolve(strict=True) for arg in sys.argv[1:4])
stage = Path(sys.argv[4])
stage.mkdir()
(stage/"scratch").mkdir()
(stage/"🗑️generated").mkdir()
(stage/"source").mkdir()
(stage/"node_modules").symlink_to(packages, target_is_directory=True)
subprocess.run([sys.executable, ticket/"prepare-control-interface-source.py", cut, stage/"source", packages, typescript], check=True)
