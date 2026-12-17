# RCU round 2: why offload is 0 (16 Dec 15:30)

## Cause
- Reboot at about 14:27 CET detached all fixed cache images (`.cache/b/*/fixed.dmg`, mount list empty).
- The launcher runtime lives in `.cache/b/t/m` (an image), so every `repo boot.mjs` start died with "Repository bootstrap failed ... os error 2" (shim.txt, every 64 s, about 50 min).
- Replica daemon never ran, so its sidecars (scheduler 8980/8981, cache 6094, graph, spool) were down: fleet reader "Connection refused", 0 offloads.
- boot.sh `attach_images` never logged an attach. Hypothesis (unproven): /bin/sh started by launchd has no Documents access, so `cd $worktree` and the `fixed.dmg` glob fail and it returns early; the launcher holding the consent needs the runtime inside the detached image (circular).

## Done
- Ran the product opener `shared-worktree/fixed-images/.mjs` with the cached bun: "Attached d, g, l, n, o, p, r, t".
- boot.sh started `repo replica run`; 8980/8981 answer, gRPC capabilities true, execution true. Cache role (6094) not yet answering at 15:22; workers registered at scheduler: 0.

## Remaining blockers for offload (not fixable in this round)
- 0 ready workers: 8 working (repo-mcp/workspace stage, rebuilding), 6 offline, 5 silent, memory danger m10/m12. m04 `relinkDependencyOwnerLinksV1 is not a function`, m17 install exit 75, m13 disk-warden-hard (12.5 GB free, 11.7 GB committed to sparse images).
- Offload reason counters are lifetime totals (local-slot 52k, cheap 37k are normal declines, not blockers).
- Worker disk: product gc runs (m03 freed 1.66 GB at 15:20, m11 7.9 GB earlier, m01 and most others 0 B). Space is held by sparse lane images (m03 55 GiB, m07 176 GiB, m12 61 GiB, m14 73 GiB, m16 87 GiB), which gc does not shrink; m03 stays at 9 GiB free.

## Proposals (code, after FLIGHT 89 LANDED)
1. Launcher: fall back to the cached runtime (`~/Library/Caches/semio/runtimes/bun/*/bun`) when the image runtime is missing, or boot.sh runs the opener first through a consented path; test: reboot simulation with detached images.
2. boot.sh: log why attach_images returned early (inside empty / no fixed.dmg seen).
3. Worker gc: reclaim idle lane images (sparse compaction) when free < reserve.

## Round 2b (implemented, test-first)
1. rcu-reboot: launchd `/bin/sh` is denied listing and `hdiutil attach` inside Documents ("Operation not permitted", probed with launchd jobs 15:3x), while the cached bun child may list and attach. `attach_images` in `shared-worktree/🔁️replica/🥾️entry/🐚️.sh` therefore no longer trusts the shell's listing: a stat-able but unlistable `.cache/b` counts as detached, the opener runs, and the shim logs (en/de) the blind listing, a missing opener and "no runtime could attach". Test `🧪️tests/🍎️launcher-first/🟦️.ts` 7 pass (new blind-listing case uses chmod 000 as the fake of the denial; real denial probe is the independent oracle). Installed atomically into this host's `entry/boot.sh`; workers get it with their next entry install. A launcher fallback to the cached runtime stays a Rust item after LANDED.
2. rcu-lane-images: `fleet-collect/🖼️cache-images`: when the plain `cache gc` leaves the volume below its reserve, the class now also runs `cache gc --idle` (idle compaction, takes each image's exclusive lease with one non-waiting try, so held images stay untouched); failure is a kept item `idle-compaction-failed`, schema `idleArguments`, texts en/de. Tests 55 pass (cache-images + fleet-collect main).
3. gc --idle proof: waiting for FLIGHT 89 LANDED.
