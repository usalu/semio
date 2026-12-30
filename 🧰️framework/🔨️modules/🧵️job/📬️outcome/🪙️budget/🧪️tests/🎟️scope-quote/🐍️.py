import json
import sqlite3
from pathlib import Path

law = json.loads(Path(__file__).with_name("🔣️.json").read_text())
row = sqlite3.connect(":memory:").execute("select min(?, max(0, ? - ?)), ? + ?, ?", (law["quotedWork"], law["heldWork"], law["controlWork"], law["childWork"], law["handoffWork"], law["quotedWork"])).fetchone()
assert row == (law["nonExactWork"], 2, law["exactWork"])
assert row[0] < row[1] <= row[2]
assert sqlite3.connect(":memory:").execute("select ? + ? < ? + ?", (law["limitedFreshWork"] - 1, law["heldWork"], law["quotedWork"], law["controlWork"])).fetchone()[0] == 1
print("scope work oracle passed")

physical=sqlite3.connect(":memory:").execute("select min(?,?), min(?,?)",(law["physicalQuote"],law["heldCapacity"],law["physicalQuote"],law["heldRelease"])).fetchone()
assert physical==(law["expectedCapacity"],law["expectedRelease"])

fundable=sqlite3.connect(":memory:").execute("select ? - ? + ? - ?",(law["wholeFreshItems"],law["wholeSetupItems"],law["wholeHeldItems"],law["wholeControlItems"])).fetchone()[0]
assert fundable==law["wholeFundableItems"]<law["wholeFreshItems"]

resident = law["residentStock"]
body = sqlite3.connect(":memory:").execute(
    "select ? - (2 + 2), ? - (? + ?), ?, ?",
    (resident["items"], resident["work"], resident["placementWork"], law["controlWork"], resident["capacity"], resident["release"]),
).fetchone()
assert body == (resident["bodyItems"], resident["bodyWork"], resident["capacity"], resident["release"])
