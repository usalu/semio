# Rust Recovery Bootstrap Linkage

The root direct Script route fails linking because `📦️budget/📥️opening/🟦️.ts` statically imports `openRepositoryProductsLayoutV1` and `productsChargePolicyV1`, while the current layout module exports the new State charge policy and neither prior Products export. The first is used only when opening the Products partition; the second is used in the asynchronous development-State callback. Moving the imports into those respective branches is a possible minimal dependency isolation seam for a Rust-only bootstrap, preserving the actual behavior of those branches rather than reconstructing an obsolete implementation.

This only addresses module linkage. Rust admission also calls `repositoryCacheBudgetV1`, which reads and validates the whole declared budget, and the State refactor is incomplete. A no-mutation test of the actual root plan and issued Original must establish that all remaining code and policy prerequisites are valid before any recovery is attempted. No source was changed in this audit.

## Sealed boundary

`executeImplementationV1` is the current sealed partition execution API. It requires a previously issued Script Original and refined control before resolving its inherited or established pin. `RepoScript` obtains that authority only after the root Script/build module links, then hands it to the sealed implementation. The live root therefore fails on the half-migrated Products layout before reaching this boundary. The native sealed front door can provide the Original but the actual `repo run` attempts captured fresh source before the target, consuming space. No existing graph-free Rust-only ingress was identified that avoids both effects without weakening authorization or inventing State policy.

`runWorkspaceScriptMain` can create an issued workspace Original for a registered ScriptRouter, and the existing owned process capture yields separately bounded stdout and stderr. A new ticket-local router would nevertheless be a new recovery ingress, not an already authorized product route; it still needs a complete exact-owner lane API and strict mount/descriptor and cleanup proof. No such route or production edit was made.
