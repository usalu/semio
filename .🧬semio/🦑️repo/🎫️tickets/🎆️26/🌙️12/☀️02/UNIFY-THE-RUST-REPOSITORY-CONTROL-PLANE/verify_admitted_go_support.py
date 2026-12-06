"""🔌 Loads the shared public Go fixture without executing its ordinary matrix."""
from pathlib import Path
import runpy
from types import SimpleNamespace
fixture=SimpleNamespace(**runpy.run_path(str(Path(__file__).with_name("verify-admitted-go-public.py"))))
