# 🔄 Restart status, 16 Dec 15:16

## What happened overnight

- **Flight 88 failed** at 19:27, with exit 1 after 66 min. The first error was rustc E0061 in `semio-framework-replica-daemon`: `write_status` takes 6 arguments but was called with 5.
  - The nested build child took its own snapshot at 18:55.
  - In that snapshot, `🩺️report/🦀️.rs` carried CLN's `ChangeMeter`, with 6 parameters, while `🏃️daemon/🦀️.rs` did not.
  - So the report file had come back in after the coordinator reverted it at 18:16, the same echo pattern WRV classified.
  - Lesson: the build child's second capture can see a different tree than the flight's capture.
- **The host rebooted** at about 14:25. All my lane agents are gone.
- **Two installs succeeded later**, generations e5b4… at 20:39 and c592… at 02:12, so `current.json` is c592.
  - The installed binary is still older than the checkout's Cargo contract and tool registry (`stale-binary-contract`).
  - The automatic reinstall at 07:49 failed with exit 1.
- **The archivist committed** HEAD `53df9fd` at 21:11 on 15 Dec.
  - The live tree now has `ChangeMeter` in both daemon files, consistent with each other.

## Fleet at 15:16

- **Workers:**
  - 0 ready.
  - 8 working, mostly in the `repo-mcp` or `workspace` stage, rebuilding after the landings.
  - 6 offline: m02, m04, m05, m06, m10 and m19.
  - 5 silent.
- **Memory:** m10 and m12 are at memory level danger, with about 15.5 GB of swap each. m17 has 28 GB of swap.
- **Faults:**
  - m04: `relinkDependencyOwnerLinksV1 is not a function`.
  - m13: lane image refused for host-free.
  - m17: install exit 75.
- **Disk:**
  - This host has 90 GiB free, above the 61 GiB reserve.
  - `cache.refused.full` is 0 in the last 5 min, so the store-full deadlock is gone.
  - Workers low on disk: m03 at 9 GiB, plus m08, m12, m14 and m16.
- **Offload:** out is still 0 per hour, with no ready worker. The fleet reader source answers "Connection refused".
- **Load here:** 9 to 20, so the host is calm.

## Plan

1. Land the current tree: a flight with a green gate.
   - Include CLN's priority-scope fix, so the background class applies only to compile children.
   - Proof first: one `repo cargo check` over the daemon and the CLI.
2. Fleet readiness: why 0 ready, plus the m04, m10/m12/m17 and m13 faults.
3. Replica compare-and-swap 89b: the echo and reassert removal.
4. Re-apply the drafts after the landing, each with a cargo check:
   - WRV 89ab
   - MEM flight89-capacity
   - CLN change-rate (the rest)
   - LIV rust-fallback
   - GRF2
   - FWC disk-preference
   - SSH refusal-cause
   - HER in-use
