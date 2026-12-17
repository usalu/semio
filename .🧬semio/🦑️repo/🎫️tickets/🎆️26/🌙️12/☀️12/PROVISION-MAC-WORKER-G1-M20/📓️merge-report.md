# 🧾️ Reconciliation of g1-m20's Local Work With the Fleet (Step 8)

## Inputs

- The preserved copy `~/.local/share/semio/preserved-g1-m20-20261214T052945/` (SHA-256 list in `🔣️preserved-g1-m20-20261214T052945.sha256.tsv`).
- The `lost/<hlc>/` copies written by the receive-only join.
- The live fleet files and blob history under `/Volumes/semio-store/v1/`.

## Resurrection Incident and Engine Fix

When the marker lifted, the daemon republished 241 files that the fleet had deleted. The cold join had kept stale local copies of them. There were three causes:

1. `🛬️engine-follow/🦀️.rs` `remove()` kept a differing stale copy as `keep_local`. Now, in receive-only mode, a copy not edited after the rebaseline goes to `lost/` and the delete is applied.
2. `⚙️engine/🦀️.rs` `compare_eligible` / `compare_step` skipped delete heads. Delete heads are now compared, and a stale existing file is queued.
3. `⚙️engine/🦀️.rs` `publish_paths` lifted the marker before its restore branch ran. It now captures `restoring` before the lift.

TS twins: `🛬️materialise/🟦️.ts` (delete apply) and `🟦️.ts` (publish exemption). The TS lift already ran after restore.

Tests:

- Rust scenario `a_cold_join_keeps_a_stale_copy_of_a_fleet_deleted_file_under_lost_and_never_resurrects_it`.
- TS test in `🧪️tests/🧭️rebaseline.ts`.
- Shared fixture scenario in `🌐️scenarios.json`, with the new `rebaseline` step in the schema, the Rust/TS players and the Python reference model.

Results: Rust scenarios 144 passed; TS 12 + 39 passed; the Python model agrees on 34 of 40 scenarios, and the other 6 are outside the model.

Cleanup: g1-m20 published deletes for 240 of the 241. The AppleDouble `._🟦️.ts` was deleted by g1-server.

The fix reaches the fleet only with the next coordinator native publish.

## Classification (`📜️reconcile-classify.py`)

| Class | Count |
|---|---|
| contained | 796 |
| delete-pending | 160 |
| fleet-version | 451 |
| history-version | 3267 |
| local-work | 374 |

A provenance pass (`📜️provenance.py`) found 27 local-work rows with no lines new to the fleet history. These became contained.

## Merge Plan and Apply (`📜️reconcile-merge.py`, compare-and-swap)

| Action | Count | Result |
|---|---|---|
| take-local | 300 | written |
| merged (diff3, clean) | 12 | written |
| delete (WFC-END-TO-END ticket renamed fleet-wide) | 160 | deleted locally, superseded: g1-server re-put the folder at 19:39, so the replica restored it (see Follow-up) |
| conflict | 28 | resolved by hand or agent (below) |
| contained | 14 | nothing to do |
| review-fleet-absent | 4 | dropped: the adopt module was deleted fleet-wide |
| review-no-base | 1 | kept fleet: the placement oracle moved to `🐍️.py` |
| lockfile regenerate | 13 | verified (below) |

## Staleness Pitfall

Many local versions were snapshots older than the merge base, because history keeps only 60 versions and intermediate blobs were garbage-collected. A merge can then read the staleness as deliberate deletions and revert fleet code. Three checks were run:

- `📜️recheck-applied.py`, a full-history base recheck: 310 of 312 were the same, and the 2 that differ were already back at the fleet version.
- `📜️staleness.py`, a time-based check: 6 WFC rows flagged, all false positives (`🗑️generated/stale/README.md`).
- Build verification.

These files were reverted or fixed by hand:

- `…/🛤️light-lane/🦀️.rs`: back to the fleet version, rule `lane-loan`. The local test in `🎫️gate/🚪️selection/🧪️tests` now asserts `lane-loan`.
- `…/🧵️canonical-edit/🧳️source/🦀️.rs`: `widened_demand` restored; the local `SealWindow` and telemetry tests kept.
- `…/🔌️plugin-app-impl/🦀️.rs`: `.into_pages()` restored.
- `🌎️hub/🧩️compositions/🀄️wfc/🦀️.rs`: fully qualified `semio_plugin::LocalizedLabel`.
- `…/🖼️render/📥️staging/🧭️interaction/🦀️.rs`: back to the fleet version. The stale local snapshot had re-added the reserved commit `permit` that the fleet deliberately removed from the interaction verb.
- `✏️s/🔌️plugins/🀄️wfc/⚙️engine/🔍️search/🧪️tests/🔬️unit/🦀️.rs`: the local deletion of the `luby` test was kept, because `luby` moved to `🎰️restart` with its own fixture test.

## Conflicts (`🗑️generated/conflicts/NN`, applied by `📜️apply-resolved.py` with compare-and-swap)

