"""🔟️ Runs the Tet10 NumPy/SciPy oracle that lives with its tests (`engine/🧮️analyses/🧪️tests/🔟️tet10/🐍️.py`) and regenerates its fixture; pass a path to write elsewhere."""

import runpy
import sys
from pathlib import Path

ORACLE = Path("C:/semio/✏️s/🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧪️tests/🔟️tet10/🐍️.py")

if __name__ == "__main__":
    sys.argv = [str(ORACLE), *sys.argv[1:]]
    runpy.run_path(str(ORACLE), run_name="__main__")
