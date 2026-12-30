# Focus after delayed removal

A delayed removal previously moved focus to Undo even after the person moved focus to another control while the mutation was pending. A neutral two-case mounted fixture compares the intended result with SQLite: focus returns to Undo when it has not moved, and remains at the other control when it has. Red run `20261230T041755825Z-36886-brwn96` reproduced the focus theft. The library now associates the Undo focus request with its original focused element, matching the existing rename and purge focus safeguards.

The full post-change mounted run `20261230T041832578Z-56573-qgjebx` was stopped by the host memory warden before tests began. A single focused capacity-managed run `20261230T041859305Z-71295-s4nfe5` is waiting for host recovery; no passing mounted result is claimed yet.

Both focused mounted sessions remained in capacity admission at the latest poll. Supplemental source-and-JSDOM oracle `20261230T042251623Z-94783-8y9ukf` executed the actual layout and trash-toggle callbacks and checked moved/displaced focus and clearing only confirmation-specific pending focus. This does not exercise React mounting or replace the pending mounted tests.

A subsequent shared-file update removed parts of this change; the intended hunks were reconciled into the current source without replacing unrelated changes. Source-and-JSDOM focus oracle `20261230T042711758Z-34497-02owhe` passed. The two existing focused mounted runs remain in capacity admission; the earlier thumbnail mounted pass preceded the shared-file update, so current-source mounted verification remains outstanding.
