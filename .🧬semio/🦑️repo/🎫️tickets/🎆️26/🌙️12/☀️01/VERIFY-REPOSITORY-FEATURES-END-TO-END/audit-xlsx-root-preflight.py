"""🧪 Run the integrated actual-source XLSX root preflight and binding law."""
from pathlib import Path
import runpy
runpy.run_path(str(Path(__file__).parent / "audit-xlsx-root-binding.py"), run_name="__main__")
