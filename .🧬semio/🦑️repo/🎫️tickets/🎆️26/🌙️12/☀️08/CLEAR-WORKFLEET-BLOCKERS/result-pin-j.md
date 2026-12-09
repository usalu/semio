# Result pin-j (wave 1208a)

Both blockers were misdiagnosed from the log wording. Neither is caused by the message that looked like the failure.

## 1. g1-m08 stage repo-mcp ("lane pin missing or invalid")

- `Cloning N source snapshot entries into lane repo-K: lane pin missing or invalid.` is the informational clone reason `pin-invalid` (`📸️snapshot/⏩️advance/🟦️.ts` `refreshLaneV1`: no readable `<lane>.lane.json`, so the lane is cloned whole and pinned afterwards). It is printed on every first use of a lane, after a prune, or after an interrupted clone. The clone itself succeeded in every log (184861 files, 83 s / 109 s). Nothing fails there, so no pin repair is needed: the code already re-establishes the pin automatically.
- Lanes `repo-2`, `repo-3` are the pool lanes taken because `repo` is leased by other live commands (`snapshotTakeLaneV1`). Each cold lane costs one full clone of 80-110 s; that is cost, not failure.
- What actually fails the stage (exit 1, 27 attempts):
  1. Source churn on the replicated tree: `Rust source ...🏭️generated-sources/🦀️.rs: module consumers has no single matching file` (`repository:command failed with exit code 1`, 12:49 CET). The directory `🔎️consumers/🦀️.rs` was created at 12:51, two minutes after the failure, so a peer was mid-edit. Self-heals on retry.
  2. Memory admission starvation: the retry in `ready-log-repo-mcp.txt` waits 400+ s at `door.capacity` (need 2048 MB, spare negative because 2 other commands reserve 3072 MB each, "not yet resident"). That is host capacity on a 16 GB machine, not a pin or clone fault.
- Other origins: only g1-m15 shows the same line (informational, same cause). No other origin has a pin defect.
- Change made (diagnosability only): the reason text no longer reads like an error. `📸️snapshot/📖️texts/🔣️.json` (`capture.clone.reason.pin-invalid`, en/de), `⏱️heartbeat/🧪️tests/clone-reasons.json`, `⏩️advance/🧪️tests/🟦️.ts` (line 416 expectation) updated consistently. Not run (fleet load); the change is text-only and the three places are kept in sync.

## 2. g1-m04 stage native (Linux, /home/deck)

- The pacman message is non-fatal: `📁️bootstrap/🐚️.sh` line 759 logs and continues (`|| log ...`). rustup and the native repository command both pass right after it in the log.
- What ends the stage: the host memory warden. `ready-log-native-failed.txt` ends with `Ended by the host warden ... cancelled the stage (danger, 211 MB)`; `ready-timings.json` shows native attempts 1-7 all `interrupted` with SIGTERM (969, 436, 396, 287, 254, 300, 16 s); dependencies and repo-mcp already passed (`ok`). `memory.json`: host 15.8 GB, swap 8947 MB used and 0 MB free, `swapVolumeFreeMegabytes` null (swap cannot grow), OS pressure critical at times, 2.1-2.4 GB available, trigger `swap-ceiling`; `systemd --user` holds 3.6 GB in 115 processes and 403 foreign processes 5.1 GB, plus 12 bun-eval subjects 3.5 GB.
- The stage is the warden's last resort victim (`dearer`: `lastResort` goes last) and is only cancelled once smaller/ungranted work was already dealt with; the warden then holds the stage (`memory-low`, waiting) and retries. This is correct protective behaviour on a swap-full host, not a bootstrap defect. No code change: loosening the swap-free/swap-ceiling lines or making the stage immune would risk host thrash for the fleet; the lever is host-side (free the stale 8.9 GB swap and the 3.6 GB user-session processes on g1-m04, then the stage runs to completion).
- No change to the bootstrap: missing system packages are already non-fatal and the rootless path (pinned Zig provisioning) already exists.

## Verification
- Evidence read: `ready.json`, `ready-log-*`, `ready-timings.json`, `memory.json` of g1-m04 and g1-m08; code in `📸️snapshot/⏩️advance`, `📸️snapshot/🟦️.ts`, `🛡️warden/🟦️.ts`, `🥾️bootstrap/🐚️.sh`.
- No tests run for the text-only change.
