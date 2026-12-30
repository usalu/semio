# Modal viewport pointer cancellation

In `🌐️World3dHost/👆️pointer-and-drop/🔶️active-utility/🟦️.ts`, a mouse or pen press on an active engagement sends `worldPointerDown` immediately; a touch sends it after the held press travels. `World3dHost/🟦️.tsx` forwards `pointercancel` to `handlePointerUp` and then `releaseEngagement`. If the held down was already sent, the release clears its local press but deliberately forms no pointer and sends no `worldPointerUp` or cancellation action. It also does not clear a pending coalesced move in that branch.

The active Lowpoly modal operation handler `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️operation/🦀️.rs` stores `operation.drag` on `worldPointerDown`, uses it for moves, and clears it on `worldPointerUp` or when the operation is cancelled. Therefore a browser/OS cancellation after a delivered down leaves native drag state alive; a delayed coalesced move may also arrive. This is a source-proven transition mismatch, not a fresh browser reproduction. Sending an ordinary up as a workaround would be incorrect: a click without travel confirms the operation.

The existing neutral `🧪️tests/🧫️fixtures/engagement-gesture.json` covers a touch cancellation before its deferred down and expects no actions, but does not cover cancellation after a mouse/pen down or after a touch has travelled. A proper fix needs an explicit cancel/abort contract and ordered clearing of pending motion, plus fixtures for before/after down, touch/mouse, subsequent movement, and no document commit. No implementation or test execution was performed in this audit.

## React cancellation implementation

The shared World3d engagement schema now declares the optional `engagementCancel` capability and strict `worldPointerCancel` payload `{ pane }`. The React host tracks whether the press was actually emitted, clears coalesced pending moves, and serializes cancellation after already queued actions only for guests advertising that capability. An untouched deferred touch sends nothing.

The neutral gesture fixture covers mouse and travelled-touch cancellation and unsupported guests; the existing fixture covers deferred touch. A controlled in-flight test proves pending moves are dropped and an already delivered move precedes cancellation. Ajv independently validates the payload against the schema, and the fixture uses Three.js camera geometry. Focused Vitest run `20261227T142645110Z-55911-tduisv` first failed the two new cancellation cases, then `20261227T142806969Z-66474-r7z7dk` passed all 23 tests. Native cancellation and integrated browser behavior require the coordinated Rust slice and release.

## Pinch transfer and pointer identity

A second finger beginning a pinch abandoned the original local press without notifying a capable guest. Pinch transfer and pointer cancellation now share the same ordered cancellation and pending-move cleanup. Deferred touch and guests without the capability still receive no cancellation. The active press records its pointer identity so another pointer cannot cancel or release it. Existing capture and gesture-recognizer release handling are unchanged.

Neutral pinch and foreign-pointer cases reproduced two failures in `20261227T142952824Z-79616-heww4v`; `20261227T143108490Z-89532-n01mic` passed all 28 focused tests, including both cancellation paths under an in-flight move with another move pending. Integrated browser testing remains dependent on the native action and release.

## Lowpoly owner and release witness

The Lowpoly action is declared as view input and admitted as a migrated Config-only tool. The native command drops an active drag and restores its exact start value while retaining the rest of the open operation. An idle cancellation produces no transition. The existing dispatch ownership fixture now includes the command and its wire identifier.

The exact Rust operation code was red before the method existed (`20261227T142645353Z-55956-zav9wm`) and passed afterward (`20261227T142734949Z-62249-i4v6m4`). Both neutral trajectories also checked their expected displaced values using Three.js vector math. The dispatch fixture passed (`20261227T142748752Z-63984-3ap7u1`) and 11 changed Lowpoly Rust roots parsed (`20261227T143133370Z-92517-s6wll0`). The 36-suite Bun source sweep passed 151 tests and 957 assertions (`20261227T143219735Z-98266-5hluv2`). The engagement suite uses the repository's Vitest setup, because Bun's lightweight test compatibility layer does not implement its global stubs.

The `modal-extrude-cancel` browser journey uses Chromium's touch cancellation. It requires the preview to move with the held finger, then checks the exact pre-drag preview, the still-open operation, explicit confirmation and a single undo/redo history step. Journey discovery passed (`20261227T142845679Z-71329-tiig0s`). The current release artifact remains pending, so the browser journey and compiled native integrations have not run.