- **01–04 (WFC grid2d/bitmap).** Every fleet line was kept. Ported from local: the `change_rule`/`change_tile_label` imports, the 128 width/height cap, paid `allocate`, bounded diagnostics, and unwrap→`?`. File 04 is a large redesign that was checked by reading and by the build.
- **05–15 (os, process).** Fleet structure kept, with the local additions merged.
- **16–23 (repo library).**
  - 19 adds a `StorageFull` refusal check to the lanes pool.
  - 22 appends 2 broker tests.
  - 23 was resolved against the live file.
- **24–28 (replica engine).** The fleet version was kept. Local was a stale Dec 13 snapshot: the fleet had moved that code into `🧾️manifest-proof/🧮️digest`, `📒️journal/🔭️rounds`, `🧷️packgate`, `🔏️rules` and `💽️engine-persist`.

## Lockfiles

`cargo metadata --locked` passes for the root, `🧰️framework`, `🌎️hub` and `🀄️wfc`. Two lockfiles had fallen behind their manifests: `🏭️bridge` and `🔲️grid2d`. They were regenerated with `cargo update --workspace --offline`, which only adds workspace path entries. The remaining plugin artifact locks only failed offline downloads of crates.io wasm dependencies; they did not fail on drift.

## Build Verification

`check --tests` on the 22 non-WFC merged crates found only pre-existing errors:

- **tool-run test dev-dependencies.** `semio-framework-tool-run`'s test dev-dependencies are not linked. Its manifest and those tests are unchanged since Dec 12.
- **Replica engine-follow.** The fleet's concurrent `older_copy_verdict` refactor in `🎣️tiers` was in progress at 19:41.

Results:

- The `🀄️wfc` and `🔲️grid2d` workspaces pass `check --tests`.
- `🖼️bitmap` is blocked in `semio-plugin-retained-command-operation`. Its `📃️mounted/🦀️.rs` is g1-m17's newer put (about 20:52), on top of g1-m20's take-local publish (19:58). It references `admission_generation`, `committed_witness` and `PublicationWitnessOutcome`, which the fleet has not delivered yet. This is fleet work in transit, not merge drift.
- At 21:12 the replica installed 1,104 older fleet heads it had lacked; all are byte-identical to their heads.
- After a handover at 22:16, the replica re-scans with about 433k incoming queued. Whole-tree builds are only meaningful once the queue drains.

The full list of applied paths is in `🔣️merge-applied.tsv`. For a while the job context facade lacked the `LawHygiene` / `register_law_reset` exports. I added them temporarily; the owning agent then added them itself, and I removed my duplicate. The hub workspace cannot resolve its targets on this worker until the `🗄️stdio/🤖️generated/🧪️editor-laws` generator runs; nothing in the merge touched that.

## Follow-up Audit (2026-12-15)

**All merged paths match the fleet.** `🔣️merge-applied.tsv` was checked against the store journal and the newest folded snapshot.
- Take-local: 300. 284 are g1-m20's own latest puts; on the other 16, another origin built on top.
- Merged: 12.
- Conflicts: 28. 13 kept the fleet version, so nothing was published.
- Lockfiles: 13. The wfc `Cargo.lock` equals g1-server's snapshot put `a2e5b9af…`. The older g1-m02 segment event, whose blob is compacted, does not apply.

**The 160 WFC-END-TO-END deletes never reached the fleet.** g1-server re-put the folder at 19:39 CET on Dec 14, before my local deletes at about 20:00, and the replica restored all 160 byte-identical. The fleet keeps both `WFC-END-TO-END` and `WFC-PRODUCTION-READY-END-TO-END`. Removing the old folder is the WFC ticket owner's decision.

**Peer deletes: there is nothing to confirm.** `repo replica confirm --origin=g1-m07` and `--origin=g1-m13` both report that nothing is paused or quarantined.
- The 66 held g1-m07 deletes in `.cache/f/held-stale.jsonl` were stale. g1-server and g1-m14/m15/m12/m03 re-put every one of those paths within seconds of the delete. Applying them would remove live files, so they correctly stay held.
- The g1-m13 `publish-held` finding is limited to `.git/objects` puts from a retired machine running code below the fleet's publish floor (level 0, floor 3). It clears when g1-m13 runs newer code, or once it is decommissioned.

**Replica drain.** After the handover restarts, the daemon re-applies the fleet tree at about 30 changes/s. The incoming queue went from 436,516 to 267,241 between 16:15 and 18:20 CET. The tree walk grows by about 22k paths every 18 minutes. The boot-program `refused-same-version` errors in the replica log come from another origin's unfinished `boot.mjs` edit, which did not raise `bootVersionV1`; they are not related to this ticket.

**Build verification.** A `check --tests` on the wfc workspace waited 2 hours in the capacity gate and never got memory: the graph service (1.5 GB) and gc hold this 16 GB worker below the 3.3 GB floor. The run was cancelled. Whole-tree builds are re-run after the drain (below).

## Open Points

- **Peer deletes:** resolved. Nothing to confirm; the held g1-m07 deletes are stale and must stay held (see Follow-up Audit).
- **The engine fix** needs a coordinator native publish.
