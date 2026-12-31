"""⏱️ Check neutral event and frame deadlines independently using SQLite."""
import json
import sqlite3
from pathlib import Path

cases = json.loads(Path(__file__).with_name("bim-speed-probe-lifecycle.vectors.json").read_text())["cases"]
with sqlite3.connect(":memory:") as db:
    for case in cases:
        mark = case.get("mark", {})
        case = dict(case, surface=mark.get("surface"), instance=mark.get("instance"))
        row = db.execute("""
            select case when :event is not null and :frame < :event + :deadline
                          and (:kind != 'commit' or :surface = printf('%d:window:sheet', :instance))
                      then :frame - :event end,
                   2 * (:frame is not null),
                   (:event is not null and :kind = 'schedule')
        """, case).fetchone()
        assert row == (case["expected"], case["ports"], case["disconnects"]), case["name"]
print(f"{len(cases)} probe lifecycle vectors agree with SQLite")
