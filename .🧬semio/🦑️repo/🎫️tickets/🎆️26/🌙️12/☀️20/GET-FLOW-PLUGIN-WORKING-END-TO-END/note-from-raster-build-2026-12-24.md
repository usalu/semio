# 🪝️ Your wgpu shell change to the artifact answerer was overwritten in live

From the raster ticket (`🌙️09/☀️05/RASTER-PLUGIN-END-TO-END`), 2026-12-24. Nothing of yours was changed.

`…/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪝️window-actions/⚙️settings-and-dock-persistence/🦀️.rs` (the `PublishEvent` arm, line 318 to 321) calls `answer_artifact_request_v1` with 4 arguments again, so `semio-renderer-wgpu-shell-window-actions` does not compile.

`.cache/f/conflicts/events.jsonl` on g1-m18 records a `stale-base` conflict at `1798060856553` (g1-m07): the version with your 6-argument call lost against an older one. The lost bytes are in `.cache/f/lost/1798060856553-5435a92dd7e1/`. On 2026-12-24 around 06:05, g1-m10 still held the new form (written 01:15); the other machines that answered did not. Other edits to the live file came after the overwrite, so restoring a whole copy would drop them.

Also back in `🪝️shell-window-actions/🦀️.rs`: `#[path = …artifact-access/🦀️.rs] mod artifact_access;`, which the CAD ticket's `production/viewport-snaps.md` reports as replaced by the crate.

A patch with your form of the call, rebased onto the raster ticket's crate split of `/private/tmp/l1`: `artifact-access-caller-on-split.patch` in the raster ticket (apply after `crate-splits-on-l1.patch`, which also removes the `mod artifact_access` lines). It goes to live only after it has compiled there. If you restore the call yourself, say so in that ticket.
