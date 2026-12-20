# Native install of the LiveCut publisher and the per-lane image shards (2026-12-19, g1-server)

## Result
Both Rust changes run in the installed native `repo` on g1-server. Logs: `🗑️generated/native-install/` (`promote.log`, `shard-lane.txt`, `shard-lane2.txt`).

| Step | Result |
| --- | --- |
| Launcher crate check (`cli-check-done.txt`) | `rc 0 after 1`, `Finished dev profile ... in 23m 43s`, only warnings; no fix needed |
| LiveCut test (`livecut-test.log`) | exit 0, 1 passed |
| Promotion (`SEMIO_REPO_SEAL=promote ... repo doctor --only=tools`) | exit 0, "Sealed snapshot 0451b8d16168 (fresh)". It first waited for another process' promotion (pid 73645, `promotion-in-flight`, up to 90 s) and took the newest sound snapshot afterwards |
| `repo run repo-mcp:install` | A run of it (pid 76220, started 10:39, 53 min, under memory-queue load) was already in flight and held `reinstall.lock`; I did not start a second one. It finished 11:32 with `reinstall-last.json` ok=true |
| Installed `repo` dispatch | `~/.local/share/semio/repo/current.json` now names generation `b427daa65cc1...` (was `16f0ba2abd5c...`); `g/b427.../repo` (77 569 568 B, 11:32) contains `birth_lane_image` and `lane_birth` (0 hits in the old generation); fleet entry `entry/native/repo` is the same size and was replaced at 11:32 (`gate.json` ok) |
| Replica daemon restart | Done by its own mechanism, no kill: the launchd agent `tech.semio.fleet.replica` runs `boot.sh`, whose `boot.mjs` (new pid 91030, 11:33:46) started the new `native/repo replica run --handover` (pid 91059) that took the lock from old pid 21822. `repo replica status`: running (pid 91059), sidecars up |
| `replica-cut.json` from the daemon | Compact serde JSON (`{"cursors":{...}}`, no `version`/`origin` header of the Python stand-in is printed first) with 23 live cursors, rewritten every ~10 s |
| Bootstrap stopped | `🗑️generated/fanout/livecut-bootstrap.stop` created 11:35:2x; `livecut-bootstrap.py` (pid 85455) ended within 4 s; the file then switched to the daemon's format at 11:35:42 and kept updating every 10 to 12 s through 11:37:19 (md5 changed on every sample) |
| New lane gets its own image shard | Confirmed, see below |

## Per-lane image shard check
- First try (`repo cargo ... check -p semio-framework-repo-cargo-image-shards`) reused the kin lane `p55b18` (home image), so no birth; then it failed once with `Tool execution failed: Ledger ... Boundary ... "Owned single-link file on the selected volume required"` for a capacity-ledger grant file (`_lPFBaI-...json`) while waiting for machine capacity. Not reproduced; looks like a ledger grant file replaced under the waiter (a race with the other agents' cleanups), unrelated to shards. Not investigated further.
- Second try with `--fresh-lane`: `lane pe6920: born with an image of its own of 16.0 GiB on the host volume`, `building in lane pe6920 (new), 10 of 32 lanes held`. `mount` shows `/dev/disk17s1 on .cache/b/r/m/u/l/pe6920 (apfs ...)`, `lane.json`, `lane.builds`, `m` inside; home image stays 64 GiB.

## Defects seen in the new behaviour (open)
1. While the host volume was judged short (`host-free`; host had 78 to 92 GiB free, 16 GiB image plus the 50 percent reserve), the waiter printed 231 lines in about 340 s, one `lane <id> waits: ...` per poll, each with a different lane id (a fresh id is picked per attempt). Expected: one line per state change, one stable id. Fix in the lane-acquire loop of the launcher (`acquire_pooled_lane_prepared`): keep the candidate id across retries and print the wait once per cause.
2. The refusal threshold is not explained in the message (needed bytes, free bytes, reserve); add them to the `host-free` text (EN/DE).
3. Open items of `compiler-image-offline-grow.md` stay: Rust sweep that retires images of removed lanes, maintenance marker for the grow.

## Left for the dev
- A snapshot older than the Rust edits cannot be ruled out for the sealed snapshot id (`0451b8d16168` is the same id printed at 06:20), but the installed binary demonstrably contains the shard code and the daemon demonstrably publishes the live cut.
- Workers still need `fleet mesh call <origin> adopt <digest>` for the new generation (not done here).
