# 📈 Progress, Outlook and Velocity — 2026-12-09 12:45

This continues `📓️progress-and-velocity-1208-noon.md`.

## Status

**No end-to-end green yet.** Since yesterday noon, nearly all of the wall-clock time has gone to infrastructure, not to the PDF editor.

| Area | State |
|---|---|
| PDF-side fixes from r77 (canvas memo, clock stride, drain livelock, covered rows, clipboard harness, trace cap) | In source; natively verified |
| Page-editor tests | 85/85 green |
| Actor-host tests | 38/38 green, which confirms the `Lock<T>` receiver fix |
| Acceptance r79, gates | 5/10 checks. One harness bug fixed (`--lang` is now `--language`). Two failures open: the media-in archive reload hangs in `AwaitReplacement`, root cause under investigation; the registered-edit shell-commands test looks load-flaky. See `📓️acceptance-r79.md`. |
| Acceptance r79, e2e | Not run yet. Blocked behind the native `repo` reinstall. |
| Connected proof (r78) | Not run yet. Rerunning after the scope locks are refreshed. |

## Problems since yesterday noon, and fixes

| Problem | Fix | Note |
|---|---|---|
| The installed `repo` was older than the checkout, which blocked six actor-host attempts | `repo run repo-mcp:install` | — |
| The page-editor crate is not in the root workspace | Run it with `--manifest-path` on the PDF workspace | — |
| r78 failed after a 6.3 h Hub build: the committed stdio descriptor still had `inPalette: true` for 6 snapshot commands, while the source has `false` and a test asserts it | `repo run workspace:components -- describe stdio`. The first attempt failed because the decoder was older than a peer's `scopes` field. | `📓️connected-r78.md` |
| The cold release lane needed about 27 GiB, but the host had about 22 GiB free (`ELANEGROWTH`) | Removed an orphaned 8.8 GiB state root (`~/Library/Caches/semio/state/3f08bbea` r and t images, untouched since Dec 7). Peers consumed the space again within 1 h. | `📓️connected-r78.md` |
| **Repo tooling bug**: the rust image could never retire, with no quiescent moment in about 9 h | A Sonnet agent fixed four root causes: the gc skipped rust while compilers ran; the drain re-queued as a yielding writer so peers kept entering; the gc lease had no class, so the drain was cut at 15 s; a carried path blocked the dismantle. The result is a fair retirement turn with tests (fair, gc-drain, dismantle, wait, 81 lease-order tests), now promoted. Host free went from 20 to 32 GiB. | `📓️rust-image-retirement.md` |
| `repo-mcp:install` failed on peer compile errors | `bytes_text` made `pub` (crate split); `outcome::measure_trees` renamed to `outcome::trees` (peer rename). Peers fixed `schema_validator` and `verify` themselves. | — |
| Dependency scope locks were stale (peer added a spatial-kernel dependency) | `repo dependencies lock --scope ✏️s, 🌎️hub, 🏢️semio-tech` | — |
| Shared work fleet | Not usable for this job. Most workers are offline or failing their own `repo-mcp` bootstrap stage. The rest are 16 GB / 228 GB Macs with about 20 GiB free. Fell back to native. | — |

## In flight (12:45)

1. `repo-mcp:install`, compiling after the rename fix.
2. Scope lock refresh, then recut, then the r78 connected rerun: a cold release lane, so expect several hours.
3. Acceptance agent: a media-in diagnostic run, waiting on (1). Then the root-cause fix, the registered-edit binary, and the full gates + e2e run.

## Expected finish

- Native `repo` install: under 1 h, if no new peer compile error.
- Media-in fix plus full acceptance: wasm rebuild (1.5–2.5 h), then the sweeps (about 1–2 h), plus one or two fix iterations. **Acceptance green, apart from the connected-only features: realistic tonight (about 20:00–24:00).**
- Connected proof: a cold release Hub build of about 6 h, then the run. **Fully green including the connected report: realistically early tomorrow.**
- Each new peer breakage (compile error, stale locks, stale descriptor) has cost 1–6 h so far.

## What I anticipate

- More peer compile errors in the native `repo` crates (crate splits are in flight).
- More scope-lock and descriptor drift between recut and run.
- The thesis save/reopen deadline (r77) is still unproven.
- The gates stage has never been fully green; more harness drift is possible.

## Resources

- Memory is the binding constraint: 2.7 GB available, pressure *warn*, load 20 on 10 cores. That is saturated right now (the install, a peer gc, peer builds and my lock refresh).
- Agents: one Sonnet runs acceptance and triage. One Sonnet did the disk fix and is finished. Main coordinates and fixes infrastructure inline. More agents would only queue on memory, the cargo admission gate and the single-flight `repo-mcp:install`.
- Biggest wall-clock losses since yesterday noon:
  - about 9 h on disk starvation (now fixed at the root);
  - 6.3 h on a Hub build lost to a stale committed descriptor;
  - about 4 h of every cargo call queued behind failing `repo-mcp:install` runs.

## Clean long-term velocity improvements (new; earlier lists still stand)

1. **Descriptor drift caught at edit time, not after a 6 h build.** The committed component descriptor pair should be regenerated or verified by the cheap descriptor probe in the compile-health gate whenever a command definition changes. `inPalette` drift should fail a 30 s check, not the final Hub verification.
2. **Install must never be blocked by unrelated crates.** `repo-mcp:install` builds the whole CLI, so any peer error anywhere blocks every agent's cargo. Keep the last green native generation runnable, and install a new generation only when it compiles. Consumers keep using the previous generation instead of queueing.
3. **Atomic crate splits and renames.** Moving functions between crates (`bytes_text`, `measure_trees` to `trees`, `verify`, `schema_validator`) left callers broken for hours. The codemod-plus-check transaction from the earlier list applies here: the rename lands only when every caller compiles.
4. **Lock refresh as part of the dependency edit.** Adding a dependency should regenerate the affected scope locks in the same transaction. A stale lock should never be discovered by a consumer's build.
5. **Host space reservation for lane growth.** Admission checks free space once, then peers consume it. Reserve the projected growth at admission, as memory reservations already do, so a granted lane cannot be starved afterwards.
6. **Bounded images by construction.** Keep every sparse cache image under the APFS unmap limit by sharding, so evicting inside an image always returns host blocks. Retirement then becomes a rare exception instead of the only remedy.
7. **Orphan state-root collection.** Stale state roots, such as `~/Library/Caches/semio/state/<id>` with attached images and no holders for days, should be detached and collected by the warden automatically.
8. **Release-lane reuse.** The connected proof needs a release Hub. Keep one pinned, warm release lane per machine, shared by all proofs and exempt from eviction while a proof ticket is open. Rebuilding cold costs about 6 h and about 27 GiB every time.
9. **Fleet bootstrap health.** Most fleet workers fail the `repo-mcp` stage repeatedly. The fleet should run the last green generation instead of rebuilding from a broken live tree, so offload is available exactly when the local machine is constrained.
