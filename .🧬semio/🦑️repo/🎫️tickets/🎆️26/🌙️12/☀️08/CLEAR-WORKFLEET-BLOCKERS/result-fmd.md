# Lane FMD result (12/12 01:58, 12/12)

## Root cause
The "store-replacement.quote" label is stale: the maintenance ladder sets that stage and never resets it, so publication turns are mislabelled. The real volume is typed ingress: every original construction (`stepped`/`built`) costs ~40 KB and ~46 items per turn, and the ingress paid one construction per catalog row (tool qualification compared ONE row per unit) and ~8 per receipt string (alloc + 64-byte fragments per field). Later verbs (setCamera, framework verbs such as pick) scan more rows, hence 471 KB vs 341 KB for addNode.

## Done (generic runtime, 2 files)
- `🎮️command/🎟️typed/🎟️proof/🦀️.rs`: qualification walks up to 1024 compared bytes / 512 rows per paid unit (pure shared `scan` for quote and step).
- `🎮️command/🎟️typed/📥️admission/🦀️.rs`: receipt-string admission does allocs plus up to 256 copied bytes per paid unit (pure shared `plan`).

## Verified by (ran)
- 3D `command_cost` (`🗑️generated/fmd/3d.log`): ALL pass. setCamera 924,040 B / 927 items (ingress 471 KB -> 244 KB), 72 host turns; addNode 556 items (ceiling 585), 44 host turns; pick 299 -> 342 items (bound 344, narrow).
- 2D `command_cost` (`2d.log`): 13 pass, 1 fail. Press/pointerDown bytes, hover items, setCamera items, addNode items now pass.
- `check -p semio-plugin-command` green.

## Not done
- 2D `a_pick_refreshes_only_the_bodies...` fails only the phase ceiling: retirement 1 turn 88 items vs 74 (settle-turn maintenance retirement, not ingress). Ceiling not raised; not chased (needs per-owner retirement item trace).
- 3D pick has little headroom (342/344).
- Stale stage label (maintenance ladder never resets `maintenance.store-replacement.quote`) not fixed.

INSTALL REQUEST (FMD): runtime Rust (typed qualification + admission) for next wasm/install.
