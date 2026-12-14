import json
import sqlite3
from pathlib import Path

path = Path("✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️export-tool-job/🧵️retained/picker-source-cases.json")
rows = json.loads(path.read_text())
db = sqlite3.connect(":memory:")
for row in rows:
    identity, digest, state, proxy, kind, ref = "original", "blake3:" + "a" * 64, "ready", "", "", ""
    change = row["change"]
    if change == "missingPrefix": digest = "a" * 64
    elif change == "uppercase": digest = "blake3:" + "A" * 64
    elif change == "shortHash": digest = "blake3:" + "a" * 63
    elif change == "invalidHex": digest = "blake3:" + "a" * 63 + "g"
    elif change == "missingId": identity = ""
    elif change == "tooLongId": identity = "a" * 257
    elif change == "missing": state = "missing"
    elif change == "proxy": proxy = "present"
    elif change == "foreignKind": kind = "foreign"
    elif change == "foreignRef": ref = "foreign"
    sql = "SELECT length(CAST(? AS BLOB)) BETWEEN 1 AND 256 AND ? = 'ready' AND ? = '' AND ? = '' AND ? = '' AND substr(?, 1, 7) = 'blake3:' AND length(substr(?, 8)) = 64 AND substr(?, 8) NOT GLOB '*[^0-9a-f]*'"
    accepted = bool(db.execute(sql, (identity, state, proxy, kind, ref, digest, digest, digest)).fetchone()[0])
    assert accepted == row["accepted"], row
db.close()
print(f"sqlite picker source oracle: {len(rows)} cases passed")
