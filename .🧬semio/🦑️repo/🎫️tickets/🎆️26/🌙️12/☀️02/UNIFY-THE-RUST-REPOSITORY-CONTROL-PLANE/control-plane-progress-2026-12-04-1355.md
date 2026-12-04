# Control Plane Progress — 4 December 2026, 13:55 CET

## Release and source custody

The installed macOS executable remains generation 679b007c11d2. Its qualified source receipt and public acceptance are recorded in guarded-cargo-go-exec-release.md; that release took 472.88 seconds, including 325.95 seconds of Cargo, and restored 355 local compiler outputs.

The active next release is sealed at source SHA-256 5f106a16328b154c3f6dbaf72fe2c9949fc597235ba572c6f63c2b2e0943cbdf. Capture included 173,196 files and 1,705 MiB in 66 seconds, and all 39 selected inputs matched their previously observed hashes. Both Windows x64 MSVC and Linux ARM64 musl physical source envelopes passed all 362 first-party units; the sealed task model passed 13 tests. This is source and compilation-envelope evidence, not execution on those platforms. The Linux no-follow follow-up arrived after capture and is not included in this source pin.

At approximately 13:55 the release owner observed 234 of nominal 401 Cargo artifact frames after about 470 seconds wall time, including roughly 370 seconds in compiler phase. The working estimate was another 4–6 minutes to publication, approximately 13:59–14:01, conditional on linking and source verification; qualification was estimated at another 2–4 minutes. This is a forecast, not an activation time or a guarantee. The exact current plan and cache state differ from the prior 472.88-second run. Native Windows runtime verification remains outstanding; endpoint authentication succeeded, but shared-volume consent prevented readiness and replica observation.

## Resource snapshot

At 13:54:41 CET the capacity service sampled a 10-core, 16,384 MiB macOS host: 2,900 MiB available, a 2,048 MiB floor, warn pressure and 1,325 MiB swap used. Capacity evaluation reported -51 MiB headroom after reservations and one graph-plan upgrade waiting for memory. This is a point-in-time admission sample, not CPU utilization or a continuous trace. The release grant carried four job slots and 2,038 MiB reserved, with 1,289 MiB currently observed and 1,676 MiB observed peak; its compiler was constrained to one slot by the actual reservation. Another graph-plan reservation held 5,510 MiB with 5,356 MiB observed, while requesting an upgrade to 6,583 MiB. Scheduler status separately reported no running jobs; it is a separate accounting view and must not be interpreted as an idle host.

The 13:55 cache status reports 3.59 GiB used in the graph partition against a 5.00 GiB mounted capacity, and 6.63 GiB used in the Rust partition against 54.00 GiB mounted capacity; host allocated bytes differ from logical used bytes. A prior collection reported reclaiming 5.08 GiB, and subsequent exact compiler keys were rebuilt that had previously been local hits. The evidence demonstrates pressure and lost reuse, but does not identify which collection deleted those keys.

## Development speed priorities

1. Preserve exact-source and executable receipts through one build per digest, run qualification from outside the sealed tree, and reuse verified compiler outputs without sacrificing the final two source checks. Earlier scratch inside a source seal invalidated a completed compile.
2. Admit compiler concurrency using the captured Cargo unit graph and the actual live grant. The graph-aware production call is included in this seal, but the 2,038 MiB release reservation allows only one slot; the two-slot replay is not a measured release speedup. Track queue wait, job count, per-unit RSS, cache hits, link, verification and publication separately.
3. Improve graph admission and repeated reads using authenticated, reusable projections and bounded indexes. The graph-plan upgrade presently competes for substantial memory; the 4,096-key task-input fixture exposed order-sensitive JSON parsing that exceeded 30 seconds, while equivalent sorted keys took about 50 ms. The parser correction and its physical worker verification are in progress and are not part of this sealed release.
4. Track migration by successful public command mode and platform. Nine operation rows lack registered native front-door handlers, although several already use Rust workers after the retained graph or execution owner admits them. A direct current sealed catalogue read is a candidate once the actual shared-store and owner-registry custody is implemented; frontend validation alone is not full ownership.
5. Keep portable schema fixtures, independent oracles, cancellation and held-lease tests next to each route. Maintain a real public-path dashboard journey and prioritize a usable Windows execution worker; Linux and Windows source-envelope checks cannot substitute for runtime proof.

Evidence: indexed-frontier-release.md, guarded-cargo-go-exec-release.md, release-compiler-lane-sizing.md, native-task-input-index.md, json-unsorted-cursor-audit.md and native-positive-route-candidate.md. Capacity and cache values are read-only repository service observations at the times stated.
