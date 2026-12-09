# Import gate refused a file that the command did not use (2026-12-07)

## Symptom
`repo cargo ...` exited 2 after "Checking the imports of the command implementation ...", refusing `🚦️ready/🟦️.ts` -> `🩺️doctor/🔎️probes/💾️storage/🟦️.ts`. The live `ready/🟦️.ts` has no such import and the live storage folder has no `🟦️.ts`.

## Cause
- The command does not run the live tree or `~/.l/<id>/s/repo*`. It runs the sealed implementation snapshot in `.🧬semio/🦑️repo/⚡️cache/implementation/f4f42a1b35aea802/`. `current.json` pointed at `2b8083a5...`, promoted at 08:27 and `drifted:true`. Promotion policy is `explicit`, so the snapshot is not replaced when the live tree changes.
- The captured loader (`*.loader.js`) replaces `fs.readFileSync` and `fs.promises.readFile` with reads from the snapshot image. Every other `fs` call, including `lstatSync` and `existsSync`, stays live.
- The gate walks the closure with `nxBuildEngineClosureOfV1`, which reads source text through the patched `readFileSync` (snapshot text, which still imports the storage module) but resolves existence through live `lstatSync` in `nxBuildEngineSourceFileV1`. The storage module is in the snapshot but was deleted from the live tree after the snapshot, so the walk reported a missing import. That is a false positive: the sealed command resolves the import inside its image.
- `repo-2`, `repo-3` and `c/*` were not walked. They only held old copies of the same text and were a distraction.

## Fix
`nxBuildEngineSourceFileV1` (`📚️library/🟨️.mjs`) now asks the captured image first (`globalThis.__semioCapturedReaderV1`, set only by the captured loader) before falling back to the live `lstatSync`. Read and existence now use the same view: the image inside a captured implementation, the live tree otherwise.

New test in `⚡️caching/🚧️import-gate/🧪️tests/🟦️.ts`: an import that exists only in the image resolves, one that is in neither image nor live tree still throws. Run with `repo test-file`: 9 pass.

## Making the fix reach the command
The fix lives in the sealed snapshot's source, so the old snapshot could not use it. Promoted explicitly with `SEMIO_REPO_SEAL=promote` (promotion `bda92e60...`, 34 files added, current implementation now matches the live tree). The gate then passed.

## Stale copies and GC
Not deleted. `lsof +D` showed no holder for `s/repo-2`, `s/repo-3`, `c/aec0ddb58948`, `c/be709a6c13bb` and `o-955a603bb7c5/w`. `c/.holders` names pids 20220 and 64965, which are dead. They were kept by design: the lane pool only reclaims a lane when it is older than `keepHours`, over `maximumLanes`, or under disk or inode pressure (`📸️snapshot/🟦️.ts`, sweep), and they are 16 to 36 hours old with plenty of free space. This is retention, not a GC bug. Dead holder entries in `c/.holders` are not reaped by the sweep; that is a minor leftover worth a separate ticket.

## Files changed
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🟨️.mjs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚧️import-gate/🧪️tests/🟦️.ts`

## Follow-up: raster `repo cargo` after the promotion

### "package ID specification ... did not match any packages"
Not a regression of the promotion. `-p <raster crate>` from the repository root has never resolved: the raster crates belong to the isolated workspace `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml`, and the launcher passed the arguments through without a manifest. Every earlier raster run passed `--manifest-path` explicitly. With an explicit manifest, `check -p semio-s-artifact-raster-raster-model` passes the gate and capacity admission and compiles the crate (`🗑️generated/gate-verify-3.txt`, exit 0, 9 min).

Fix written (not yet live): `cargoPackageManifestArgumentsV1` in `🏃️process/🦀️cargo/🚪️launcher/🟦️.ts` binds `-p <repository package>` to the package's own manifest, relative to the working directory, only inside the workspace, only for repository members, and never over an explicit `--manifest-path`. Test: `🚪️launcher/🧪️tests/🎯️package-manifest/` (7 pass).

It is not live because the promotion of the sealed snapshot is currently refused ("a peer moved the pointer ... its tree is not the tested tree", `🗑️generated/promote-2.txt`) while many `@semio-tech/ui-styling-tokens:generate` runs of other agents pile up and one reports "Generated source producer styling-tokens failed". Until a promotion lands, pass `--manifest-path` explicitly.

### `Ledger(Kind(InvalidData))`
Not reproduced here. All ledger writes are atomic (temp file plus publish under the ledger lock); the current grants are consistent and in format 6, as is the 19:03 binary. The raisers that propagate (retire, revise, borrow, attachments) are in `🎫️gate/📋️rows/🦀️.rs` `read_grant_stamped`; the roster already isolates them. No code changed; waiting for a `SEMIO_DEBUG_INVALID=1` backtrace.

### Files changed in the follow-up
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🚪️launcher/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🚪️launcher/🧪️tests/🎯️package-manifest/🟦️.ts` and `🔣️.json`

