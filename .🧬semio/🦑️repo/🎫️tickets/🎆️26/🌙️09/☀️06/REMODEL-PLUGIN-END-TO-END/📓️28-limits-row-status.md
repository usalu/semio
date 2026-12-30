# Limits report row status

The report schema allows near and over statuses for all rows, and the change judge intentionally marks an inherited finding near. The finding type now expresses that established behavior, and the extra rows collection accepts both measured and finding rows. No runtime judgment or refusal behavior changed.

The focused judge suite passed 13 tests and the references suite passed 20, including its independent rustc oracle. Scoped strict TypeScript reports no diagnostics in the limits file; it still fails on unrelated shared-worktree diagnostics and two stream library diagnostics in transitive files under the selected lib flags.
