# HDR (wave 12/13): graph headroom suite green

Suite: 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧪️tests/🟦️.ts

## Done (applied after FLIGHT 70 VIEW READY; test files only, no product change, no limit raised, nothing skipped)
- `queued-cancel` (cause: stale test, not product): the product rule (routing `createIssuedResourceControlV1`, test `🛑️owned-cancellation`) is that work rejecting with exactly its own additional-signal reason closes neither its parent nor the Original. The scenario was still registered with a declared primary rejection (`/Owned graph headroom cancellation/`), so the isolated child ended with status 0 and no `[isolated-primary]` record. Removed the declared rejection (now a plain test) and added the positive law: after the cancel, a later `wait:false` request on the same Original is still admitted (`acquired:false` while the reader holds, files intact).
- Nx pressure recovery (cause: test reached the live store): the body ran under `withBuildTestInvocationV1` with the literal workspace `"workspace"` for the real `leases` partition open, so `readInactivePublicationDataV1` resolved the checkout's live `.cache/b/l` (fenced: "A test reached the live repository store"; also the trailing `(unnamed)` failure). Now runs under `repository.invoke(...)` (Original issued for the private repository, `maximumElapsedMilliseconds:230000`) and `callerMachineWorkspaceV1` returns `repository.root`.
- Sibling `🔀️selected-state-recovery` (red, found while running the folder, separate cause): its extracted `openRepositoryCachePartitionAttemptV1` lacked the ports the product gained (`repositoryPartitionElasticV1`, `restoreCarriedPathsV1`); added both as stubs (`()=>false`, `()=>{}`) in `partitionPorts`; elastic charging stays covered by `opening/tests/♻️elastic-charge`.
- The AUT2 test fix (optional file stem `<24>-<12>`) was already in the file.

## Verified by (repo test-file, live tree)
- headroom/tests/🟦️.ts: 26 pass, 0 fail, 590 expects (was 24 pass, 3 fail); 271 s.
- headroom/tests/🔁️revalidation, 🗑️orphan-admission, 🧾️receipt-bound: rc=0. 🔀️selected-state-recovery: red before, rc=0 after (1 pass, 29 expects).

## Not done
- Not re-run: headroom/closures/tests suites (AUT2 ran them green; untouched here), headroom `🧾️closures/🧪️tests` subfolders, other `*headroom*` modules (unit-cache gc, cpu-headroom, retention).
- The `queued-cancel` scenario no longer runs in its own isolated child process.
