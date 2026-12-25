# Paint crash and UV camera, 24 December 2026

E = `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any`
P = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`

## Causes (read from source)

1. The UV view's `setCamera` `{camera: {x, y, zoom}}` did not decode. A refused action left its producer in the one `OriginalTypedCommandSource` of the instance. The next action (the paint press) continued that production with another action string: `typed producer changed its original action storage or factory`, guest dead. Any refused action did this, not only the camera.
2. Lowpoly decoded only the 3D camera.

## Changes

- Framework `P/🎮️command/🎟️typed`: `settle_refusal` holds a semantic refusal until the source's custody has returned (`refused_turn`), then reports it. Used by the four entries: `dispatch_action`, `dispatch_command` (`P/🧵️instance/🧷️command-routes/📥️staging/🚦️actions`), `handle_response_action`, `handle_intent_frame` (`P/🧵️instance/🔌️plugin-app-impl`).
- Lowpoly: `SetCamera` takes `position`/`target`/`fov` or `plane` (`[x, y, zoom]`), kept per user in the utility parameter `uvCamera`; the UV scene publishes it and drops the framing once it exists.
- Lowpoly: Escape on the canvas now aborts an open paint stroke (before, the release still committed it).

## Build

`P` is NOT in `frozen-sync.txt`: its live folder carries other sessions' changes that need unsynced framework crates. The three changed files are patched copies of the frozen ones in `~/.lp/overlay/🧰️framework/…`. Delete these three overlay files when `P` is refreshed in the frozen sources, otherwise they hide newer live code.

## Tests

`E/✏️editor/🧪️tests/🔌️mounted/sequences.rs` (8 sequences, data `sequences.json`), run `test-paint` in the lane.

## Not covered

- A UI intent arriving while an action command is still being produced would share the same single source (not observed).
