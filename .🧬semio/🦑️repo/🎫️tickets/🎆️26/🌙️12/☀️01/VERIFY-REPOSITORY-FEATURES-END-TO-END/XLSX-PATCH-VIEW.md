# XLSX Borrowed Worksheet Patch View

The view validates and synchronously indexes sparse XML patches, then exposes borrowed base and replacement nodes with constant expected-time modified-child lookup. It supports nested replacements and up to one insertion and removal per parent; element header and text diffs are rejected. The index construction is synchronous and must be funded by a retained preparation phase before use in a grant-limited workflow.

Production unit tests compare view materialization with XML's real `apply_children` for nested replacements and all 16 combinations of single insertion and removal positions, and check root replacement and invalid patches. An isolated harness with minimal diff types and a separate materializer compiled the production view and passed all three tests. This harness does not replace the full crate test.

## SetCell undo addresses now use the borrowed patch

`set_cell_plan_inner` builds the same XML replacement diff for the edited cell and any materialized followers. It resolves all inverse addresses through `WorksheetXmlPatchView` over the original worksheet and that patch. The replacement path no longer clones, mutates, or rescans a cloned worksheet to construct inverse addresses. Follower coordinates are read from the original rows because each materialized replacement preserves its cell name and coordinate attributes. The shared-string suffix follows the effective addressed node and appends the same package entry bytes.

The 15 independent borrowed revision comparisons passed. The isolated production-view harness also passed nested replacements, root replacement, invalid patches, and all 16 insertion and removal position pairs. `git diff --check` passed and `repo limits` reported zero over. The inference crate is at 3989 of 4000 active lines. The Chromium receipt witness now explicitly requires the patch view, split shared-string code and worksheet identity source. The native run has sealed an earlier source snapshot. The Office run is still compiling, and its receipt must prove that it included these sources before Chromium results can count as current.

The view constructs its sparse index synchronously. RemoveCell, InsertCell and the shared restore still have clone-backed branches. They require a retained and funded overlay owner before Store cancellation can be verified end to end.
