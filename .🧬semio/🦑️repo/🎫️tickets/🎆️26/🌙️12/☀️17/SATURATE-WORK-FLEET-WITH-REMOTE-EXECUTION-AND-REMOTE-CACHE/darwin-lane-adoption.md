# Darwin Compiler Lane Adoption (g1-server, 2026-12-18)

Continues `darwin-lane-completion.md`. Status at the end of this pass is in "Verification" and "Open".

## Root causes

1. **`Fresh host commitment target required` (0450c6a0): the custody rows of a committed lane are idle-retired.**
   - Adopting the lane reads the lease rows `native-fixed-image:<dir>` and `native-storage-mapping:<sha256(<dir>/m)>` of the parent and the child existing-only, inside an admitted command that cannot continue after a refusal. `repositoryFundedDarwinCompilerPresentV1` therefore asks `existingResourceLeasesPublishedV1` first.
   - Those rows are ordinary resource databases. The lease sweep (`retireIdleResourceLeasesV1`, policy `idleMilliseconds` 900000, `pressureIdleMilliseconds` 60000 while less than 20 % of the volume is free, which is the case on g1-server) deletes every idle row, with no exemption for a mounted, committed image. So a minute after the birth process ended no row was left, `present` was false, and the setup tried to birth over the existing directories (`requireAbsent`).
   - Note for reading older notes: the lease namespace is `.cache/b/l/m/data`, not `.cache/b/l`.
   - Fix (re-registration, not a change of the sweep): `⚓️active.ts` gets `repositoryCommittedDarwinCompilerLaneV1` (both image directories keep `image.json` and `fixed.dmg`, the child keeps `substrate-birth.json`), `reregisterDarwinCompilerLaneCustodyV1` (publishes the missing rows again through a queued shared lease, released at once; nothing but the rows is created) and `repositoryRegisteredDarwinCompilerPlacementV1` (re-register, then quote the lane). Every entrance that adopts the lane now registers first:
     - `provisionDarwinCompilerSubstrateV1` (`🌱️birth/🛠️setup.ts`, used by `tools setup all`): a committed lane is re-registered and adopted before any decision about the original partition. The old branch that threw `Existing Darwin compiler is not case-sensitive` for a fold-safe original beside a present lane is gone, because it made `tools setup all` fail before the retirement of that original could run.
     - the compiler open `withRepositoryCompilerStoreOwnedV1` (`🏗️compiler/🟦️.ts`) and the preflight `observeExistingRepositoryCompilerV1` (`📥️preflight.ts`) use `repositoryRegisteredDarwinCompilerPlacementV1`.
     - the install decision `compilerPartitionUsableV1` (`💻️client/🔌️mcp/🔨️build/📦️release/🟦️.ts`) re-registers before it decides on the native fallback.
   - Tests: `📍️layout/🧪️tests/custody.{json,test.ts}` (committed rule against SQLite), `📥️preflight.test.ts` ports updated. Pending retirement of a rows-less lane is not needed: rows are cheap and re-registered on demand.

2. **A failed funded birth idled with no child.**
   - Root cause was not reproduced. Reproduction needs a teardown of the lane, and during this pass another agent's `repo run repo-mcp:build` held the adopted lane open (`lsof` on `.cache/compiler/darwin`), so tearing it down was refused as destructive. I read the path (`runNativeFundedImageV1` -> `port.settle` -> persistent `settle` -> `settleNativeImageCleanupV1`, claim retirement, mapping release) and found no unbounded wait that I could prove; the symptom (0 % CPU, no child) fits a lease or mapping wait on a resource the same task still holds, but this is a hypothesis.
   - Fix (makes it visible, bounded): `boundNativeFailedBirthSettlementV1` in `🧹️cleanup/♻️retirement/📋️contract/🟦️.ts` wraps `port.settle(enrollment)`; after `failedBirthSettlementMilliseconds` (180000, in the schema `🧬️schema/🔣️.json`) it rejects with a bilingual error, the birth is recorded `unresolved` (`port.unresolved`), and the original stage error stays the primary failure of the command. A temporary fault injector used for the reproduction attempt was removed again.
   - Tests: `📋️contract/🧪️tests/bounded.{test.ts}` with `🔣️bounded.json` (settles, rejects, never settles, settles late) against a SQLite oracle, plus the schema bound.

