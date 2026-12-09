# Repo sync defects: causes, fixes, tests (2026-12-07)

Scope: the three tooling defects of `en1998-offline-registry-and-land-findings-2026-12-07.md` plus the store-ownership failure the coordinator added. Edits are direct, nothing was committed.

## 1 Silent exit 0 on gate refusal

- Cause: `runInvocationV1` (`🏗️build/🧭️invocation/🏃️run/🟦️.ts`) reported a refused import gate only by setting `process.exitCode=1` and writing a joined en/de line to a plain writer. A refusal travelling as a side effect on a process-wide variable is lost wherever a layer (resident service, capacity wrapper, restart door) does not carry the variable. The exact lossy layer was not reproduced (that needs a real missing import in the shared tree); the fix removes the dependency on it.
- Fix: the gate outcome now carries `texts:{en,de}`; the run throws `ImportClosureRefusedV1` (name `ImportClosureRefused`, `texts`), registered as typed refusal class `import-closure` (exit 1) in `🧰️framework/🔨️modules/🏃️process/🏗️build/🗣️language/📣️progress/🧬️schema/🔣️.json`. The CLI boundary renders the chosen language and exits 1 like every other typed refusal.
- Files: `⚡️caching/🚧️import-gate/🟦️.ts`, `🏗️build/🧭️invocation/🏃️run/🟦️.ts`, the schema above.
- Tests: `⚡️caching/🚧️import-gate/🧪️tests/🟦️.ts` (new case: en/de texts, exit 1 through `reportBoundaryErrorV1`; 8 pass); typed-refusal law `📣️progress/🧪️tests/🏷️typed-refusals/🟦️.ts` (new sample; 17 pass).
- Not changed: the cargo manifest gate next to it uses the same exit-code pattern and should move to a typed refusal too.

## 2 Stale references memo

- Cause: `engine-references/🟨️.mjs` answered from a stored entry when the file stamp (dev:ino:size:mtimeNs) matched; a same-stamp rewrite returned the old import list.
- Fix: the file text is read and hashed on every call (sha256 of the text keys the references; no stamp is trusted or stored). The reads are small and the scan is still skipped for known text. The memo schema dropped `stamp`; old-format memos fail validation and are rebuilt (pure cache).
- Files: `⚡️caching/🚀️bootstrap/🔌️nx-plugin/🧊️engine-references/🟨️.mjs`, `🧬️schema/🔣️.json`, `🧪️tests/🟦️.ts`.
- Tests: new same-size, same-inode, same-mtime rewrite case plus adjusted reuse case; 6 pass, including the real-closure cold/warm test.
- Related, not changed: the import gate's own "unchanged" shortcut still trusts stamps (`🚧️import-gate`), which can only skip a walk, never produce a false refusal.

## 3 Sync discovery skipped lock-owning workspaces

- Cause: `discoverCargoWorkspaces` returns only workspaces authored with `workspace.metadata.semio.repository` admission (241). The 40+ `🏭️bridge`, `📍node`, `🧱️material`, `⚡️idf`, `📚️idml`, native-transpile and guest workspaces own a `Cargo.lock` but carry no admission, so `deps-cargo` and `deps-cargo-lock` never fetched them. The land gate and `repo stage lock` derive their workspace set from the limits inventory instead.
- Fix: `stageLockMembersV1` and `stageLockWorkspacesV1` moved to `🏗️build/🚉️land/🎭️stage-run/🔒️lock/🫧️owners/🟦️.ts` with the new `cargoLockOwnerManifestsV1(root)` (same inventory and function the stage uses). New `🗂️workspaces/🦀️cargo/🔒️sync/🟦️.ts` `cargoSyncManifestsV1` = admitted workspaces plus lock-owning ones. The native sync script (`⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/🟦️.ts`) uses it for `cargo` and `cargo-lock`: admitted ones keep the prepared update/fetch pair, the others run `cargo fetch --locked --manifest-path` (they have no admission, so the preparation custody cannot select them; a locked fetch never rewrites their lock). Result on this tree: 292 manifests instead of 241 (51 more; hub and fixture-sweep were already inside the 241).
- Tests: `🗂️workspaces/🦀️cargo/🔒️sync/🧪️tests/🟦️.ts`: synthetic checkout (bridge with lock included, workspace without lock excluded, equals an independent glob of `Cargo.lock`) and this checkout (every lock found by glob is synced, bridges present; 2 pass, about 116 s because the inventory walk is slow). Stage lock tests still pass (13).

## 4 Store ownership walk and "Immutable Store input directory changed"

Findings, not fixed:
- The error is raised in `⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts` (`verifyJavascriptDependencyDescriptorGroupV1`). It compares the (dev, inode, mode) identity of a directory of the dependency Store generation (`j/<hash>`) with the one recorded at staging. mtime and file contents are not part of it, and it is not a check of the live source tree. A changed source file cannot raise it.
- The "1 of 183459 files changed on the live tree (first: ...🔒️sync/🧪️tests)" line in `deps-cargo5.log` is the separate post-run snapshot advisory; the `🔒️sync` file was my own test file written during the run, and that advisory does not fail the run.
- Likely cause of the failure: a concurrent writer of the same Store. My own `repo run workspace:deps-cargo` (started 09:19) overlapped `deps-cargo5` (09:05 to 09:29), and my log shows "Store dependency sync stale ... obsolete-generations" in that window. I stopped my run (only my pid 97609) at about 09:30 so the EN 1998 rerun is not disturbed. Two sync runs must not overlap; the Store custody should serialize them (an open question why it did not).
- The walk: `deps-cargo5.log` shows 960,704 `readText` steps in 272 s (about 3.5k/s) over 183,459 source observations (all owners of the tree), with the rest of the 1,061 s spent in graph and slice waits behind other agents. Making the JS ownership walk incremental (memoized per owner on content digest, like the references memo) is the right fix but touches the Store protocol; it needs its own ticket and was not attempted.

## Network run

`SEMIO_REPO_SEAL=promote repo run workspace:deps-cargo` promoted sealed snapshots and exited 0 without syncing anything (the same silent exit the findings describe; the run log has only promotion lines). A plain run then waited about 12 minutes for the graph, hit the stale installed launcher refusal (1.0.0 versus 1.1.0, "Internal error" in the log, also in `deps-cargo4.log`), and was aborted by me. Fetch of `geo` and `fast-srgb8` is therefore not confirmed. The launcher must be rebuilt first: `bash "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📥️install/🐚️.sh"` (the EN 1998 agent may already have done so; not run here). The promote-then-exit behaviour and the "Internal error" wording of that refusal are two further defects.

## Cleanup

My scratch folder `🗑️generated/repo-sync-defects/` was deleted.
