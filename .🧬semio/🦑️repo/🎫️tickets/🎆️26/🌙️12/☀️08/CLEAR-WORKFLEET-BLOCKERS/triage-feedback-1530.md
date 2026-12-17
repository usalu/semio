# 🧭 Triage of the 15:30 feedback wave

## Did our work reach the workers?

Fleet status at 15:30 (`repo fleet status`):

- **Ready workers:** 0 of 19.
- **Working:** 9 workers, all rebuilding the repo binary in stage `repo-mcp` after the flight 87 landing:
  - g1-m03, g1-m08, g1-m11, g1-m12, g1-m13, g1-m14, g1-m15, g1-m17
  - g1-m20, in stage `workspace`
- **Silent or old boot:**
  - g1-m02 and g1-m07 have old faults;
  - g1-m10 has an EACCES fault;
  - g1-m16 has 0.5 GB of disk and 38 GB of swap;
  - g1-m18 has 4 GB of disk and 32 GB of swap;
  - g1-m01 has an ENOENT fault on `fixed.dir`;
  - g1-m04 is silent.
- **Offline:** g1-m05, g1-m06 and g1-m19.
- **Flight 87:** installed on this host, and its code is on the workers. They are still rebuilding, so nobody uses it yet.
- **Flight 88:** in its green run. It carries the fix so that workers no longer rebuild after every landing: a signed binary published by the lander and adopted by the workers.
- **Store full:**
  - The CAS cap in force is 1 GiB, while 12.2 GiB is in use.
  - Free space is 44 GiB, against a 61.4 GiB reserve.
  - `cache.refused.full` is 1.76 M per 24 h, and `cache.remote.refused` is 1.84 M per 24 h.
  - The upload spool pin holds 8.3 GiB, with 5183 units waiting.
- **Offload:** 11,131 out per 24 h. The decline reasons: local-slot 50k, cheap 37k, infrastructure 6.6k, fell back 8k.
- **New finding:** g1-m12's fault says the live tree is not promoted: `ENOENT …/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧹️disk-watermark`, at the 15:06 promotion. The module lives under `🛍️products/…/📚️library/…`, so a path somewhere resolves against the wrong base. This can break the flight 88 capture.

## Blockers by fleet impact, with owners

| # | Blocker, from the feedback | Owner | Status |
|---|---|---|---|
| 1 | The fleet does no work: 0 ready, rebuild after every landing, `worker-checkout-unavailable` | FWC | Signed binary publish and adopt in flight 88 |
| 2 | Store full (507), uploads refused, gc starved by a busy host | RCU | Queued gc admission below the reserve in flight 88; spool pin next |
| 3 | Live-tree promotion fails on the disk-watermark path (g1-m12) | FLY83 | New, must be fixed before the flight 88 capture |
| 4 | Fleet credential refused (HTTP 401, g1-m08) | SSH | New |
| 5 | Stale reverts and lost updates in the replica (180 files), last writer wins | WRV | New: base-hash compare-and-swap writes and a version journal |
| 6 | Idle grants block waiters for hours (dev server 1500 MB, journeys); no holder named; gate and warden disagree | MEM | New: lease and preemption of idle grants, holder named in every wait, one memory model |
| 7 | Unknown target refused only after 29 min; a missing text key crashed the graph service | GRF2 and LIV | New: validate before booking; a schema test that every enum has en/de texts |
| 8 | Collectors deleted live work (deps image, build copies); four disk floors; image born below the policy minimum; `rcgu.o` leak; eviction drops units | HER | New: one in-use registry for all collectors, one disk arbiter, image-size finding |
| 9 | fseventsd at 7–9 GB from the uploader | CLN | Orphan fix done; file-event budget and doctor finding new |
| 10 | `repo test-rust` and `repo test-file` fail for non-workspace crates, which gave false passes | CRT | New |
| 11 | Promotion kills in-flight builds and owned services | DET | New: seal for new runs, drain the old ones, detach services |
| 12 | Fail-fast preflight, `status.json` per run, terminal states | after 1–11 | — |
| 13 | Domain harnesses (browser actor, GIS hydration, wasm stage cache, crate splits) | out of fleet scope | Recorded for the domain tickets |
