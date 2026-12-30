# 🛟️ Hand edits in the stage overlays, 29 December, 03:37

Copies: `~/.local/share/semio/overlay-hand-edits-2026-12-29/` (`index.tsv` all copies, `hand-made.tsv` the group to look at, per overlay with path, time, stage). Scripts: `overlay-hand-edits.py`, `overlay-hand-edits-groups.py`.

Looked through: 35 overlays (all but the 3 newest), files changed after the last refresh of their overlay, differing from live and from their stage. 29,676 copies (APFS clones), 0 bad checksums, nothing unreadable.

| found nowhere else (no git object, no stage `base/` or `tree/`, no rollback or rescue folder) | copies | distinct |
|---|---|---|
| all | 675 | 399 |
| made by tools (`.jsonl`, lock files, generated folders) | 236 | 155 |
| made by hand (sources, tests, texts, scripts) | 439 | 244 |
| of those, written inside the overlay after its refresh | 0 | 0 |

All 439 keep a modification time older than the last refresh: the sync, which keeps the time of the live file, laid them; an edit in the overlay would have a newer time. They look like earlier unpublished states of live files that live has moved past (inferred, not proven: a tool that keeps times would look the same). Most are `.rs`; by overlay see `hand-made.tsv`.

Not found by this pass: a file edited before the last refresh and left by it (its change time is older than the refresh). The staged collector reads such a file (its time differs from live) and rescues it, so a second full pass is worth it only if `overlay-collector-stage` is not live and the mark is not applied at 08:28. It would take hours.

Left out: `node_modules`, `target`, `.git`, `.cache`, `⚡️cache`, `🗑️generated`, symbolic links.
