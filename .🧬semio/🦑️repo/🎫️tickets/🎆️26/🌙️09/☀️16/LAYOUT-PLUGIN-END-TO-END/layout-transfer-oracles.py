"""📂 Generate transfer-test packages independently of the Layout encoders."""
import json
from pathlib import Path
import sys
import zipfile

fixture = json.loads(Path(__file__).with_suffix(".json").read_text(encoding="utf-8"))
directory = Path(sys.argv[1])
directory.mkdir(parents=True, exist_ok=True)
(directory / "layout.step").write_text(fixture["step"], encoding="utf-8")
for filename in ("layout.idml", "missing-story.idml"):
    with zipfile.ZipFile(directory / filename, "w", zipfile.ZIP_DEFLATED) as archive:
        for name, value in fixture["idml"].items():
            if filename == "missing-story.idml" and name.startswith("Stories/"):
                continue
            archive.writestr(name, value)
