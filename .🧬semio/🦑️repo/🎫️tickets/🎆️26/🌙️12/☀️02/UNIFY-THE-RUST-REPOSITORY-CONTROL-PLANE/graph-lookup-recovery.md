# Share cache lookup recovery across graph owners

The live host plan of `20261205T062248563Z-30556-d4cum1` recorded 11 project-gate retry sleeps and 105.1 cumulative seconds of backoff during a 120-second sample. During the same interval project owners continued to settle and the Graph inventory presence check took 220 ms over 37 operations. See [live graph owner and fleet cache audit](live-graph-owner-and-fleet-cache-audit.md) for phase attribution. The live plan ran its captured source independently of this change.

The existing project-record fleet port now allows one foreground recovery owner per process and exact cache endpoint, instance and breaker-state directory when a transport or authentication failure opens recovery. Other foreground owners take the existing local inference branch while recovery is active. The recovery owner retains the two-attempt policy and can still seed its record from a recovered cache. Record-specific integrity failures retain per-owner handling. The existing remote cache breaker controls transport health. Explicit look-only calls, publication retry, signed cache validation, and physical Graph Store admission remain on their existing paths.

The graph owner withdrawal signal reaches the retry sleep and active supported cache operations. An interrupted claimant gives back any acquired hold. The observation scope releases the gate on every settlement and checks withdrawal before publishing computed bytes. Separate ports sharing the same cache namespace cannot take a second retry slot. A cancelled recovery owner yields that slot promptly, allowing the next admitted owner to query the recovered store.

| Physical 12-owner fixture | Existing port | Shared recovery |
| --- | ---: | ---: |
| Exact local graph owners | 12 | 12 |
| Initial in-flight metadata calls | 12 | 12 |
| Backoff sleeps | 12 | 1 |
| Injected cumulative lane milliseconds | 180,000 | 15,000 |
| One observed wall time | 28 ms | 44 ms |

The injected clock counts would-be lease time. It does not measure production elapsed time or promise a wall-clock speedup. The fixture creates real input files and compares the local graph against independent Python output. A separate run first let the physical files age past the authored observation window, then produced the normal Graph receipt with all 12 exact inference record digests while exercising the same 503 outage. In the held recovery case six owners in a second port settle independently, one metadata request occurs while recovery is held, and cancellation aborts the original observation before compute or publication. A normal new admission after cancellation reaches the real fixture cache and can acquire a claim.

Maintained publication retry, lease wait, and real Graph take suites pass together. The retained cache-hit recovery case still takes the existing published record after a transient fault without local computation. All 38 tests passed, with 254 assertions. The scoped TypeScript configuration covers the port, graph caller, observation declaration and neutral fixture.

- Exact product and test paths: [material roster](graph-lookup-recovery-materials.txt)
- Test-first port measurement: [driver](measure-live-graph-retry-owner.ts)
