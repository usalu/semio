# Dashboard Session Projection Deduplication

The daemon can send the same session through an attached roster and a later subscription receipt. The terminal previously advanced its Overview revision and rebuilt the tiled mount on every identical visible receipt. Identical terminal receipts also invalidated the work panes, which could schedule fresh ticket, goal, claim and agent reads.

The session map now advances its presentation revision only when a row changes. An existing output window remounts when its session metadata changes. A hidden task reopened from the same cached row still creates and mounts its output window. The receipt reducer continues to observe every launch and stop event, and a final empty attach page still refreshes the panes when the roster settles.

The ticket's `dashboard-session-projection-probe.py` compiles the live session map, window projection, and actual paginated roster and individual receipt arms with counted presentation ports. The closed `projection-deduplication.json` fixture lives in the shared dashboard session fixtures. SQLite independently calculates expected work for those same facts.

- Before the change, 64 identical terminal receipts caused 64 revision increments, 64 whole-layout remounts, 64 pane refreshes, and 64 work-plane invalidations. Repo run `20261217T071639039Z-94912-whs3tp`.
- After the change those four counts are zero for that burst. All 64 launch and stop observations still occur. A real exit followed by identical receipts produces one update. All ten cases passed in the 384 MiB exact Rust run `20261217T071721863Z-95464-e2z7b0`.
- SQLite matched all ten work counts in `20261217T071647369Z-95039-v4nuj3`, and Ajv validated the fixture and schema in `20261217T071730850Z-95592-hr6sid`.

These counts measure eliminated work in the live reducer, using a headless layout and reader harness. Full UI latency, mounted socket delivery, and physical platform integration remain unmeasured.
