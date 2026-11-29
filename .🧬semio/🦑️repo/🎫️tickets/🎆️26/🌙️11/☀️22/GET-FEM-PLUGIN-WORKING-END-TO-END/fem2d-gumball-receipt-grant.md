# FEM 2D gumball translate / scale-axis: "semantic receipt differs from original receiving grant"

Status: NOT reproduced natively, root cause NOT confirmed, no product change made. NOT READY FOR WASM (nothing to rebuild for).

## What was done
- Added the native law `gumball::a_streamed_translate_or_axis_scale_keeps_the_artifact_tree_window_refreshable` (2D `🎮️commands/🧭️gumball/🧪️tests/🔬️unit/🦀️.rs`, binary `editor_app`). It drives the mounted typed-command path: streamed translate of `ridge` (two stream ticks, commit), streamed axis scale of `n1`+`ridge`, re-renders the artifact tree window (wide tree view, 512 viewport rows) after every tick and commit, asserts one history row per committed gesture, then undoes both and re-renders.
- Result (private lane `C:\t\g2`, `-j 3`, build 33 min): PASS, 1 of 1, 11.3 s. The fixture path does not fault.
- Runner: `gum2d-law.sh` (needs `--config "build.build-dir='C:/t/g2'"`; the repo `.cargo/config.toml` default build-dir is a lane shared with other agents and blocked on its lock).

## Reading of the cause (unverified)
- The error is raised in `🧵️job/🛬️receiving/🧾️scope/🦀️.rs:18`: a grant axis above the issued one, or accepted spend not fitting the grant. The scale-axis row's other error ("original close demand exceeds the remaining Source grant", `🧵️job/♻️retirement/🎟️context/🦀️.rs:14`) points to the same shrunken/over-wide grant family.
- Prime suspect: the scope-quote change `with_native_receiving_exact` / `OriginalReturnScopePlan::quote_with(.., exact)` (stock `🎟️scope/🦀️.rs`, context `🦀️.rs:229`, `🛬️owned/🦀️.rs`), now used by `admit_original_construction` (`🏭️construction/🦀️.rs:217`) and the child operation unit. In exact mode the held credit is no longer clamped to the quantum, so a scope can be served and accept spend wider than the turn's issued grant. Not proven.
- Other changes in the same build window that were ruled neither in nor out: typed-command mount fix (`⌨️typed-command/🦀️.rs`), `close_ledger_receipted` handoff, tree window row retries (mtime 02:25, probably after the wasm build).
- The fixture caller differs from the wasm guest actor (`OriginalActorContext::dispatch_step`, `[actor] original-turn.semantic` in the console), which is why the law is green. A guest-level native law (reactor runtime with the real actor entry and the 2D app) does not exist for the tree window refresh; that is the next step to reproduce. Alternatively capture the grant/original/progress inside `settle` in a wasm build.

## Not done
- No fix, no neighbouring-law regression run (no product code changed).
- The browser matrix (`node matrix-v3/run.mjs 2d --only gumball.`) was not run.

## Files
- Changed: 2D `🎮️commands/🧭️gumball/🧪️tests/🔬️unit/🦀️.rs` (new law, helpers `node_target`, `panel_projection`).
- Added: `$T22/gum2d-law.sh`, this report.
