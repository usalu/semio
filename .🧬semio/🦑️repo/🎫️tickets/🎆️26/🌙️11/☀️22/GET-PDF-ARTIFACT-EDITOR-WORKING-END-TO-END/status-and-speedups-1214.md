# Status and Development Speed-ups (2026-12-14 14:50)

## Progress
- **Done:**
  - The last journey that passed in a browser was on the 03:56 build. It is not verified for the current code.
  - Since then I've fixed the export and compile breaks listed below.
  - The admission retry for temporary refusals (tempfail) is contained.
  - All PDF component crates compiled in run #31; only the final link ran out of memory.
- **Not done:**
  - No editor is served for the current code.
  - The en/de journey, the oracle and the ordered-map check have not been run.
  - The ticket is not closed.
- **Blocked:** six source files arrive from other fleet machines through the replica in a stale or half-refactored state. Those six are the archive loader (`🗄️document-archive-load`), `📤️emit`, `🚪️ingress`, the store trait in `📸️snapshot`, `🔤️base64` and `🕹️interaction`. The tree does not compile while they are like this. Restoring them to HEAD would replicate to all machines and could overwrite a peer's work, and auto mode refused it. A read-only watcher (8 h) starts playground #36 as soon as they match HEAD again.

## When I expect to finish
The time is unknown while the build is blocked. Once the six files are consistent:
- Playground build: about 45–75 min.
- en/de journey, oracle and ordered-map check: about 15 min.
- Writing up and closing the ticket: about 10 min.

If the hub link still does not fit in memory at `optLevel` 1, one more round is needed: split the link unit, or offload it once fleet credentials exist.

## Problems and fixes
| Problem | Fix | State |
|---|---|---|
| Missing exports: `residentGrantMegabytesV1`, `optionalModuleSpecifiersV1`, `AdmissionTempfailErrorV1`, `isArtifactCompilerTempfailV1`, `sceneOverlayLaneWire` (×2) | Implemented each with its schema, oracle and tests | Tests pass |
| Unbounded retry loop on admission tempfail | Retry with pauses of 5/10/20/30 s | Verified in runs |
| E0061 and E0026 from stale archive-load, emit and ingress copies | Restored them to HEAD | Reverted by the replica at 12:19 |
| E0599: `decode_pack_from_source` deleted | Restored the store trait | Reverted at 14:38 |
| Hub link needs 6937 MB with about 3.7 GB free | Per-package `optLevel` 1 constraint | Unverified |
| Warden killed #33 during host memory pressure | Relaunched | Done |
| Fleet offload declined (401, no credentials) | Not mine to set up | Open |

## What I anticipate
- More replays from peers until the replica rejects older copies by comparing content, not by time. `olderCopyVerdictV1` landed at 12:34, but a revert still came in at 14:38.
- The link may still be tight on memory on a 16 GB host.
- The journey may turn up UI or console regressions from code that changed since 03:56.

## Am I using all resources?
No. The bottleneck is not compute:
- The build is serialised on one native link that needs about 7 GB on a 16 GB host. Parallel agents would compete for the same memory budget and get stopped by the warden.
- Remote offload needs fleet credentials, which I can't set up.
- While the tree doesn't compile, more agents would only rebuild the same failure.
- Subagents were useful for audits (the missing-export scan); a fan-out would only help once the build passes.

## Clean, long-term speed-ups
1. **Replica changes guarded by their base content.** A peer change applies only if its base hash equals the local current content. Otherwise it becomes an explicit conflict event (CQRS), and the file is not overwritten. This removes the whole class of silent reverts that cost most of today.
2. **Atomic, compile-consistent changesets.** Publish a peer's edits as one changeset per logical change, never file by file. Gate it on a fast check of the affected closure: `cargo check` for the crate plus the missing-export scan, in seconds. Half-refactors, such as a deleted method whose caller still uses it, never reach other machines.
3. **Builds pinned to a snapshot.** Add a `--source=<snapshot digest>` option to `dev playground` and the unit runners. A long build then uses a known-good, immutable tree and no longer depends on live churn. The snapshots already exist under `~/.lv/o/.../c/<digest>`; this only exposes them.
4. **Fail fast before slow builds.** Before an hour-long native build, the playground runs the missing-export scanner (as a repo command, with its false positives fixed) and a `cargo check` of the component's closure. Errors appear within minutes, not after a 60-minute build.
5. **A shared artifact cache across the fleet, with offload set up zero-touch.** One machine builds the hub component; all the others fetch it by content digest. Machine credentials get provisioned by the fleet bootstrap, so "no credential 401" can't happen.
6. **Smaller link units.** Split `semio_hub_stdio_pdf_component` so that no single link needs more than about 3 GB. The memory ceiling then follows from the design instead of from opt-level tuning.
7. **File claims while editing.** Agents in the middle of a multi-file refactor take claims (`claim_add`). The replica holds incoming changes to claimed paths until the claim is released, so other machines never see a half-finished state.
