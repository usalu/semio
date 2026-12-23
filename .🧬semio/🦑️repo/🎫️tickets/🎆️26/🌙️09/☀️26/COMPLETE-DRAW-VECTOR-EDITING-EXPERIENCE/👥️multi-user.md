# 👥️ Multi-user and groups (round 4)

## Round 5: assumptions settled

### Failures first

- **Two tabs of one signed-in person share one undo stack against a hub.** The hub actor is `HMAC(space, user, session kind, device instance)` (`🌎️hub/🏗️bootstrap/🔑️access-grants/🧱️types/🦀️.rs:71-78`: "Every session of the same principal is the same author"). The browser port takes its device instance id from `localStorage` (`🏛️ShellHost/🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts:60`), so tabs share it. wgpu passes its per-process shell session id (`📒️directory/📨️command-dispatch/🦀️.rs:246`), so two native windows stay apart. **Not changed:** this is a product choice (own your edits after reopening, against undo per window). The decision is needed from the hub/durability owner.
- **`hubDeviceInstanceIdV1` is exported and imported but I found no definition** in `🧰️framework`. Likely a type error on the first TS check.
- **The paired-editor test was wrong** and is corrected: `paired_registered_apps` opens both replicas with `LOCAL_ACTOR_ID`, so each would have treated the other's edits as its own and undone them.
- Still nothing compiled or run.
- The veil stays on the transformed box: groups have no outline in the scene.

### Undo is scoped to the actor

- Undo picks the last applied document edit whose `actor` equals the store's own: `🏪️store/⚙️engine/📥️lifted/🏪️store/↩️supersede-undo-redo-and-backbone-pump/🦀️.rs:199` and `🧱️store-components/…/📒️store-log-operations/🦀️.rs:619-620`.
- An edit's actor is the mutation's `author_id`, else the store's actor: `…/📬️store-owners-batch-fold-and-history/🦀️.rs:450`. The store actor is fixed when the app is opened (`🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs:304`); `ActionMeta.actor` does not override it.
- Shell actors are `user:{userId}#{sessionId}` (`📇️directory/🪪️identity/🦀️.rs:22`), the session id being random per tab (`…/🪪️identity-and-directory-state/🟦️.ts:56`) or minted per native process (`…/🔖️identity-and-types/🦀️.rs:13`). Without a hub, two windows therefore keep separate undo stacks.

### Replay after re-pairing

- `attach_backbone` (supersede… `:268`) pumps the queue, then announces genesis and the **whole committed log**: edits in log order, then history transitions (`…/📒️store-log-operations/🦀️.rs:485`). Edits made while detached are covered by that.
- The receiver's causal DAG applies each mutation once; a known one is a no-op after an equivalence check (`🧳️bundle/🦀️.rs:668`), and one whose dependency is missing waits. An open tool transaction is not announced.

### What the hub does differently

- A socket may only send envelopes authored by its own actor (`🔌️document-socket/🦀️.rs:291`), so a client never re-announces the whole log. It resends its own unacknowledged batches.
- Catch-up comes from the hub's log at join, under the origin `hub.catch-up`.
- A resend on a new socket is acknowledged by the engine's idempotent replay and not relayed (`🧱️types/🦀️.rs:126`); a replay on the same socket within the guard window is refused (`🛢️db/🔒️security/🦀️.rs:605`).
- Existing coverage: the socket-grant law (one batch, resend after reconnect). Added: `🌎️hub/🧪️tests/🔬️bin-unit/🧭️open-plan/🔬️unit/🛰️offline-peer-laws/🦀️.rs` (three batches missed by a peer, order, once; all resent, no new commit). It runs the real hub server on a loopback port; no draw editor is attached to it.

### Also done

- A node drag shares every reshaped path: at most 32 contours and 256 points, new presence field `breaks`.
- A peer without a roster label is shown as "Guest 2" / "Gast 2".
- Canvas long press: tests for one cancellation, no release or click afterwards, and no wait during or after a pinch. A cancelled pointer now resets the finger count.

## Failures and gaps first

