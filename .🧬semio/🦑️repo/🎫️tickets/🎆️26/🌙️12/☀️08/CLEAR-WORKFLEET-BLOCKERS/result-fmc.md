# Lane FMC result (12/12 ~01:00)

## Done
- Window-config publication units now chain inside one host turn with the same bounded `store_unit_run` the Artifact/Config/Draft lanes use (budget = the turn's funded body grant and work quote; stops on no progress/blocked/published).
  - `🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs` (WindowConfig arm replaces `single(...)`).
  - `🔌️plugin/🪟️window/🎚️config/📜️contract/🔏️pack-authority-and-publication/🦀️.rs`: `ErasedWindowConfigPublication::last_turn_work` (generic, delegates to the batch publication).
- Generic runtime, not FEM-specific.

## Verified by (ran)
- `check -p semio-plugin-instance-app` green.
- 3D `command_cost` (`🗑️generated/fmc/3d.log`): 7 pass / 2 fail. setCamera now 78 host turns (ceiling 95) and 15 settle turns (ceiling 20), was 115/25; items 1180 (ceiling 1250), was 1447; bytes 1,151,180 vs ceiling 1,086,000 (was 1,172,813; ingress 471 KB is typed-ingress, FMA area). addNode 47 host turns, settles; fails only items 667 vs 585 (store-replacement quote).
- 2D `command_cost` (`2d.log`): 9 pass / 5 fail. hover and pointerDown: 64 host turns (ceiling 99, was 104-105) PASS on turns; remaining fails are bytes/items: pick press 584,503 B vs 570,400, pointerDown 573,074 B vs 570,400, hover 887 items vs 871, setCamera 1252 items vs 1245 (bytes 1,147,666), addNode 667 items vs 585.

## Not done
- Residual reds are copy bytes/items, dominated by `maintenance.store-replacement.quote` and typed ingress (~470 KB setCamera, ~373 KB pick); not window-config. Ceilings not raised.

INSTALL REQUEST (FMC): runtime code (typed-operation-unit, window-config contract) changed; include in next wasm/install.
