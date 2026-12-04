"""🧪️ Verify the queued Hub continuation refuses unsafe journal and terminal evidence."""
import io,json,runpy
from pathlib import Path

ticket=Path(__file__).resolve().parent
api=runpy.run_path(str(ticket/"watch-hub-queue-timeout.py"))
rows=json.loads((ticket/"hub-timeout-cases.json").read_text())
for row in rows:assert api["inspect_event"](row["event"])==row["decision"],row["id"]
line=lambda n,e:(json.dumps({"n":n,"e":e})+"\n").encode()
record=io.BytesIO();cursor,terminal=api["consume"](line(10,{"type":"heartbeat"})+line(11,{"type":"cancelled","ticket":api["JOB"]}),9,record)
assert cursor==11 and terminal and len(record.getvalue().splitlines())==2
for journal in [line(11,{"type":"heartbeat"}),line(10,{"type":"started","jobId":api["JOB"]}),line(10,{"type":"heartbeat"})+line(10,{"type":"heartbeat"}),line(11,{"type":"heartbeat"})+line(10,{"type":"heartbeat"})]:
 try:api["consume"](journal,9,io.BytesIO())
 except ValueError:pass
 else:raise AssertionError("gap or start accepted")
start="Starting "+api["PHASE"]+": "+json.dumps(api["ARCHIVED_COMMAND"],ensure_ascii=False)
assert api["original_terminal"]([start,"hub-authenticated exit 124"])
assert not api["original_terminal"]([start,"hub-authenticated exit 0"])
assert not api["original_terminal"]([start,"hub-authenticated exit 124","hub-authenticated exit 124"])
print("queue timeout observer event, continuity and terminal laws passed",len(rows))