- **Nothing was compiled, type-checked or run**, in either round. Every test is written, not run.
- **"Disconnect" is detach and re-pair of the in-memory backbone**, not a hub or network transport. Presence is delivered by the fixture roster ingress, not by a hub.
- **wgpu long press on the canvas** cancels the running canvas gesture and opens the context menu. It stays out of the way while a canvas text field is open.
- **Only the press carries the pointer type** to draw's hit test. Hit radius 22 px under a finger (8 px otherwise); handles are not drawn larger.
- **Other plugins receive `pointerType`** and ignore it; none of them uses it.
- **The veil follows the group's transformed box**, not its outline: content inside that box stays undimmed. Stroke width is not counted.
- **wgpu canvas-2d cursor registry** (`🏛️host-base/👕️canvas-surfaces`) has no test.
- **A throttled last outline can stay stale** while the pointer is held still (one sample per 66 ms; the end always clears it).
- **Cross-check** covers group box and placement (three.js). `👥️concurrent-edits/🔣️.json` is a rule table without geometry; `presence_outline` has no twin.

## Test files

TypeScript:

- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️concurrent-edits/🟦️.ts` (draw-js script segment `concurrent-edits`)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧪️tests/👆️pointer-type/🟦️.ts`
- `…/📐️Canvas2dHost/🧪️tests/🎡️wheel-intent/🟦️.ts`
- `🧰️framework/🔨️modules/🕹️interaction/👆️gesture/🧪️tests/🔬️unit/✋️palm-guard.test.ts`
- `🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer/🧪️tests/gesture-abort.test.tsx`

Rust: `🔬️unit/👯️two-editor-laws`, `🔬️canvas-tool`, `🔬️gesture-operation-owner`, draw presence unit, `👆️text-touch`, `🔬️wgpu-canvas2d`.

## Rule: another author changes the document under my gesture

"Another author" includes my own undo/redo. "Out of reach" means removed, locked, hidden (directly or through a group) or, for path points, a path whose segments changed.

| Running | Change | Result |
| --- | --- | --- |
| Layer drag / transform | some grabbed layers out of reach | goes on with the rest, notice "some" |
| | all out of reach | gesture aborts, notice "nothing changed" |
| | a grabbed layer moved into another grabbed group | follows the group, no notice |
| Node drag | grabbed path reshaped, removed or locked | its points drop out, notice |
| Gradient drag | layer out of reach | aborts, notice |
| Pen draft | continued path reshaped or out of reach | draft survives as a new path, notice |
| Text draft | layer removed, locked or hidden | on commit the text becomes a new layer, notice |
| Delete / nudge (command) | part of the selection out of reach | applies to the rest, notice |
| | everything locked or hidden | refused as before ("Unlock and show…") |
| | everything removed | nothing happens, notice |
| Press on a selection | same as delete | same |

Before this round any document change abandoned the whole gesture. Now only another app instance, another utility, or an in-flight hit test does.

Notices are `Effect::Notify` with EN/DE labels `selectionPartlyUnavailable`, `selectionUnavailable`, `pathContinuationUnavailable`, `textLayerUnavailable`.

Changed tests: `selection_grab_preparation_…` (no longer expects an error for a partly missing or locked selection) and `drawing_preview_…` (a live gesture outlives a remote change).

## Presence

- Pointer contract: optional `pointerType` (`pen` or `touch`, absent for mouse and keyboard) on canvas pointer commands, React and wgpu.
- `DrawingPresence` gained `outline` (flat polyline, at most 256 points) and `transform` (matrix of the running move), in all schema files. New mutation `gesture`. Presence only, never document history.
- The preparation factory was missing, so draw's presence lane was denied before. It is added.
- The gesture job publishes on change, throttled, and clears when the gesture ends.
- Painting: up to 16 peers, 32 selected layers each, selection box (moved by their running transform) with their name, plus outline, in the roster colour. These are overlay records, so both hosts paint them. A peer who leaves drops out of the roster and so off the canvas.

## Groups

Depth navigation already existed (`🎚️transform-and-layers.md`). Added: veil outside the entered group's transformed box, newly drawn objects (and typed text) land inside it at the same canvas position, status line "Group: A › B". "Entered" means the group around the first selected layer. Select-behind belongs to the brush agent.

## Other leftovers

- wgpu palm rejection: a finger going down on a canvas within 400 ms after the pen lifted is ignored.
- Vitest: three files from round 3 were picked up by no config. Added to their configs; `wheel-intent` moved to `📐️Canvas2dHost/🧪️tests/🎡️wheel-intent/🟦️.ts`.
