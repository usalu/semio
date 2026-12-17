from pathlib import Path
import json, runpy, sqlite3
here = Path(__file__).parent
corpus = json.loads((here / "hub-continuation-wait.json").read_text())
module = runpy.run_path(str(here / "hub-continuation.py"))
connection = sqlite3.connect(":memory:")
for row in corpus:
    value = row["value"]
    oracle = connection.execute("select case when ?1 is null then 7200 when ?1 != \"\" and ?1 not glob \"*[^0-9]*\" and cast(?1 as integer) between 1 and 21600 then cast(?1 as integer) else null end", (value,)).fetchone()[0]
    try: actual = module["ready_timeout_seconds"](value)
    except ValueError: actual = None
    assert actual == oracle == row["seconds"], row
print(f"SQLite oracle: {len(corpus)} wait cases passed")
