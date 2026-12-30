# Promotions of 2026-12-23

`SEMIO_REPO_SEAL=promote` over `🚪️door/📜️script.ts repo`, offline. Tell whoever applies a turn before promoting.

| time | dependencies entry | contents |
|---|---|---|
| 00:24 | `dd16c950` → `fc56cd35` | turn 5b |
| 00:41 | `fc56cd35` → `0217beab` | ab80's retention patches, progress notes, turn 5 (all sealed files equal live) |

Way back, one step: `python3 -I way-back.py --apply` restores the pointers from before 00:24 (without `--apply` it only lists). Good while those snapshots exist, that is until one further promotion. `between-20261223` holds the pointers of 00:24. Checked without `--apply` only.

Promotion 3, 03:1x: dependencies `0217beab` → `7f9ae139` (failure cause in the run record, the standing-install rule, ab80's idle and lane-store files). `before-3/` holds the pointers from before it. `way-back.py` still restores the state before 00:24 and no longer can once those snapshots are pruned.

Promotion 4, ~04:1x: dependencies `7f9ae139` → `cc3b224d` (native run slices, MCP start on the present generation, image growth inside a command, ab80 pressure rules, retention patch 4). `before-4/` holds the pointers from before it.

Promotion 5: dependencies `cc3b224d` → `90eb69ea` (pointer repair in `dependencies`, image growth inside a command, lock-named cache entries kept, size journal, ab80 snapshot lanes, short capture names, reshare, lane retention). `before-5/` holds the pointers from before it.

## Promotion 8 (05:42)
Door `d71df89f8def` (unchanged); dependencies `9ea63d106dcd`, runtime `9c18d9e5baed`, current `6f20b5e7387d`, pinned `22f70f74f078`, utility `684961dfd11e`, cache `b7d11d28de1e`, ledger `bde811229bc8`, task `fbe15a7edfdc`. Every sealed file equals live. Carries the snapshot fallback, the promotion-due line, ab80 home files and the lent-grant booking repair. `before-8/` holds the pointers from before it. Installed binary checks: all five exit 0.

## Note for promotion 9 (2026-12-23)
The install that took its snapshot at 07:36 promoted entries itself: dependencies `fbdd19bc3c45`, runtime `055ebb99d219`.
