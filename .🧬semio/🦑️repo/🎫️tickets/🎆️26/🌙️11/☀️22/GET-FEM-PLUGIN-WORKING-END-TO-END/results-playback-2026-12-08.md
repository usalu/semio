# ⏯️ Results playback rows (2d.res.play-pause, space-toggle, loop), 2026-12-08

Status: diagnosed statically, NOT verified live. The 2D dev server (127.0.0.1:6086) stayed down for the whole 150 min polling window (13:11 to 15:41), so no row was rerun and no file was changed.

## Findings

- `pauseButton=false` is not the failure. The same text was in the passing 2026-12-07 matrix run (feature-matrix-v3.md line 234: `distinct=8 pauseButton=false frozen=true`, PASS). The Results panel renders a pressed toggle (`playing_toggle` in panels/results/🦀️.rs, mtime Dec 4) whose accessible name stays "Play", so no button named "Pause" ever exists; the check only reports it. The real failure is `frozen=false`: the second click did not stop the animation.
- The 12-08 `2d.res.loop` screenshot shows the Play toggle still pressed with the phase moving, i.e. playback was still running after the play-pause row. The three rows form one chain: pause not applied -> space-toggle `ensurePaused` cannot reach paused ("could not reach the paused precondition") -> loop select of Ping-Pong reads back "Loop" (setResultAnimation `loopMode` not applied while the clock runs). Step +/- and Speed pass (they act while paused or only read back the field).
- No product change explains it. Since 2026-12-07 02:30 the only FEM changes are Cargo.toml/lock and aggregator `🎞️results/📦️packages/🦀️rust/🦀️.rs` (24 lines of re-exports). `set-result-animation` (Nov 29), `result-animation-tick` (Nov 28), the Toggle element (Nov 19), and the select/panel code in the results panel are unchanged. The command logic (`merge`, `set_result_animation_step`, tick parking) correctly handles `playing=false` and `loopMode`.
- Shell changes since 12-07 (window-pane-exclusivity, window-chrome, safe-area, etc. under 🧰️framework/🔨️modules/🖱️ui) do not touch Toggle or select controls. The panel is docked (not transient) in the screenshots and the Loop select is visibly present, so the popup/transient-panel/Escape-arbiter theory is not supported by the evidence.
- The 12-08 runs carry `[stallprobe]` console output (1008 errors in the play-pause row, 192 at boot): the instrumented build is the same condition as the command-stall rows ("no effect before timeout; via command"). Most likely cause: while the playback tick chain (re-dispatch every ANIMATION_TICK_MS) runs, a user-issued setResultAnimation (pause, loopMode) is queued behind/starved by ticks or lost, beyond the harness window (frozen check is ~1.5 s + 3 frames at 600 ms). This belongs with the command-stall investigation.

## Not done / next steps (need the server)

1. `node run.mjs 2d --only 2d.res.play-pause --out 🗑️generated/res-1208/p` and measure pause latency (time from click until frame hash stops changing; read `fem2d-play-results.transport.play` aria-pressed).
2. If the pause eventually applies (latency), fix the shared queueing cause (stall agent); if it never applies, inspect `T::captured(cfg).or_else(remembered)` in `set_result_animation_step` against the tick's `T::current(cfg)` (a stale `remember` could keep `playing=true`).
3. Optional harness hardening (no evidence needed): `toggled` in play-pause should also accept `aria-pressed=true` on the Play toggle, since a "Pause" named button never exists.

## Files changed

None (this report only).
