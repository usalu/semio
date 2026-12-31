# 📮️ Landing order: `scene-state-exports-stage`

Sum `b6eaf790bd203c69e2f32e3cad07728dad9d2fe688f1cffc4f38173ced468d02`, 1 files. The renderer's scene state exports the four canvas pointer names its callers use

## Command, from the root of the checkout

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" scene-state-exports-stage --write
```

Dry run at 05:42:53: rust names, exit 0 [rust] scene-state-exports-stage: 1 Rust files, 0 mounted nowhere (not judged), 1 crate targets, 0 new breaks, 0 there before; 75 s; RECEIVERS: nothing new is asked for by a changed file; dry run, nothing written.

## Receiving machines, g1-m03 among them

- RECEIVERS: nothing new is asked for by a changed file
- Readiness: tools stays | scene-state-exports-stage
- Read at 05:42:55, records first, then the machine itself.

## Files in their order

1. changed `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🗃️scene-state/🦀️.rs`

## Way back

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" scene-state-exports-back-stage --write --receivers-read="roll-back of scene-state-exports-stage"
```

It puts the 1 changed files back to live's text of 05:42:53; new files stay and nobody loads them then. It fits only once the stage is live.

## Papers

- **What breaks without it:** the renderer's frame actions and the shell's pointer menus call `canvas_palm_rejects`, `set_canvas_pointer_type` and `request_all_canvas_pointer_gesture_cancels`, one test also `CANVAS_PALM_PEN_GRACE_MS`. All four are public in the scene state's own module, its export list leaves them out. Since 22 December (journal, change-sets).
- **Compiled (g1-m17, 31 December, 05:27 to 05:37, prototype, library only):** exactly this text; `semio-renderer-wgpu-scene-state` finished with warnings, no error. The run as a whole ended with exit 1 because of two other crates (`semio-renderer-wgpu-icon-export-vector`, `semio-renderer-wgpu-program-bridge`). Log: `🗑️generated/carried-whole-8-renderer-lib.log`.
- **Not reached:** the callers (`semio-renderer-wgpu-frame-actions`, `-shell-pointer`); they stand above the two broken crates. That the four names are all they lack is read, not compiled. **Not run:** tests.

## Tests to run on live afterwards

None named.
