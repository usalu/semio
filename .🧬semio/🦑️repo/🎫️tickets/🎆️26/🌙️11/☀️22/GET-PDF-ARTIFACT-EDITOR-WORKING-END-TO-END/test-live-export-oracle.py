"""🧪️ Exercises connected export marker counts and placement through the CLI."""
import json
import subprocess
import sys
import tempfile
from pathlib import Path

import pymupdf

root = Path(__file__).parent
generated = root / "🗑️generated"
generated.mkdir(exist_ok=True)
vectors = json.loads((root / "live-export-vectors.json").read_text(encoding="utf-8"))

with tempfile.TemporaryDirectory(dir=generated) as directory:
    for case in vectors["cases"]:
        output = Path(directory) / (case["id"] + ".pdf")
        with pymupdf.open() as document:
            for texts in case["pages"]:
                page = document.new_page()
                for index, text in enumerate(texts):
                    page.insert_text((72, 72 + 28 * index), text)
            document.save(output)
        result = subprocess.run(
            [sys.executable, "-I", str(root / "oracle-content.py"), "live-export", str(output), *vectors["markers"]],
            capture_output=True,
            text=True,
            check=False,
        )
        assert (result.returncode == 0) == case["accept"], (case["id"], result)
        message = result.stdout if case["accept"] else result.stderr
        assert ("ok live export:" if case["accept"] else f"AssertionError: {case['rejectedMarker']}") in message, (case["id"], result)
print(f"{len(vectors['cases'])} live export cases passed")
