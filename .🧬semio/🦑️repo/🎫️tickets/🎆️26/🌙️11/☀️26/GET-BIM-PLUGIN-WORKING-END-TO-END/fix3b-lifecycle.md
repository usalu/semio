# Fix round 3b: the six `PluginLifecycleFailure` tests of cycle 64 (no build run)

`F` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`, `S` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## Step 1: the faults (log `model-test64.log` lines 133957, 137021, 137029, 137034)
| Test | Fault | Class |
|---|---|---|
| `bim-gesture-app` (fixture `:279`), `a_wall_is_typed_through_the_entry_field...` | `interactive-job.publication-stalled`, operation `engagementInput`, 4096 units, `[0, 1040938, 1999946]` | A: presence reservation stall |
| `bim-plan-window-isolation`, `two_plan_windows_keep_their_own_storey...` | same, operation `setView` | A |
| `history_edits_end_to_end` (`acceptance-policy-pump-and-drive:112`) | `value.refusal` / `unsupportedOwner`: `original operation has no authored conflict path issuer` (+ terminal close `selected original birth must run before the general retirement effect`, a consequence) | B: different fault |
| `conflict_history_edits_end_to_end` (`:117`) | same as above | B |

## Class A: explained by fix3-lifecycle.md, not a new defect
Evidence the cycle predates the fix: cycle 64 ran 19:41-21:45; the edit of `F/🫧️transient/🧵️publication/🧬️native/🦀️.rs` is stamped 19:53, and the framework is compiled at the start of a cycle. The panic numbers (fuel 1,999,946, copy 1,040,938 = 1 MiB minus scope headroom, nothing spent) are exactly the ones fix3-lifecycle.md derives for the hardcoded `1<<20` reservation. The file no longer contains `1<<20` (phases 1, 2, 7 use the owners' quotes). Nothing further changed for these four; cycle 65 verifies. If they stall again after the fix the last wait note names the next phase.

## Class B: history acceptance (not the gate/loan mismatch)
- Not the `mounted-run-and-pump` gate/loan issue: that file (`F/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🏃️mounted-run-and-pump/🦀️.rs`) is unchanged since 12:24 (line 188 still gates on `cx.retained_grant().maximum_items`), the gate only produces the stall of class A, and the history faults are a `value.refusal`, not a stall. The gate suggestion in fix3-lifecycle.md stays optional and unresolved by the peer.
- Cause: `ArtifactOperationWire::targets` (`🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📥️lifted/🧵️operation-wire/🦀️.rs:124`) refuses when no `original_target` is installed. The document lane gets one from `persisted_operation_wire` (`F/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs:201-204`, whole-document fallback). The window-config lane does not: `bounded_window_config_store_owners` (`F/🪟️window/🎚️config/📜️contract/📐️owner-contract-and-mutation/🦀️.rs:44`) replaces the whole wire by `O::native_operation_wire()`, and bim's macro returned `canonical().with_original_encoded_binary_receiving()` without a target (`S/🖌️render/🪟️window-config/🦀️.rs:165-167`). Every edit of a window-config store (causal envelope shape in `store/🧵️operation-wire/📤️edit/👁️.rs:13,28`) then refuses. The fem plugins and the framework fixture install the target on this wire; bim did not.
- Fix (bim): that wire now also `.with_original_target(store::os_store::whole_document_target::<Self::Mutation>)` (same helper and path the graph editor uses, `🗄️stdio/.../🧿️semio/.../🕸️graph/✏️editor/🦀️.rs:57`), the window config is one conflict domain.

## Files changed
- `/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖌️render/🪟️window-config/🦀️.rs` (one line). No framework file changed by this round.

## Unverified
- Not compiled. That the history acceptance reaches a window-config store (a mounted plan window publishing a config edit during the pump) is inferred from the refusal text, since the only wire in bim lacking a target is this one; if cycle 65 still shows the same refusal, the next suspect is another store lane whose wire is built outside `persisted_operation_wire` (log the store's schema in the refusal).
- The note, draw and energy plugins have the same target-less window-config wire; untouched (not my scope, no failing test).
- Class A confirmation needs cycle 65.
