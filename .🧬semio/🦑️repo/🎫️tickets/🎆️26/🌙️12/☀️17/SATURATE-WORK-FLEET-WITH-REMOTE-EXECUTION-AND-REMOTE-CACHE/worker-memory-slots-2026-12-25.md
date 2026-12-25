# Memory on 16 GB workers, 25 December (lane slots)

Footprint in MB from `memory-census.test.ts` (resident in brackets). `m15` at about 04:00 to 04:15, `m21` at 00:39. `m16`: census refused for memory, not run.

| | g1-m21 | g1-m15 |
| --- | --- | --- |
| replica daemon | 2264 (950) | 2659 (1092) |
| sidecars, service host, warden | part of bun below | 1481 (402) |
| other bun jobs and readiness | 5232 (1338), sidecars included | 1002 (360) |
| cargo and rustc | 541 (464) | 1551 (557) |
| Claude app (user) | 1090 (681) | 3116 (2000) |
| Firefox (user) | not listed separately | 705 (584) |
| system and other apps | 3843 (3187) | 3477 (2681) |

`m15` had 2291 MB of 3072 MB swap in use.

## Reading

**Largest part that is ours: the replica daemon plus sidecars.**

- Ours and not doing a job: daemon plus sidecars, 4.1 GB footprint on `m15`, of which 1.5 GB resident. It is larger than the admission floor margin (819 MB), but giving it back needs a change or a restart in other lanes (native, recovery).
- Returnable without a new binary or ending a process: the floor margin (`admission-floor`, in TypeScript landing batch 4).
- Store record of `m15` at 03:57: one `command` booking of 3600 MB, 1 minute old. Whether it was used is not known.
