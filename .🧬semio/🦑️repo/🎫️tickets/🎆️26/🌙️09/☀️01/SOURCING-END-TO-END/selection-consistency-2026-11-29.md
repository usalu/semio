# Selection consistency: `store-readback-lost` and Pool vs Grid (2026-11-29)

## 1. `store-readback-lost`
Same false positive, already fixed at the single decision site. `interaction_selection_loss_v1` (`$F/🔌️plugin/🕹️interaction/🧭️topology/🦀️.rs`, `$F` = `🧰️framework/🛍️products/💻️os/🔨️modules`) is the only place that names `validate-state-pruned`, `persist-skipped` and `store-readback-lost`. It has exactly one caller, `revalidate_and_persist_interaction_state` (`$F/🔌️plugin/🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs`), which now builds the readback witness through `interaction_readback_of_dispatched_domains_v1` (the previous fix). Both reasons share that one readback, so the `store-readback-lost` lines in `🗑️generated/journey/editing-console-de.txt` (readback `rows=..;vortex=..`, `minted=true`) come from the build before the fix. No second projection or duplicate logic exists; nothing more to change in production code.

Law added next to `a_vortex_mirror_in_the_readback_is_not_a_lost_pick`: `a_vortex_mirror_in_the_readback_is_not_a_store_readback_lost_pick` in `$F/🔌️plugin/🧪️tests/🕹️interaction-selection-laws/🦀️.rs`. A freshly minted three-kind pick with a mirrored `vortex` readback is `None`; a dispatched domain read back short is still `store-readback-lost`.

## 2. Pool shows three kinds, Grid record empty
Reproduced on 6081 (build 11) with `probe-selection-consistency.ts`: Lasso drag (3 kinds), Esc, Esc (cleared), arm Select, rectangle drag (3 kinds in Pool and Grid), Esc, Esc (cleared in both), plain drag: Pool 3 rows, Grid `data-selection-json.selectedIds` `[]`, and it stays `[]` (5 s, hover).

Which side is wrong: the Grid record. Pool (the store) is right, and the drag is not an orbit: the Select utility is still explicitly armed (`data-interaction-json` keeps `activeUtility:"select"` after both Escapes, so `world3dLeftPressOrbits` is false and the drag is a Select marquee that legitimately selects). Probes with Pool row clicks after a clear, and with a rectangle drag after re-arming Select, show the Grid correctly, because arming or picking publishes a fresh overlay.

Root cause: the host's leftover overlay (`LeftoverWorldSelectionOverlayV1`) is a cover for the gap "dispatch made, guest lane not answered yet". The Escape clear publishes it as `selectionCleared`, and `mergeWorldSelectionWithLeftoverV1` then forces `ids: []` over the guest's `selectionJson` lane for as long as the overlay lives. Nothing retired it when the guest later answered with a selection (here the marquee commit with the utility unchanged, so no new overlay was published). The pane kept painting the clear while the one document-level interaction state already had three kinds.

## Fix (TypeScript only)
- `$R/🌐️World3dHost/🔗️instance-selection/🟦️.ts` (`$R` = `$F/📺️renderer/🧑‍🎨engine/🧱️elements`): new `leftoverWorldOverlayCoveringSelectionV1(overlay, coveredGuestIds, guestIds)`. When the guest lane's ids differ from the ids it held when the overlay was published, the overlay's selection half (`ids`, `selectionCleared`, gumball) is retired; hover and armed utility stay.
- `$R/🌐️World3dHost/🌍️scene-lanes/🟦️.ts`: the pane records the guest ids at the moment its overlay changes (`overlayCoverRef`) and merges through the covering overlay. Applies to pick overlays too (a stale pick cover no longer hides a newer guest selection).
- Test `$R/🌐️World3dHost/🧪️tests/🧩️component/overlay-cover.test.ts`: clear covers a lane that still holds the old selection; a selection written after the clear is not hidden (the exact probe shape); a pick overlay covers an unanswered lane and yields to an answered one; hover-only overlays and `null` untouched.

## Ran
- `repo test-file overlay-cover.test.ts`: 4 pass, 0 fail.
- Native `cargo test interaction_selection_laws` (interaction crate, grant 3072 MB, `RUSTC` set to the toolchain rustc because the repo launcher is not executable): 8 passed, 0 failed, including the new law. A first attempt failed to compile an unrelated peer crate (`semio-os-presence-native-snapshot`, `StagedSourceAdmission`); a re-run later compiled.
- Probes against 6081 as above (6 runs, bun, 3072 MB grants). The fix itself could not be verified live: the host serves the old bundle.

## Rebuild
- Wasm: YES for issue 1 (guest `eprintln!` source: the readback fix from the previous round plus nothing new), already pending from the previous round; no new Rust production code from this report.
- Issue 2 needs the React frontend bundle redeploy only (no wasm).
- After redeploy: run `probe-selection-consistency.ts` (last step must show Grid `selectedIds` equal to the Pool rows) and `JOURNEY=operations`.

## Open
- `probe-selection-consistency.ts` stays in the ticket (its `[DEBUG]` lines are the probe's output).
- A guest lane that answers with an intermediate different selection before the final one retires the cover early (brief flicker possible); not observed.
