# BIM Progress, Capacity and Convergence

2026-12-13 03:51 UTC

## BIM source and verification

- The private IFC4 source covered all 35 House openings and the first authored Space, `sp-a1`, coming into this checkpoint. The first roof-attached wall now has a source driver that finds the authored roof under paid work and advances storey lookup, attachment, wall geometry and writer transfer. The staged House fixture checks the first relation and controlled retirement. That fixture has not executed and does not check the complete emitted geometry.
- The previous-space receipt can now hand off to the next IFC4 Space placement. An independently staged covering-slab proof derives `sp-b1` clear height from the House source. Its 2.3 m result matches both historical IFC captures (`20261213T035048377Z-806-c9174v`). The bounded-room ring and second IFC Space body/product remain open. The isolated slab proof rejects a same-storey hanging ceiling.
- The separate IFC2X3 writer preamble is bound to the authored project author and organization. The staged Rust fixture compares its first five rows against the warm writer and checks a wrong revision, denied work and receipt replay. IfcOpenShell independently made and round-tripped all five expected rows for the House identity and for an apostrophe with an empty organization (`20261213T034648566Z-99944-z1ji30`). This exercised the portable vectors and the IFC library. The staged Rust fixture and normal editor export have yet to execute.
- IFC4 and IFC2X3 still need the remaining authored families and an export completion proof before the editor can serialize and publish a new cold House run. The roof-wall fixture exercises the private driver only. The existing mounted export route still refuses incomplete cold graphs.

## Staging and coordinator convergence

- Verified the pinned 311-file source parent `house-bcf-all-openings-64-roof-space-scoped-product-fixture` at `e0866329719e2f4c36164d505ca2019973c8521d0f9ed0964c11d8f488ec0619`.
- The two disjoint deltas are `roof-wall-source-and-fixture-delta` at `a7d522b9c77315b11b040efc54ffae92bb7bc24d52ca22fa7ee80d2b4fced1ed` and `next-space-and-ifc2x3-owner-history-delta` at `97d69da7bed85695514ecef3443fd1a0173d658296ad9ac8260d55b141ec7631`. The latter includes the rebased next-space placement. Do not apply that earlier placement delta as well.
- Checked all parent and delta object hashes. Rustfmt parsed the eight changed Rust paths and the separate Space cover donor. The two deltas compose to 314 paths. No full tree copy was generated during this checkpoint. Verification run `20261213T035025940Z-725-792kgr`.
- The same three live preimages still differ from the parent, in `hub/Cargo.lock` and the OS inference inferred-field and driver sources. Resolution and promotion need a fresh authority-owned base. This machine is g1-m15, which the coordinator retired after stale-base writes. The local archive and delta paths retain source custody. Shared product source was neither edited nor published and no daemon restart was attempted.
- Local census at 03:39 UTC showed 0 ready, 1 working, 14 silent, 3 offline and 1 absent. The later scheduler query at 03:50 UTC returned HTTP 401. There is no newly verified remote admission or current browser, Stdio or WGPU acceptance artifact for this source.

## Resource incident

The original application-memory incident came from UI generation reentering through Cargo. The recursive tree had 388 descendants and about 23.5 GiB of aggregate RSS when cancelled on a 16 GiB Mac. A source-level reentry rejection and process-containment regression are privately staged. The Warden idle process and orphan policy repair passed six isolated tests. The live capacity command still needs the missing sampler export, and the admission query was exercised through a pinned private overlay.

In this checkpoint the OS `fseventsd` process rose above 4 GiB RSS at roughly one CPU core while the replica daemon was also busy. At 03:50 the processes were at about 3.0 and 0.9 GiB RSS respectively. The separate admission query reported about 3.09 GB raw free disk, 29,379 MiB swap, warning pressure, −2,673 MiB memory headroom, and zero project grants or waiters (`20261213T035048390Z-805-n1hbkn`). No zombie process or ownership-safe process reset was identified. The protected historical capture lease was still alive.

A read-only audit found that macOS FSEvents excludes certain top-level directories at stream construction. The replica callback already filters nested ticket-generated paths, after the OS has delivered them. Directory observation may contribute to this pressure. The samples do not establish which path or client caused the FSEvents growth. The chapter to instrument is `repo/…/shared-worktree/replica/watcher/fsevents`, with logical filtering in the shared filesystem watch policy and the replica roots module.

Used three GPT-6.1 Terra High execution lanes over the checkpoint for the roof wall, second Space and IFC2X3. Used GPT-6.1 Terra Low for focused source and watcher audits. The local machine ran short syntax and fixture jobs and handled source verification. Local compilation or a forced remote retry would add pressure without a viable admission. Current CPU or memory saturation is not a suitable throughput target.

## Work remaining and timing

The next source work is the bounded `sp-b1` wall-face ring and remaining IFC families. The next verification milestone is an admitted compile of the exact source cut and the first paid cold House run. Runtime completion still requires complete cold IFC4 and IFC2X3, BCF tied to the same current IFC, the hosted and WASM downloads and edit/reopen checks, installed Stdio and WGPU, and production mount. The complete ETA remains open while the family frontier and the authorized build admission are both unresolved. An admitted run gives an evidence-based time for the first compile and can expose any fixture failures.

## Long-term improvements

1. Put build, generator and worker descendants under one physical host budget. Classify real process trees, sum their resident memory, enforce a small bounded work queue with pressure-aware backoff, and cancel owned descendants promptly. Make the UI generation reentry regression an ordinary required check. Admission should use live pressure, physical disk and swap with measured per-target peaks and an OS reserve.
2. Keep content-addressed generated products outside the recursive shared-worktree stream when possible. Keep the durable ticket inputs and small evidence manifests inside the worktree and resolve their generated artifacts by content identity. Validate native event coalescing, newly created nested exclusions, rename and rescan correctness on macOS, Windows, Linux and devcontainers. Capture bounded per-root event-rate and queue-depth counters to correlate RSS and event load before changing the watcher.
3. Build from authority-pinned source snapshots with exact closure hashes and read leases. Exchange small disjoint deltas and artifact receipts. Verify the base, touched files and current authority at publication. Keep the build cache keyed by source closure, toolchain, platform and features so all agents can reuse admitted work.
4. Give each BIM admission family a small schema-first conformance target and paid-turn fixture. Run independent IfcOpenShell and BCF identity checks cheaply, then compile or execute only affected shards. Reuse one admitted, provenance-checked browser, Stdio and WGPU artifact across acceptance to avoid repeated app and schema recompilation.
5. Keep cache reclamation bounded and lease-aware. Measure blocks reclaimed per scope, back off on repeated zero-yield scans and avoid whole-tree duplications for source custody. Expose live build grants, worker identity, last heartbeat, ETA confidence and scoped diagnostics through one fleet query so another agent can resume from evidence.
