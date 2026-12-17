# Graph slice "reading the owners (round 1)" stuck, 2026-12-15

Evidence (read-only; no code changed, nothing promoted, nothing killed)
- Worker: pid 80072 (`--semio-role=slice-worker`, parent graph service 68119, started 15:10), ~100% CPU on ONE thread, RSS oscillating 1.3-2.7 GB, heap 10.5M objects (4.8M strings). Its only child 80369 is the idle reaper script.
- `sample 80072 10`: `.cache`-side file `🗑️generated/graph-slow/sample80072.txt`: main thread is JS-bound (interpreter/JIT, GC, memcmp) with openat/stat/getdirentries; other threads idle. No native cargo/rustc child of it exists.
- Live report `.cache/f/slice-memory.json` and `.cache/f/slice-log/001797343856610-80072.log`: owners 852 of 859 done (842 present, 0 fetched from the fleet, 10 inferred, 7 wanted from the fleet). Remaining: `workspace` (root:language:cargo, running 4830 s, rows stuck at 5844 since ~2535 s, "parked ... one thread: closure walks and hashing hold it") and `@semio-tech/os-plugin-native-transpile-rs` (1205 s, 61 -> 380 rows), plus `@semio-tech/os-plugin-describe-rs` waiting 1209 s for headroom (needs 1589 MB).
- Memory governor: "waiting for memory headroom (3408 of ~2890 MB reserved, 2 projects running)"; headroom was negative from the start (-13 MB), slice released memory 20 times (2.7 GB freed, 21 s paused). Host: 3.6k free pages, swap 2.0 of 3.0 GB used.
- Fleet offload refused: owner pool wave b9af4d197986, `capacity` 507 transient: partition 36.6 GiB free vs hard reserve 61.4 GiB, cache-host store at its 7.34 GiB cap. So the 16 owners could not be farmed out, and the 7 "wanted from the fleet" never arrive.
- Not lock contention with `repo-mcp:install`: the worker holds no cargo child, no waiting on a lease; it is CPU/memory bound.

Root cause
Memory starvation plus single-threaded in-process inference of the huge cargo `workspace` owner: two running owners reserve 3408 MB > the 2890 MB budget, so nothing else starts and no child can take the work ("inferring here when no child can"); the fleet farm is refused by the disk reserve. The workspace owner churns (closure walks and hashing, heap churn, GC and swap) at ~1 row per many minutes.

Recommendation
- Not cleanly fixable in code now (resource policy plus design: the cargo workspace owner should not be inferred in-process under a negative headroom; the governor should hold one owner instead of parking two oversize ones). Needs a ticket of its own.
- Operationally: free memory (stop the concurrent `repo-mcp:install` / other bun builds) or free disk below the 61.4 GiB reserve so the farm accepts the owners, then rerun. The run will not finish by itself in reasonable time.
- Component build check: `pgrep -fl "semio-hub-.*-component"` finds no component build, only the stuck `repo run` (pid 70730) is the waiting run.
