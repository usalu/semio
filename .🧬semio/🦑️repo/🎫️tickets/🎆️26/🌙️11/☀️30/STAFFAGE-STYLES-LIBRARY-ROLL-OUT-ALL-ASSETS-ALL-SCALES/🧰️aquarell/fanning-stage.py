"""🖐 Stage the fused sleeve and articulated wrist from the standing figure on the same board."""
from pathlib import Path
import runpy
import json
from unittest.mock import patch
from board import Sheet, GENERATED
figure = runpy.run_path(str(Path(__file__).with_name("standing-adult.py")))
part = figure["Figure"].part


def fused(self, id, bone, sections, *args, **kwargs):
    if id.startswith("hand-"):
        return
    if id.startswith("forearm-"):
        sections = [(0, 0, 0, 0.046, 0.045), (0.345, 0.008, 0, 0.032, 0.03)]
        kwargs["cap"] = (0.015, 0.02)
    return part(self, id, bone, sections, *args, **kwargs)


for name, drawing in (("original", fused), ("stage", part)):
    with patch.object(figure["Figure"], "part", drawing), patch.object(Sheet, "write", lambda s: (Path(GENERATED) / f"fanning-{name}.json").write_text(json.dumps({"geometry": s.views, "body": s.solids}))):
        figure["adult_500"]()
