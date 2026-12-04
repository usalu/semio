# Demand-Driven Current Graph Reads

The native public launcher now selects a dedicated captured kernel for ordinary current graph queries. Bare `graph`, `show projects` and `show targets` use the current-generation policy. A named project uses it when explicitly requested. Policy selection honors effective options, pin and reuse semantics, and the boundary before opaque child arguments. The reader keeps the existing issued invocation and authenticated Graph store. It checks the current pointer and manifest once per reader. Current catalogue queries project names directly from the admitted metadata, and a named project reads its sealed closure. A successful local current read skips the opportunistic fleet upload. A missing seal returns the existing typed, localized refusal, including current build progress when known. When the fleet already has a viable matching current generation, the existing restoration authority still applies.

A whole-graph read still uses the existing 3,072 MiB assembly reservation once a metadata-only reader proves a usable current seal. The probe drops its Graph custody before the capacity queue. After the grant, a fresh reader re-authenticates the seal for expansion and output. Fresh graph planning and its scheduler policy use the existing authority. Whole-graph formatting is already incremental in Rust, but its source is still one expanded graph. Removing the assembly reservation requires bounding that upstream expansion and validating the whole document before publishing it.

## Actual checkout

| Command and route | Elapsed | Peak physical footprint | Result |
| --- | ---: | ---: | --- |
| `graph --graph-policy=current --json`, original shared kernel | 337.42 s observed | | Cancelled the owned probe while waiting for 3,072 MiB, before a generation check or stdout |
| Same graph command, demand-based gate | 15.87 s | 337,134,624 B | Typed no-seal refusal, empty stdout |
| Same graph command, dedicated captured kernel | 8.00 s | 206,341,080 B | Typed no-seal refusal, empty stdout |
| `show projects --json`, dedicated captured kernel | 5.39 s | 209,830,824 B | Typed no-seal refusal, empty stdout, live owner inventory reported |
| `graph --graph-policy=current --json`, reader separated from the capacity wait | 11.87 s | 191,120,272 B | Typed no-seal refusal, empty stdout |

The profile for source materialization shrank from 42,647,936 to 34,616,330 bytes. The latest whole-checkout command found no usable whole-workspace seal. In an isolated case-sensitive test repository, the native launcher returned projects, targets, one project, and the requested project file from a genuine published three-owner seal, with Rust projection proven by the launcher profile. The full-document fixture reached the exact admitted generation, then expired while other work reserved 5,838 MiB pending and the genuine host floor remained in force. In the revised production path, a probe releases Graph custody before the same capacity wait. Previous whole-document projection proof is recorded in [Native Graph Projection](native-graph-projection.md).

## Graph planning memory

A real full-checkout selected plan passed 2,443 MiB with only 31 of 625 owner checks completed, at 207,598 distinct source observations and 704 verified memo rows. It requested 5,284 MiB on re-admission. This happened inside source inventory and owner verification, ahead of graph assembly or JSON output. A later plan log independently reports 32 of 626 owners completed during another repeat request of 5,394 MiB.

The observation authority now traverses retained owner layers directly for its ordered exact union. It skips the separate identity set and intermediate flattened array. Memory sampling and its weak collection tracker count physically retained references and take the policy-sized sample directly. Sampling used to materialize the entire exact union, extend its lifetime in the live worker and build it again after owner work changed the scope. Settlement still uses exact neutral fact equality and preserves contradictory observations.

A reproduction at 625 owners, 768 observations per owner, and 25 diagnostic ticks was run three times in each mode. The exact counting comparison uses the same canonical code and forces an exact union on each poll, which isolates the allocations caused by the former reporting behavior. Both paths produce 216,672 ordered distinct records with SHA-256 `77678d9686eecdb4a9123c8adf53c848d752e63f7252f819b25c3c135c87e9b2`, independently derived from the declared shared and unique ranges.

| Scope sampling | Reporting time | Sampled JS heap peak | End-to-end fixture elapsed |
| --- | ---: | ---: | ---: |
| Exact union on each poll | 265–314 ms | 98,015,966–102,398,272 B | 453–512 ms |
| Bounded physical reference sample | 1 ms | 56,474,429–61,867,956 B | 233–277 ms |

No live planner was interrupted or restarted. The benchmark quantifies the sampler allocation only. End-to-end peak memory for a newly admitted full-checkout planner after the sampler change remains unmeasured.

## Verification

The joined command, selection, capacity, generation, and scope-row suites passed 42 tests with 706 assertions. After the custody split, the nine current-generation tests and ten release, conflict, older-record and abort-backoff tests passed in separate processes. The combined rerun reached the same passing command, selection, capacity, and scale assertions before the host warden cancelled its aggregate test process. Route declarations are validated against strict AJV and an independent SQLite query. Current generation behavior uses the existing independent Python graph oracle. The scale case checks exact observation content across owner layers. The isolated launcher fixture passed for catalogue, single-project, and file outputs under live capacity policy. Full checkout results used the ordinary public native entrypoint with profiling enabled and issued controls intact. The proof inputs are `verify-public-catalogue.ts` and `measure-current-observation-report.ts` in this ticket.
