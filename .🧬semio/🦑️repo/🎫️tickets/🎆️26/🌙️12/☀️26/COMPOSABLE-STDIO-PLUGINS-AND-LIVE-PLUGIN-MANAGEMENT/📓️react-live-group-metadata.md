# React group metadata

The Settings group roster and group actions use the same local registry projection. A loaded local plugin contributes its admitted tags, dependency edges and acquired module URL. Catalog-resolved document programs remain outside the local registry. A locally installed plugin absent from the boot catalog participates while resident.

On an explicit group unload, the shell retains the admitted group metadata only when the current plugin source lists that owner. This allows a subsequent group load to reacquire the source's advertised module. A source removal withdraws the retained entry. A source removal while retirement is in flight prevents that operation from reintroducing it. Switching the plugin source cancels the group operation and clears retained entries. An abortable source lookup withdraws promptly on group cancellation, and the shell replans against current loaded manifests before every unload.

Direct repository-hosted checks executed the production projection and compared five portable JSON cases with Ajv. The cases cover replacement tags and dependencies, a dynamically installed owner, retained reload metadata, exclusion of document-specific instances and removal of old tags. The source lookup cancellation also passed. A direct mocked-hook check exercised the production lifecycle for changed resident tags, dynamic unload and reload, source removal, and source removal racing retirement. This is a wiring check, not a rendered React test.

The targeted source limits check passed. The repository test-file and semantic typecheck requests are still queued under host capacity. No passing result is claimed for either.

The touched TypeScript and TSX files passed parser/transpiler diagnostics, and the scoped repository diff check passed. Those checks do not replace the queued semantic typecheck.

The group now recalculates live group membership and dependencies after the asynchronous plugin source lookup and immediately before invoking retirement. The direct hook proof passed a case where an outside dependent becomes resident during that lookup and the selected prerequisite becomes protected. A tracked source-order test guards the lookup, replan and retirement sequence. Scoped repo limits passed for the lifecycle and tag admission files.
