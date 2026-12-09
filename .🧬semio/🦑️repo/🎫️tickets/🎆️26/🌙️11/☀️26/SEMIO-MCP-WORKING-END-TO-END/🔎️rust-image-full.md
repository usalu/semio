# Rust build-cache image full (`.cache/b/r/m`, 40 GiB)

## Findings

1. Idle check at 07:28: only `u/l/q5123eb` (release build, pid 33184 `CARGO_TARGET_DIR`) and `u/l/q42e571` (pid 34888) were referenced by live processes; `p9ef458` and `d` had recent writes (d: files modified within 15 min) and were left alone. The lease directory `u/lock/leases` was empty. `b/p`, `published` and `nx/artifacts` were not touched (no safe supported eviction, and enough was freed).
2. Freed by direct removal of idle lanes (no live process, `lane.json` usedMs 16 min to 1 h+ old): `q1e6131` (1.0 GiB), `q27bdb8` (1.0 GiB), `q470cd3`, `qb1f5aa` and tiny `q8f3776`, `q973e55`, `qbd8f24`, `qf3ff80`, `qfcd0c5` (some vanished while I worked: a peer collector removed them). Free went 29 MiB -> 3.7 GiB, then 17 GiB once `p9ef458` shrank (13 -> 9 GiB, peer/builder pruning). Now 12 GiB free (builds refill at about 8 GiB/h).
3. Root causes of "collection freed nothing" (the gc log shows `Native Cargo collection failed with exit code 0` many times and `removeLanes: []` while the image was full):
   - `collectNativeCargoV1` throws when the native `repo cache gc --area=cargo-unit-hashes --bytes` run prints no `bytes=` line (exit 0). `collectGarbageSingleFlightV1`, `reclaimUnitStorageV1` and `collectRustImageV1` (the `repo cache gc` cargo owner) awaited it unguarded, so one failing native stage aborted the run before the lane stage, which holds most of the image; the out-of-space retry swallowed the error and reported 0.
   - The lane plan (`planGcV1`) judged the sum of all shard images (home 40 + sealed 8 + cargo 16 + components 16 GiB, plenty free) and ignored the worst single image need (`imageNeedBytes`, measured but only fed to the native stage). A 100% full home image never planned a lane.
   - Latent type bug: `write:options.report` passed the report object where a line function is expected (would throw `write is not a function` once a report is given).
4. Not changed (Rust, not compiled here per "no heavy builds"): `hooks/🦀️.rs::free_bytes` judges the host partition free bytes, not the image's own free bytes, for the finite gates (`approach`, `reclaim_lanes`, `evict_idle_for_space`). The ENOSPC retry uses gate `u64::MAX`, so it is not affected, but `approach` never fires while the image is full and the host has room. Needs min(host, image) with its own image gate; follow-up.

## Fix

- `🦀️native/🟦️.ts`: new `collectNativeCargoOrZeroV1` (failure frees 0, names why, continues; cancellation rethrown).
- `🧹️gc/🟦️.ts`: native stages use it; `write:options.report?.write`; the lane plan demand is `max(demand, start.imageNeedBytes)`.
- `♻️auto-reclaim/🟦️.ts` (`repo cache gc` cargo owner): uses the tolerant native stage, so `--reclaim` always reaches `collectIdleLanesV1` (oldest first, never live, held or compiler-active lanes).

## Tests

`unit-cache/🧹️gc/🧪️tests/🖼️image-need/🟦️.ts` + `🔣️.json` (language-agnostic vectors, independent Python oracle, real lane dirs): image need removes idle lanes oldest first and keeps live and restart-held lanes; zero need removes nothing; larger of demand and image need counts; a failing native stage frees 0, reports, and a cancellation still propagates. Run: `repo test-file -- <path>`: 3 pass. Existing `🧹️gc/🧪️tests/🟦️.ts` (15) and `🧵️host-relief` (9) still pass.

## Verification

`repo cache gc --dry-run --reclaim=4GiB` now: free 12 GiB, 4 lanes all in use by running compilers (`pd5a240`, `pef3ae`, `q5123eb`, plus one), so it plans 0 lane removals because none is idle; an earlier dry run with 30 GiB demand planned the idle lane `q42e571` (728 MiB) and 438 incremental sessions (4.5 GiB). A real removal plan on idle lanes is shown only by the new tests, as no idle lane existed at verification time.

## Rust gate verification (2026-12-09 09:50)

- `repo test-rust semio-framework-repo-cli::repo_cli::cargo_request::session::hooks::the_gates_judge_the_lower_of_the_host_and_the_short_image` → **1 passed, 0 failed**.
- `repo test-rust` matches the full module path exactly; the hooks module lives in `semio-framework-repo-cli` under `repo_cli::cargo_request::session::hooks` (not `semio-framework-repo-command-build`).
- Two earlier tries failed on a peer's half-landed `semio-framework-repo-dashboard-terminal-keys` crate; retried after it landed.