## Follow-up: ledger readers isolate foreign and invalid rows
Gate directory: `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/`.

- `📋️rows/🦀️.rs`: typed `GrantRead{Absent,Current,Foreign}`; `read_grant_stamped`, `grant_present`, `parent_grant_held` use it. A grant row with no marker, a foreign-format marker, an invalid schema, garbage or an orphan marker is `Foreign` (or `Absent` during the marker race, retried through `WouldBlock`), never `InvalidData`. `enqueue` skips non-UTF8 queue names.
- `🦀️.rs` (`write_grant_record`) and `📜️receipt/🦀️.rs` (admission) treat a foreign row as an existing id (`AlreadyExists`).
- `📂️roster/🦀️.rs`: foreign grants become stand-ins; unreadable waiter rows, rows with a bad name or no request id, and non-UTF8 file names are skipped.
- Borrow gap: `⌨️command/🏃️run/🦀️.rs` and `inherited.rs` (under `📚️library/🏗️build/🌡️host-capacity/`) drop an inherited parent grant when `parent_grant_held` is false, so the child falls back to an owned admission.
- Audited and left as is: attachment, holder and credited-holder readers (they go through `visit_grants`, already isolated), need/phase sidecars (lenient), own-grant reads (a foreign own row is a real error).
- Tests: `🧪️tests/🦀️.rs` `a_foreign_unmarked_or_invalid_grant_row_is_isolated_for_every_caller` (fixture `🧪️tests/foreign-rows.json`, 9 variants) and `a_foreign_waiter_row_is_skipped_by_the_roster`. Removed duplicated test copies in `📜️receipt/🤝️borrow/🧪️tests/🦀️.rs` (E0428).
- Runtime: `SEMIO_HOST_CAPACITY=off SEMIO_LANGUAGE=en repo run repo-mcp:install` was used only for the bootstrap rebuild (plus one earlier failed test attempt); all `repo cargo` runs after it had the gate on. Generation `9e9fdd8d...`. The long-lived `repo mcp` pid 34134 was not touched; it may still write old-format rows until restarted.
- Minor: dead `c/.holders` entries are not reaped.

### Verification (gate on)
- Raster `check --manifest-path ...raster/Cargo.toml -p semio-s-artifact-raster-raster-model` passed capacity admission ("host capacity granted 2627 MB"), no `Ledger(InvalidData)`. It then stopped in graph slice loading with `schema.$defs.Retention.const` undefined in `📚️library/🏗️build/🕸️graph/📥️load/💾️owner-checkpoint/🟦️.ts`: another agent's in-progress edit (the .ts changed 22:36, its `🧬️schema/🔣️.json` has no `Retention`). Not caused by this work; retried when the schema landed.

## Follow-up: second round (installs, contract fixes, blockers)
Gate directory: `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/`.

