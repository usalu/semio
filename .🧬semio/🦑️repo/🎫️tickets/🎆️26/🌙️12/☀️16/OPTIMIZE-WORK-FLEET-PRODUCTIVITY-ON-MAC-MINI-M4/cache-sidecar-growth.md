# Cache sidecar burns a core and grows on g1-server (2026-12-20)

Status: cause NOT proven; no code changed; no test added. Evidence and ruled-out hypotheses below.

## Evidence (measured)
- Old pid 73497 (started 14:57, JSC heap 7.7-8.9 GB per `v1/memory-facts.json`, footprint 10.4-12.2 GB peak, vmmap: 10.4 GB of the 13.8 GB JS heap region SWAPPED OUT, 7 MB resident). Governor sat at level 1/2 (6.5 GB vs 6.4 GiB hard bound) for the whole life; 122 reclaims, 11 sheds. It was handed over at 15:46Z (pid 34204 successor) and ended by the supervisor; I did not kill anything.
- CPU split of 73497 (`ps -M`): about 57 of 108 CPU-minutes on the main thread, about 45 % of all CPU in system time (fs pool threads 8 x 3 min sys, main thread 15 min sys): paging plus stat/open/write syscalls, not GC (heap helper threads about 1 min).
- Heap composition at 16:28: 24.8 M cells, 21.2 M strings, 2.7 M Objects, 53 k AsyncFunctionGenerators, 131 k Promises alive, external 1.96 GB, while the index is only 130 k rows / 99-132 MB and the lease cache 147 MB (measured below). So the retained store structures are NOT the 6-9 GB.
- Fresh successor 34204: footprint 1.9 GB (min 4) -> 4.4 GB (min 8), heap 1.5 -> 3.5 GB, level 1 from minute 4, then plateau about 4.3-4.7 GB. Growth is fast at start (index read 130 k rows, `judge` phase +1.0 GB heap in 50 s; old process: +0.1 GB in 4 s), plateaus, and over 100 min the old process reached 11 GB.
- Load is bursty demand, not a loop: 300-3000 req/s from 15 hosts (271 sockets from this host itself); writes are mostly lease releases (89/s of 253 lease lines/s), creations about 10/s. Writes wait up to 438 s, 3667 x 507, 2098 `locked` guard attempts in 48 min: the CAS (cap 60 GiB, 6 GB/h ac churn, retention funds 5 h of 48 h) is permanently at its cap and collection (`collect-store` 1 GB / 40 %, `repo cache gc --idle` 50 %) runs for 25+ min holding gc.lock.
- Stale: `.retention/status.json`, `ledger.json`, `sweeps.jsonl`, `evictions.jsonl` unchanged since 15:07-15:20 in the old process (maintenance cycle stopped completing).

## Hypotheses tested
- Per-request JS leak on cas GET/PUT/exists/HEAD, ac GET (harness `cache-sidecar-growth-harness.ts`, 5 k requests each, real host store): heap flat (20 MB after GC), so no leak there. Not covered: signed fleet requests, provenance, claims, sealed, retention/judge/pins maintenance.
- Workspace-file hashing in `judge` (`openTreeDigestsV1`): only 4308 of 21238 files rehash, peak +32 MB. Ruled out as the +1 GB.
- Lease state (`readCasTransientsV1`): retained 147 MB, but a full rebuild (done after every shed or when a compacted segment is rewritten/removed) costs about 1.9 s CPU, +200-300 MB heap and +100 MB RSS each, and an unchanged re-read about 0.6 s CPU. Real but modest (11 sheds). Candidate follow-up, not changed.

## Unproven
- What holds the 6 GB heap. Most likely a mix of in-flight handlers stuck behind the capped CAS (53 k pending async functions, 1.96 GB external bodies) plus uncollected garbage that is paged out (swap thrash makes CPU look like 100 %). Needs a heap snapshot or `SEMIO_STALL_PROFILE=1` on a live sidecar; I could not set env on the supervised process and `bun` dies on SIGUSR1, so none was taken.
- Whether the sidecar contributes to fseventsd load: unknown.
- Probable trigger: disk 96 % full, CAS cap/retention mismatch; relieving disk would help more than any sidecar change.

## Process notes
- Scratch clone and digest copy deleted at the coordinator's request; the live cache was only read. Harness and probes kept: `cache-sidecar-growth-harness.ts` (ticket), probes in scratchpad.
- No install needed (no code changed).
