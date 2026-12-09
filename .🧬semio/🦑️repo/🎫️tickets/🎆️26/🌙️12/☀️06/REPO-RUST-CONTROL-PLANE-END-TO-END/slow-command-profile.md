# 🐢️ Slow Command Profile (SEMIO_REPO_PROFILE=1, 2026-12-06)

| command | wall | root cause |
|---|---|---|
| ticket list | 2.0 s cold / 0.01 s warm | native; cold fs walk |
| goal list | 0.02 s | native |
| fleet status | 12.3 s | `tool.fleet` readers each wait on the 5 s NFS store probe (store-gate `probeDeadlineMilliseconds: 5000`), serially; 8/16 sources fail |
| doctor | 22.3 s (7.2 s profiled) | 4 probes ~2.7 s each serially; replica probe ENOENT on `/Volumes/semio-store/v1/origins/g1-m06/...`; ~15 s unaccounted |
| show projects | 11.9 s, rc 1 | 8.7 s `door.capacity` waiting on a running `build:implementation-source`; refusal `neverSealed` (`🕸️graph/🕰️generations/🗣️messages/🟨️.mjs:52`): no sealed generation published |
| claim list | 69.8 s | native `claim::try_run` (`⌨️command/🦀️.rs:302`): ~37 s reading 1,207 claim JSON files sequentially from NFS (`🏷️file-claims/🦀️.rs:149-172`, no deadline); `Run::start` writes a run record even for read-only list |

Root causes: unbounded sequential NFS scans, serial probes, read-only queries writing run records, no sealed graph generation.