### Ledger and admission
- `📂️roster/🦀️.rs`: only rows that are unreadable or fail the strict waiter schema (a peer on another format) are skipped, as are non-UTF8 names. A row valid for the current format but inconsistent with another valid row (misnamed, duplicate id, mismatch with its grant) stays an error: the shared neutral fixture `🧪️tests/roster.json` requires it. The first attempt skipped these too and failed `locked_roster_matches_neutral_states`; corrected.
- `📋️rows/🦀️.rs`: `enqueue` answers `AlreadyExists` for a bad row at its own name, `withdraw` returns false for it, `sweep_strays` ignores a vanished stray, `admit_record` answers `WouldBlock` when the waiter row is gone or replaced, and `retire` returns false for a row without a valid id or revision instead of `InvalidData`.
- `🚪️selection/🦀️.rs`: the wait loop does not retire foreign stand-in rows and treats `WouldBlock` from admission as a retry. The backtrace reported by the coordinator (`Pending::attempt` -> `retire` -> `grant_id` -> `ok_or_else(invalid)`) is this path.
- Tests: `a_foreign_waiter_row_is_skipped_by_the_roster` (extended) and `retiring_a_row_without_a_revision_or_of_a_foreign_owner_retires_nothing_and_fails_nothing`. Result with the gate on, generation 9fb17e52: `ledger-test-13.txt` 34 passed, 0 failed.
- Runtime installs, all with `SEMIO_HOST_CAPACITY=off` for the bootstrap only: install-3 stopped by me, install-4 failed (a peer's `policy::profile` was not there yet), install-5 gave generation 632868d0, install-6 failed (a peer's `Arc<Value>` change), install-7 (run by the coordinator) gave 9fb17e52. The long-lived `repo mcp` pid 34134 was not touched.

### Restart loop (exit 76) and blockers of `ui-styling-tokens:generate`
- `⚡️caching/🚀️bootstrap/🔌️nx-plugin/🔏️implementation/🟨️.mjs`: `currentSha` hashes the sealed bytes (`__semioCapturedReaderV1`) when the implementation is sealed, so a seal older than a live contract file is not a change a restart cannot adopt. Test: `🧪️tests/🧿️sealed-authority/` (4 cases, passes).
- `🏗️build/📥️inputs/📋️data/🟨️.mjs`: removed a peer's relative import (`refuseBuildV1`); the module is loaded from captured bytes and must have none (`Captured inventory Source module load failed`). That one refusal is now a plain `Error`.
- `🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs`: `fieldAbsentV1` matches only the refusal key ending in `observation.field-absent` (a peer made the field module throw a typed refusal; the callers matched the old message and refused every package without `cargo-execution`). Test `🧪️tests/cargo-execution-absent.test.ts` passes.
- The seal 48c197b6 (03:41) contains the sealed-authority, launcher, `fieldAbsentV1` and gate fixes (checked by decoding its images). The `workspace is not defined` ReferenceError was not found: no source file under `🧰️framework` has an undeclared `workspace` (TypeScript scan of 6838 files), and no run since 02:55 has printed it. It may have been one of the peer-edit states.
- Run 8 of generate restarted twice (exit 75) because four contract sources were edited by peers during its 25 minutes; that is churn, not the sealed-versus-live bug.

## Native package binding (`repo cargo -p <package>`)

- Native Rust `repo cargo` binds each `-p <package>` to the nested workspace that owns it: `🏗️build/⌨️command/🦀️cargo/🎯️package-manifest/🦀️.rs`, called from `🏗️build/⌨️command/🦀️cargo/🦀️.rs`.
- Source of truth: the indexed owner data `📋️build-owners.json`. No `Cargo.toml` tree walk per call. Words stay unchanged for: explicit `--manifest-path`, package not named exactly once in the index, packages of different workspaces, packages of the root workspace, cwd outside the root.
- One shared fixture `🎯️package-manifest/🧪️tests/🔣️.json`, run by the Rust test `follows_the_shared_vector` (passed) and by a lane test in `🛤️native/🧪️tests/🦀️.rs` that asserts the bound and the explicit form give the same package set and profile (passed). The TS launcher function and its TS test no longer exist in the tree.
- Timing per call for `-p semio-s-artifact-raster-raster-model`, before (workspace discovery, TS): 90267 ms, 61664 ms, 62064 ms; after (owner index): 11.5 ms, 5.7 ms, 4.4 ms.
- Lane key (`place` in `🛤️session/🦀️.rs`): root, sorted `-p` set, owner and configuration; never the raw words or the manifest.
- Raster check without `--manifest-path` passed (raster-check-12, exit 0, new lane pe07ec); bound rerun passed in new lane p6df3c.
- `workspace is not defined` has not recurred since the promotions; `ui-styling-tokens:generate` passes now.
- `SEMIO_HOST_CAPACITY=off` was used only for the bootstrap `repo run repo-mcp:install` (install-8).
- Logs are in the ticket folder `🗑️generated/`.
