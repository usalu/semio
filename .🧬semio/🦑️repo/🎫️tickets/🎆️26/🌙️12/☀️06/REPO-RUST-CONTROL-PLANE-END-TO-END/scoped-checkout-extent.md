# Retained Go Launcher Source Extent

The checkout snapshot owner now verifies a bounded set of exact files and complete directory trees before it lends a retained source extent. The Go launcher probe used the module tree, language-neutral owner tests, root project manifest, taxonomy and the two optional Go workspace files. The ordinary task runner has no new dispatch or source substitution in this change.

## Source custody

`withExistingCheckoutExtentV1` in the process checkout snapshot owner shares the managed generation lock and transient holder with `withExistingCheckoutSnapshotV1`. Its request names the expected full receipt digest and a closed selection with up to 16 disjoint file or directory coordinates. The owner streams and authenticates the existing physical row ledger once. It retains only selected rows and their directory ancestors, then verifies each exact file or selected physical directory against that projection. The existing physical file observer checks bounded bytes, SHA-256, executable mode and stable no-follow file identity. The selected verifier also checks immutable, single-link file custody and confirms both positive rows and absence of unexpected leaf or directory entries. It rechecks file and directory stamps and optional absences before accepting. A selected tree with an unrepresented empty directory, any selected link, a case/path alias, an over-budget file, or different directory membership declines before the callback.

The scope provides a revocable witness via `requireCheckoutExtentV1`. Rechecking uses the same held ledger identity and exact selected source, and an escaped object cannot be used after holder release. Abort is observed while reading ledger chunks, enumerating directories, hashing files and checking final stamps. This protects the Repo-owned retained generation and gives a future issued runner a verification point immediately before consuming a native reply. The holder protects the generation from Repo retirement; it does not make writable directories immutable against other writers. The runner must retain that owner through its last use and cannot take the witness as proof of the live tree. The extent walk deliberately permits no workspace-wide root selection and does not walk unrelated directories. It still streams the full bounded ledger because the existing format authenticates all rows under one digest.

The neutral fixture `🧪️tests/selected-extent.json` covers 20 cases, including exact membership, an unrelated mutation, missing and extra files, newly created nested module, empty extra directory, optional absence, replaced directory, symlink ancestry, scope revocation, altered digest and cancellation before and during the owned body. The Bun regression uses Ajv for the request schema and SQLite set differences as an independent membership oracle. The previous missing-API run was `20261216T130527162Z-38064-sy7h9f`.

## Physical q7 result

[held-launcher-extent.ts](held-launcher-extent.ts) verified the six selected coordinates on held generation `21bcc82ed8d58d29861d0b6a906ba20ea217d473b20dd4bc6209c8328fff8459`. Repo run `20261216T130821503Z-41991-g2f0y6` measured 805 ms for initial verification and 206 ms for the recheck with a 46,184,804-byte ledger. The launcher `go.mod` exists in the generation, and both Go workspace files are absent there. The live checkout has `go.work`. The held result qualifies source evidence for that older cut only. A future ordinary held run must consume its own exact newly issued scope and preserve the effective Go workspace of that view. No Go suite or source publication occurred.

## Capture defaults

The checkout owner uses one default mixed-language root selection for held execution. The root set already included Rust, JavaScript and repository-wide controls but skipped `go.work` and `go.work.sum`. Both files now participate in the owner's existing `closureRootEntries` policy. Capture copies them only when authored and when reached by the existing selection, preserving explicit `entries` and any narrower closure filters. This does not update an existing generation.

`🧪️tests/go-workspace-root.json` exercises both files present, only the workspace present, neither present, explicit exclusion, and explicit workspace-only inclusion. The production capture path failed to materialize the authored workspace before the policy addition in run `20261216T131015754Z-44319-dzs2zr`. Its independent oracle ran the registered pinned Go loader with `go env GOWORK` from the held module and checked whether Go selected the held workspace path. The negative cases check that exact path rather than expecting Go to ignore enclosing workspaces of the ticket's physical test directory. Bytes of captured workspace controls are verified separately.

The final focused run `20261216T131030296Z-44642-e6x6p9` passed six Bun tests with 169 assertions across the retained extent, Go root policy, existing streaming ledger verification and scoped snapshot custody. Tests and live proof ran on macOS. No full build or physical Windows/Linux test was run.

## Product files

- `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/extent.json`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧪️tests/{selected-extent,go-workspace-root}.{json,test.ts}`
