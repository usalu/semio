import json
import sys
from datetime import datetime
from pathlib import Path
from zoneinfo import ZoneInfo

data = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
zone = ZoneInfo(data["timezone"])
births = [data[key] for key in ("earlier", "later")]
local = [datetime.fromtimestamp(value / 1000, tz=zone) for value in births]
assert local[0].replace(tzinfo=None) == local[1].replace(tzinfo=None)
assert [value.fold for value in local] == [0, 1]
actual = [[key, (data["sample"] - birth) // 1000 == data["elapsedSeconds"]]
          for key, birth in zip(("earlier", "later"), births)]
assert actual == data["expected"]
print("Repeated local birth resolved independently by zoneinfo and sampled age")