3. **Retirement refused hard links.**
   - `identity()` in `🧹️whole/🟦️.ts` threw `Exact ordinary single-owner terminal entry required` for any file with `nlink > 1`, and cargo links its outputs (`m/u/l/*/out`).
   - Fix: pure `nativeRecomputableRetirementLinkAdmittedV1({kind,links,backing})`: a payload file with further hard links is removed by name (unlinking one name leaves every other name and its bytes intact), a hosted backing file (`fixed.dmg`, `fixed.dir`) must still have exactly one link, a directory is always admitted.
   - Tests: `🧹️whole/🧪️tests/🔗️links.json` with a SQLite oracle; the old test `refuses ... a shared file` now asserts the hard-linked file is removed and its other name survives.

4. **Anchor-less `.cache/b/r`.**
   - What it was: `repo cargo` (Rust, `with_compiler_custody`) falls back to the plain store `.cache/b/r/m` when it finds no compiler custody, so cargo builds of other agents kept writing a bare directory (no `fixed.dir`, `fixed.dmg`, `image.json`). Nothing could open, reset or account it.
   - What happened meanwhile (not by me): at 07:48 a command birthed an ordinary case-sensitive mounted image at `.cache/b/r` (34 GiB, `fixed.dmg`, `image.json`). The existing birth quarantine moved the stray content to `.cache/b/r-stranded-1797576499240` ("never deleted"). Both lane and this image are case-sensitive, so `r` is now not an orphan.
   - Fix: `🌱️birth/♻️retire/🟦️.ts` gets a new case `orphaned` (non-empty directory, none of `fixed.dir`, `fixed.dmg`, `image.json`, `storage-events.jsonl`; a mounted image is never an orphan), decision `quarantine` only beside a present lane, `quarantineOrphanedCompilerStoreV1` (probe in use, rename to `r.orphaned`, probe again and rename back when busy, then the bounded identity-checked payload removal `disposeNativeRecomputablePayloadV1`, re-exported through `📦️packages/…/🧹️whole`), `removeQuarantinedCompilerStoreV1` and `retireOrphanedOriginalCompilerV1`, which also removes `r-stranded-<ms>` quarantines. "In use" (`🔒️usage.ts`): a live pid in `m/u/k/lane-*.lock`, any open file below it (`lsof -t +D`), or "cannot tell" (counts as in use). A busy store is kept, reported bilingually and retried by the next setup; it never fails the setup, a cancellation propagates. Wired into `tools setup all` after the fold-safe retirement (`🏗️build/⌨️command/⚙️runtime/🟦️.ts`).
   - Verified live: the `r-stranded-1797576499240` directory (100 MB, quiescent) was removed by the setup; the mounted `r` image was left alone.
   - Tests: `♻️retire/🧪️tests/🟦️.test.ts` (10 tests: decision table with orphan rows against SQLite, anchor rows incl. a mounted image and an empty directory, usage rows, quarantine in use / busy after rename / resumed / hard links, stranded names).

## Files

- `…/🏗️compiler/🍎️substrate/📍️layout/⚓️active.ts`, `🌱️birth/🛠️setup.ts`, `🌱️birth/♻️retire/🟦️.ts`, `🌱️birth/♻️retire/🔒️usage.ts` (new), `…/🏗️compiler/🟦️.ts`, `…/🏗️compiler/📥️preflight.ts`
- `…/💻️client/🔌️mcp/🔨️build/📦️release/🟦️.ts`, `…/🏗️build/⌨️command/⚙️runtime/🟦️.ts`
- `…/💾️storage/🧹️whole/🟦️.ts`, `…/📦️packages/🟦️typescript/…/🧹️whole/🟦️.ts`, `…/🧹️cleanup/♻️retirement/📋️contract/🟦️.ts`, `…/♻️retirement/🧬️schema/🔣️.json`
- Tests: `📍️layout/🧪️tests/custody.*`, `♻️retire/🧪️tests/🔣️.json` + `🟦️.test.ts`, `🧹️whole/🧪️tests/🔗️links.json` + `🟦️.ts`, `📋️contract/🧪️tests/bounded.test.ts` + `🔣️bounded.json`, `📥️preflight.test.ts`, `🍎️substrate/🧪️tests/preflight.test.ts`
- Scripts kept in the ticket: `da-promote.sh`, `da-teardown-lane.sh`; the probes are in the session scratchpad.

