# Qualify: "Original child read qualification source changed"

## Refusal site
`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪆️child/📖️read/🦀️.rs`, `ChildReadCursor::verify`. It compares what the first (Bind) turn recorded with the current turn: lender, ordinal, parent identity, child identity, capability, parent revision, child revision. The 4 other layers that feed it agree across turns by construction: `OriginalChildMemberLookup::verify` already pins parent reference identity, child root, key, operation identity and revision with its own message, and the capability is a `static`. That leaves the lender as the only value compared by an unsound primitive.

## Root cause (analysis, not browser-confirmed)
`std::ptr::eq(self.lender.unwrap(), lender)` compares two wide `&'static dyn ChildReadReferenceLenderV1` pointers, so it also compares the vtable address. rustc may emit a vtable copy per codegen unit, so the same static lender coerced at two call sites (`next_demand` in the quote closure, `qualify` in the effect closure of `CadAddObjectWork` and `CadChildEditWork`) can compare unequal. The wasm prototype build uses many codegen units and a different partitioning from the native test binary, which hides it natively. Every edit (Add Object, Duplicate, Delete, gumball) goes through this one cursor, which matches 6/6 refused edits. The framework already avoids the same trap elsewhere (`io/ports` codec bound check casts to `*const ()`).

## Fix
`same_lender` in the same file compares the data addresses only; `verify` uses it. Regression `lender_identity_tests::lender_identity_ignores_the_vtable_and_keeps_the_data_address` (one static seen through a direct coercion and through a trait upcast is the same lender; a different static is not).

## Runs
- Native test `cargo test -p semio-plugin-decl-registry --lib lender_identity` queued through admit.sh (`qualify-test.sh`, log `🗑️generated/qualify-test.log`): still waiting for the heavy lock held by another agent (PID 35431) at report time. NOT RUN, NOT PASSED.
- Browser: NOT re-run (needs a wasm rebuild of the staged hub).

## Open
- Confirm in the browser after the next hub build: Add Object, Duplicate, Delete, gumball must stop refusing. If the notice persists, the next suspects are `ordinal` (add-object derives the pane from `context.view_state`, which may differ per turn) and, in a temporary `[DEBUG]` print per compared field in `verify`, whichever field differs.
- It is unproven that the test compiles inside `semio-plugin-decl-registry` (the module is path-mounted from several crates); if cargo reports 0 tests, run it in the crate that owns `child_read`.
- The TS twin (`📖️vector/🟦️.ts`) compares object identity, no vtable issue.

## Files
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪆️child/📖️read/🦀️.rs` (helper, verify, test module)
- `$T/qualify-test.sh`

## Update 11:30 (prio-hub-journeys)
- Source now carries a TEMPORARY per-field suffix: each refusal ends in `[DEBUG] <field>` (lender, ordinal, parent_identity, child_identity, capability, parent_revision, child_revision), in `ChildReadCursor::verify`. It must be removed (collapse back to one message, keep `same_lender`) once the browser result is known.
- `prio-hub-journeys.sh` did NOT produce evidence: the hub wasm build was Terminated (SIGTERM, `hub exit 1`, native-wasm-build.sh line 11), staging then re-served the OLD hub 17d9ca88 and the journeys failed with ERR_CONNECTION_REFUSED on 127.0.0.1:6020 (`stage-editing.json`, both en and de). So the fix and the field names are still untested in the browser.
- Native test `qualify-test.sh` (2500 MB) still queued.

## Update 01:00 (root causes after the lender fix)
- Browser hub bbeb925f (lender fix): Add Object passes en+de, no notices; Duplicate, Delete, gumball translate fail silently (counts unchanged). `[DEBUG] <field>` suffix removed.
- Native probe (history_convergence 22:22): the reduce mints the transaction (seed_len=31, transaction=true) but history rows had none. Cause: `close_streamed_transaction_unit` (`🧵️instance/📜️history/📥️staging/📨️dispatch/🦀️.rs`) cleared `emit.transaction` when `child_emits` was empty, ignoring `owned_child_emits` (where prepared child edits live at that point). Fixed: clears only when both are empty. Probe `eprintln` removed. Verification: history_convergence rerun queued (not yet landed).
- `CadChildEditWork::stage_label` names the exact pending protocol phase (`cad-child-edit.<phase>`); the browser silent no-op is not yet explained (possibly the same transaction loss, unverified in the browser).
- commands_lanes 23:15 failure of translate_across_two_panes is the retirement-accounting assert (112,0) vs (295,183), shared by two unrelated tests: not from this ticket's change (retire agent).
- view_model `Menu::action: unknown action id "translateSelection"`: the CAD menu used `action` for ids declared only as commands. `Menu::command`, new `Menu::command_args` and `Menu::destructive_command` resolve strictly against the command roster (`🖱️context-menu/🦀️.rs`); `Menu::action` stays strict. Switched the CAD menu and the same pattern in writer, procedural (2 files), flow, sequence, process, trinity (2 files), dag, puzzle. Only view_model (CAD) is queued for verification; the other plugins' tests are NOT run.
