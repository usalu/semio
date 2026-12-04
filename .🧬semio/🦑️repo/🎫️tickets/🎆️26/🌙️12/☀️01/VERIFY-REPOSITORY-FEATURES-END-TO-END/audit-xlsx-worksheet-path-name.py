"""🧪 Run the worksheet namespace cases in the current root source law."""
from pathlib import Path
import runpy

runpy.run_path(str(Path(__file__).with_name("audit-xlsx-root-binding.py")))
