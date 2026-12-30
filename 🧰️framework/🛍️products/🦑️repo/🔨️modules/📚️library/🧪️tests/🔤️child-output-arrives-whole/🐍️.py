"""🐍️ Independent reading of every two-piece cut and of the broken endings with the incremental decoder of the Python standard library."""

import codecs
import json
import sys
from pathlib import Path


def read(pieces):
    decoder = codecs.getincrementaldecoder("utf-8")(errors="replace")
    return "".join(decoder.decode(piece) for piece in pieces) + decoder.decode(b"", final=True)


vectors = json.loads((Path(__file__).parent / "🔣️.json").read_text(encoding="utf-8"))
whole = "".join(line + "\n" for line in vectors["lines"]).encode("utf-8")
cuts = [read([whole[:at], whole[at:]]).split("\n") for at in range(len(whole) + 1)]
single = read([bytes([byte]) for byte in whole]).split("\n")
broken = [read([whole, bytes.fromhex(row["bytes"])]) for row in vectors["brokenEndings"]]
sys.stdout.buffer.write(json.dumps({"cuts": cuts, "single": single, "broken": broken}, ensure_ascii=False).encode("utf-8"))
