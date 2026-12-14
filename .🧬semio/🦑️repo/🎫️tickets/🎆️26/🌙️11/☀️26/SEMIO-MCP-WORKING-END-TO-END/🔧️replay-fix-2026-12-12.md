# Replay Fix 2026-12-12: semio-os-store-replay

Root cause: the 15:24 stale replay overwrote two files with the HEAD (05:26) content, which predates the batched fold-step API. `HistoryFoldJob::original_step_demand(body)` and `step_original(native, body)` (callee) lost their `items` parameter, but the callers in `store/replay/supersession` (`original_step_demand(body,1)`, `step_original(control,body,1)`) still pass it. That gave the three E0061 errors.

Decision: the git index holds the newer, consistent batched versions (blobs 1079c3b2 and 0b3d45e6). The callee and the hydration caller were restored from the index. `supersession` was left unchanged.

Files restored (originals backed up in `🗑️generated/replay-backup/`):
- `🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition/🔁️fold/🏗️birth/🎟️original/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📜️history/💧️hydration/📥️fold/🦀️.rs`

Check: `repo cargo --store=shared --configuration=prototype -- check -p semio-os-store-replay --tests` exits 0.

Note: other files still differ between index and worktree (e.g. `hydration-types-constructors-and-drive`, `value/retirement`), so the stale replay may have affected more.
