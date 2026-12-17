"""🧹️ Retire the individually verified predecessor of the live checkout cache."""

import runpy
from pathlib import Path


prior = (
    Path(__file__).resolve().parents[3]
    / "🌙️12"
    / "☀️04"
    / "GET-CAD-PLUGIN-WORKING-END-TO-END"
    / "📜️retire-detached-overlay-asif.py"
)
operation = runpy.run_path(str(prior))["main"]
settings = operation.__globals__
settings.update(expected_inode=154473931, expected_blocks=67511488)

checkout_directory = Path.home() / ".lv" / "o" / "3f08" / "c" / "c8a62457682e"
if not (checkout_directory / "Cargo.toml").is_file():
    raise RuntimeError("Retained BIM checkout c8a62457682e is absent from the live backing")

operation()
