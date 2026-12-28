"""🐍️ Independent reading of the stream-text vectors with the incremental decoder of the Python standard library."""

import codecs
import json
import sys
from pathlib import Path


def read(chunks):
    decoder = codecs.getincrementaldecoder("utf-8")(errors="replace")
    return "".join(decoder.decode(bytes.fromhex(chunk)) for chunk in chunks) + decoder.decode(b"", final=True)


vectors = json.loads((Path(__file__).parent / "🧪️vectors.json").read_text(encoding="utf-8"))
sys.stdout.buffer.write(json.dumps([read(case["chunks"]) for case in vectors["cases"]], ensure_ascii=False).encode("utf-8"))
