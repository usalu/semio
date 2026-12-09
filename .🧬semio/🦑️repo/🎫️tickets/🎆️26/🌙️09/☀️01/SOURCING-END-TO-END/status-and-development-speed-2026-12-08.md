# Sourcing Status and Development Speed, December 8, 2026

## Progress

Sourcing is **not yet verified end to end** on the current tree. No launch since the campaign began has reached a listener. The acceptance bar is still the six-journey suite (`run-all-journeys.sh`), run in English and German.

| Launch | Furthest stage | Ended by |
| --- | --- | --- |
| e2e-1…7 (live tree) | Preflight or Cargo preparation | Peers' half-finished edits: an undefined export, a missing crate, a registry/script mismatch, a duplicate member, a roster change |
| cutb-5 (`--source-cut`) | Emitter, main Wasm component, extensions (about 2.5 h) | A peer edit of its own implementation set off 5 nested restarts and a new capture each time; exit 75 |
| cutd / cute | Cut preparation | Read-only overlay (EACCES), then "Retained recipe output differs from held cut" |
| cutf | Descriptor emitter compile, with cargo-growth grants active | The session ended (Dec 6, 21:00) |

## Fixed and landed (reports in this folder)

- **Cross-cut unit reuse:** the path-sensitivity scan no longer flags units that do not embed the cut path. `dsl_derive` and `semio_os_dsl` are now path-independent, so DSL consumers can hit the cache across cuts. A rustc oracle checks the scan. [cargo-cross-cut-unit-reuse.md](cargo-cross-cut-unit-reuse.md)
- **Cargo parallelism:** a resizable jobserver plus a cargo-growth controller replace `-j1` inside 768 MB command grants. It was seen growing in cutf. Its own tests were still pending.
- **Leaner Sourcing closures:** a new `semio-s-artifact-sourcing-curation-catalog` crate takes the extensions from 797 to 567 lock packages. A new `semio-s-artifact-stdio-json-io` crate means production no longer links `-json-tests`. [sourcing-closure-reduction.md](sourcing-closure-reduction.md), [production-test-crate-separation.md](production-test-crate-separation.md)
- **Repo command latency:** `cache gc --dry-run` went from 421 s to 75 s and CAS adoption from 99 s to 7.6 s. Real GC freed disk from 32 to 56 GiB. [repo-command-latency.md](repo-command-latency.md)
- **Cargo preparation:** scoped to the selected closure, recipe-memoized, with per-workspace shared leases. A synthetic 700-member repo went from 77 ms to 4 ms, and the real plan took 9.95 s. Graph receipts are now keyed by producer stamp, not by graph-code bytes. [graph-and-cargo-preparation-latency.md](graph-and-cargo-preparation-latency.md)
- **Restart-resilient commands:** the implementation is pinned for the whole run, a restart resumes the captured cut, there is one supervised worker instead of a nested chain, and half-edited modules get a settle-wait. [restart-resilient-commands.md](restart-resilient-commands.md)
- **Verification tooling:** a stale launcher binary, lane-relative Cargo manifests, nested `test-rust` discovery and the Vitest closure in `repo test-file` are fixed. [repo-verification-tooling.md](repo-verification-tooling.md)
- **Data safety:** no automated actor may delete inside an open ticket, and every removal is audited. 450/450 tests pass. [open-ticket-output-protection.md](open-ticket-output-protection.md)
- Smaller fixes: the catalog crate's relative path, a duplicate workspace member (removed twice), a regenerated entity-kinds catalog, and a promoted sealed implementation.

## Open problems

1. **Cut preparation reads live inputs.** Generators read through `BundleScript.originalRoot`, the live checkout, while writing into the cut overlay, so their output diverges from the held cut. It appears in about 57 files and must read the root they run in. The agent on this stopped with the session.
2. Existing Cargo preparation suites fail after the scoping change (`🎛️preparation`, `📥️original-control`, `queued-preparation`, `🪜️escalation`). No one has proved whether they failed before.
3. Capacity backfill and an adaptive graph slice pool: the agent was interrupted and has partial output only.
4. Snapshot work: incremental capture, clone-aware overlay admission and memoized lock settlement. Its results are not reported yet.
5. Some changes have no compile verification yet: the hand-patched Cargo.lock files (67 dependents) and the new crates.

## Expected finish

The next steps are: finish open problem 1, promote, launch `--source-cut`, then run the six journeys in English and German. With a warm unit cache and grant growth, the launch should take well under the earlier 2.5 h. There is no reliable ETA, because the live tree keeps changing under peers' edits and capacity is shared with other sessions.

## Resources

- 16 GiB, 10 cores, now 56 GiB of free disk.
- Up to six concurrent Sonnet implementation agents and two Haiku audit agents. Every agent was stopped when the session ended.
- The binding limit is host memory, not agents. Most commands spent minutes in admission behind 4 GB edit-health and typecheck grants from other sessions. Load sat around 4–11.

## Long-term solutions for development speed

1. **Immutable inputs end to end.** Every command (graph, preparation, generators, build) reads one content-addressed source cut and one sealed implementation. Nothing reads the live tree after capture. This removes restarts, divergence refusals and half-edit failures.
2. **Content-addressed everything.** Key units, recipes, graph facts and lock settlement by input digest, never by absolute path or implementation bytes. A new cut then costs only what actually changed.
3. **Incremental capture.** Capture is stat-journal or FSEvents-driven, uses a compact binary manifest and clone-based overlays charged at their real cost.
4. **Atomic multi-file edits for agents.** Concurrent writers to `Cargo.toml`, the registries and locks caused most live-tree breaks. Changes should land as one atomic changeset, staged in a private overlay and published by rename, or flow through generated projections (one source of truth), never through hand-edited duplicates. Cargo members and root command loaders should be derived from declarations, not edited twice.
5. **Resident build daemon.** Keep the graph, the cargo-preparation memo and the unit-cache wrapper warm in one per-machine process. Read-only queries (`metadata`, `status`) answer in milliseconds without admission.
6. **Scheduling.** Use backfill admission, priority by interactivity, grants that grow with demand, and the fleet for cold compiles. Small tasks never wait behind large ones.
7. **Production/test separation by convention.** The carve convention puts production mounts into `*-tests` crates; 793 such edges exist. Fixing the convention shrinks every closure.
8. **Fast feedback lanes.** Fixture-only checks (`test-file` against a sealed cut, under 10 s) for agents before full builds. Each test checks its own changed closure, never the whole tree.
9. **Ticket hygiene.** One coordinator owns a shared ticket. Subagents never close it, and generated output lives under owner-scoped subfolders.
