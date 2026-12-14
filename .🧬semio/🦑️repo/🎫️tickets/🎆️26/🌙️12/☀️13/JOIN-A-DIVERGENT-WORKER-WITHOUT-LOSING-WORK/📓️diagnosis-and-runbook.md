# Why g1-m20 does not join, and how it joins without losing work

## Diagnosis

The new worker's checkout `/Users/ueli/Documents/semio` diverges from the fleet: about 346k identical paths, 568k missing, a few thousand stale, and 30+ conflicts, edits and new paths. Those numbers come from the worker's own read-only surveys.

1. **Plain `repo replica join` refused.** On a fresh state (no `.cache/f/state.ckp|wal`) it walked the worktree and refused when any shared file differed from the store (`error.refused`). A long-lived checkout always differs, so plain join could never succeed.
2. **`join --adopt` is unsafe.** It surveys first and then publishes the local edits and new files (`publish_paths`) based on that survey. Publishing is not a compare-and-swap against the surveyed fleet head, so a fleet edit made between the survey and the publish gets overwritten. The worker proved this in synthetic stores (`sandbox-race.md`, `sandbox-native-race.md` in the worker's ticket). Claims and land locks do not cover replica publishes.
3. **Published adoption planners misread the store.** `plan_only` uses `Replica::open`. That seeds from a snapshot only when a journal starts above segment 0, and it folds a single bounded batch (`readEvents`) per origin. So the survey can run on an incomplete manifest and classify fleet files as new.

The adoption problems are hard to fix, but a different route avoids them. The engine already has a tested **receive-only rebaseline restart** (`.cache/f/boot/rebaseline.json`). While the marker exists, the replica:

- publishes nothing until it has caught up with every origin and compared every head;
- keeps each local file that differs from the head and was written before the marker's `atMs` under `.cache/f/lost/<hlc>/<path>`, then installs the fleet head;
- publishes, after the lift, only paths the fleet never saw, plus edits written after the marker.

## Change

`repo replica join` on a fresh, divergent worktree no longer refuses. It writes the rebaseline marker and joins receive-only:

- Rust: `⌨️cli/🧭️repo-cli/🚦️verbs/🌱️replica-join-verbs/🌱️seed-join/🦀️.rs` (`Replica::mark_rebaseline` is now `pub`).
- TypeScript twin: `🧮️operations/🟦️.ts` `joinV1` (returns `differing`). `JoinRefusedV1` and `error.refused` are removed, and the new text is `join.rebaseline` (en/de).
- TypeScript apply: `🛬️materialise/🟦️.ts` `rebasedCopyV1` gives the TS apply the same receive-only rule the Rust engine has. Before this, under the marker, an older but differing local file was held back and published over the head.

## Verification

- New Rust test `scenarios::tests::a_cold_join_of_a_divergent_checkout_keeps_local_bytes_under_lost_and_never_overwrites_a_concurrent_fleet_edit`. A cold replica with a stale local edit and a local-only file joins while the fleet edits the same path during the join. The result: the replica publishes nothing while held, the fleet's edit wins on both machines, the stale bytes sit under `lost/`, and only the local-only file is published, exactly once. Passed, together with the existing receive-only restart test.
- TS replica suite (`🔁️replica/🧪️tests/🟦️.ts`): 90/90 passed. The join test now asserts a receive-only join, fleet bytes installed, the marker present and the local bytes under `lost/`.
- `cargo check -p semio-framework-replica-join-verbs --lib` passed.

## Runbook for g1-m20 (operator, on the worker)

The worker does not receive source until it has joined, so it needs a native `repo` built from this source.

1. Wait for a fleet-published Darwin ARM64 native binary whose source digest includes this change. Stage it the same way as before (`stage-native` via the boot entry, then the self-check).
2. Do **not** run `join --adopt`.
3. Stop local agents that edit the checkout, or accept that their edits after the marker are published as normal edits once the join catches up. That is ordinary fleet behaviour.
4. Run `repo replica join` with the g1-m20 identity. It prints `join.rebaseline` with the number of differing files.
5. Activate the prepared user agents (`📜️activate.sh` in the worker's ticket). The daemon stays receive-only until it has caught up, then lifts the marker.
6. Reconcile what is under `.cache/f/lost/` on the worker: the snapshot-fold repair, the sealed-root anchor change, the Cargo.lock line and the other local edits. Three-way merge each one against the then-current fleet file and save it as a normal edit.

## Not fixed here (follow-ups)

- `join --adopt` still publishes local work with no compare-and-publish protection and should be retired or made receive-only.
- `plan_only` and the adoption survey still use a manifest that can be incomplete (one bounded refresh, snapshot seed only for compacted origins).
- On the coordinator, the CAS disk guard refused local builds twice while `df` showed the 10 GiB CAS image 36–80% used (the guard reported 99–119%).
- No fleet worker had a ready checkout for remote test runs (`worker-checkout-unavailable`).