## Verification

Unit tests (bun, all pass): `🧹️whole/🧪️tests/🟦️.ts` (16), `♻️retire/🧪️tests/🟦️.test.ts` (10), `📍️layout/🧪️tests/custody.test.ts` (5), `📋️contract/🧪️tests/bounded.test.ts` (5), `📥️preflight.test.ts` ports. `bun build --no-bundle` of all seven edited runtime files is clean.

Host (g1-server), sealed snapshots promoted by `SEMIO_REPO_SEAL=promote repo tools setup all` (loop script `da-promote.sh`; promotion needed 3 to 8 attempts because peers edit the tree and the host load was 110 to 130):

| Item | Result |
|---|---|
| 1 adoption keeps/re-registers rows | Yes. `tools setup all` (runs `da/setup-3.txt`) passed the lane stage in under a minute with no 0450c6a0; the four custody rows (parent and child, image guard and mapping) were published again (mtime = that run) and a probe with the real lease module reported both lanes `published`. A compile of another agent (`repo run repo-mcp:build`) adopted the lane and held `.cache/compiler/darwin` open; the lane's `cargo` home and `t` were written at 08:07. |
| 2 failed birth visible | Code and unit tests only (bounded settlement). Not reproduced on the host, see root cause 2. |
| 3 hard links | Unit tests only; the old cache that needed hand-unlinking is gone. |
| 4 anchor-less `r` | `r-stranded-1797576499240` removed by the setup; `.cache/b/r` is now a mounted case-sensitive image (not an orphan) and is untouched. |
| 5 `repo run repo-mcp:install` then `tools setup all` | `tools setup all`: lane stage passes; I interrupted two runs in the dependency tools stage (SIGINT, leases released) because `cargo install wasm-bindgen` and the dependency preparation ran for tens of minutes on the loaded host and starved the other checks. `repo run repo-mcp:install` was started (`da/install-1.txt`) and retried by its wrapper after exit 75 (promotion busy, three times); at the end of this pass it was in its snapshot copy of the source cut, started with the final promoted tree, and I have no completed install to report. Not confirmed: that the install no longer takes the native fallback. |
| 6a `repo cargo --store=shared --configuration=prototype -- check -p semio-framework-repo-prelaunch` | Passed, exit 0, `Finished dev profile in 19m 32s` (`da/cargo-2.txt`). It ran on the plain store of `.cache/b/r/m`, i.e. the ordinary case-sensitive mounted `r` image, after the Rust launcher printed its fallback notice (the Rust custody does not know the funded lane, see Open). |
| 6b `repo run @semio-tech/semio-tech-play:build --dry-run` | Not passed. Two attempts (`da/dryrun-1.txt`, `da/dryrun-2.txt`): Cargo manifests and import checks pass, then the graph service stalled in phase `source.served` for 120 s and was stopped (twice per attempt) while the host ran at load 110 to 130 with memory pressure critical. No case refusal and no lane error occurred; this is the load limit of the graph service start, which passed in 57 s on a calmer host (`graph-partition-case.md`). |

Run `da/dryrun` again when the load is below 30.

## Open

- `repo cargo` (the Rust launcher) does not know the funded lane: `semio_framework_repo_cache_custody::with_mounted_compiler_partition` only adopts `.cache/b/r`, and it refuses when the custody rows of that image were idle-retired too. It then falls back to the plain store of `.cache/b/r/m`, which is the case-sensitive mounted image at the moment. A Rust adoption of the lane (or re-registration of the `r` rows before the launch) is not done.
- Two case-sensitive compiler stores exist now (funded lane 17 GiB + 12 GiB sparse, plain mounted `r` 34 GiB). Retire one of them once the builds that run on `r` end.
- Pre-existing failures of tests that mock `📥️preflight.ts` (`preflight imports and checks...`, `native dependencies checks before toolchain preparation`, `Darwin substrate binds case...`, `Darwin sizing preserves...`, `funded mounted candidate retains...`) come from peer changes; I only updated the ports my change touches.
- The load average of g1-server was 110 to 120 during the pass; promotion and graph start waited for memory for minutes.
