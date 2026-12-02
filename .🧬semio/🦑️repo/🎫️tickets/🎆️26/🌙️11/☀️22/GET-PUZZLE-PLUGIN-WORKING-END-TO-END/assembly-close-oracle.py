"""🪙 Compare finite close admission against SQLite's independent integer predicate."""

import json
from pathlib import Path
import sqlite3

laws = [json.loads(Path(__file__).with_name(name).read_text()) for name in ("assembly-close-work.json", "sealer-active-close.json", "assembly-terminal-sealer.json")]
with sqlite3.connect(":memory:") as database:
    for law in laws:
        for row in law["cases"]:
            (admitted,) = database.execute("SELECT ? >= ?", (row["available"], row["required"])).fetchone()
            assert bool(admitted) == row["admitted"]
    zero = laws[1]["zeroChild"]
    (ceiling,) = database.execute("SELECT max(1, ?)", (zero["work"],)).fetchone()
    assert ceiling == zero["wrapperCeiling"]
print(f"SQLite close Work oracle: {sum(len(law['cases']) for law in laws) + 1} cases passed")
