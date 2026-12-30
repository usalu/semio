import json
import sys
from pathlib import Path

import fitz


fixture = Path(sys.argv[1])
spec = json.loads(fixture.read_text())
reference = spec["cases"][0]
with fitz.open(str(fixture.with_suffix(".pdf"))) as source:
    words = source[0].get_text("words")
    word = next(word for word in words if word[4] == reference["text"])
    assert word[0] - 2 <= reference["from"][0] <= word[0] + 2
    assert word[2] - 2 <= reference["to"][0] <= word[2] + 2
    for case in spec["releaseCases"]:
        assert case["text"] == word[4]
        assert case["emptySheet"] or case["cancelled"]
        print(case["name"], word[4])
