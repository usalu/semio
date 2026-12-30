"""🕰️ Project the pinned historical snapshot onto the new working-custody scope."""
import json
from pathlib import Path
import runpy
import signal
import sys

ticket=Path(__file__).parent
review=runpy.run_path(str(ticket/"held-new-put-later-events.py"))
snapshot=runpy.run_path(str(ticket/"held-overlap-snapshot-observation.py"))
contexts=review["scope"]()
signal.signal(signal.SIGALRM,snapshot["expired"])
signal.alarm(48)
try:
    result=snapshot["observe"](snapshot["SNAPSHOT"],set(contexts),snapshot["EXPECTED_BYTES"],
        snapshot["EXPECTED_DIGEST"],lambda total:print(f"Historical snapshot bytes read {total}",file=sys.stderr,flush=True))
finally:
    signal.alarm(0)
result["authoritativeCut"]=False
result["scope"]="additional-held-put-working"
with (review["DEST"]/"new-put-historical-snapshot-1055.json").open("x") as handle:
    json.dump(result,handle,ensure_ascii=False,separators=(",",":"))
print(json.dumps({"bytes":result["bytes"],"sha256":result["sha256"],"scopedPaths":len(contexts),
    "presentRows":sum(row is not None for row in result["rows"].values()),"cursorNames":len(result["metadata"]["cursors"])}))
