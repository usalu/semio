# Operator Prompts for Non-Ready Workers (2026-12-20 02:30 CET)

Ready and registered with the scheduler: g1-m03, m10, m11, m14, m15. Ready but still refreshing a stage, so not confirmed yet: g1-m02, m17 (no action needed). Restarted remotely at 02:25: readiness loop on m01 and m05; replica on m12 and m20. Patch `nx@23.2.0.patch` is valid in the tree, so m12 and m20 had stale copies.

## Common prefix (paste first, then the machine line)

```text
You run on semio fleet worker <origin> in /Users/ueli/Documents/semio. Follow CLAUDE.md; never run git commands that modify the tree; use repo tools only. First run `repo fleet hostname apply` (I type the sudo password) so the host name is semio-<origin>. Then run `repo fleet why-not-ready <origin>`, fix the named blocker at its root, and repeat until it says "reports setup ready and is registered with the scheduler". If something needs root, hardware or a decision, stop and tell me exactly what. Task:
```

## Machine lines

| Machine | Task line |
|---|---|
| g1-m01 | Readiness loop was dead 69 h and was restarted remotely. Confirm it runs (`.cache/f/` ready record fresh); if it dies again, find why from its log and fix it. |
| g1-m04 (Linux) | No sign of life for 43 min. Check power and network first. Then: the worktree had a stale `💾️storage/🪶️extent/🟦️.ts` and the store has no linux native binary; let the replica catch up and run the native stage so one is built and published. |
| g1-m05 (Windows) | Readiness loop restarted remotely; mesh reachable again. Make sure the readiness loop and the mesh service start on their own after reboot and logon, then follow why-not-ready. |
| g1-m06 | Stage native fails with "Repository installation unavailable: Closed release source receipt required" (repo:install exit 2). Find what produces the receipt and why it is missing here, repair the managed repo installation. |
| g1-m07, g1-m13 | The scheduler has two registrations for this worker. Find the duplicate remote-execution worker processes or stale registrations of this origin, end the stale one, and verify one registration remains. |
| g1-m08 | Stage native exits 75: "no sealed group covers its kernels (📦️dependencies/🟦️.ts) and the promotion that would build one did not finish". Find why promotion fails here and fix it. |
| g1-m12 | Held by the memory guard; earlier its `nx@23.2.0.patch` copy was corrupt (tree copy sha256 3a6c5374… is valid). Replica restarted remotely. Verify the copy matches, then find what holds memory. |
| g1-m16 | The mesh does not answer and the worker-status service starts but never opens its socket (log empty). Check `~/Library/Logs/semio-fleet-worker-status.log` and `semio-fleet-mesh.log`, find what blocks `/usr/local/bin/repo` at start, fix it, then `repo ./📜️script.ts install` in `👷️worker-status`. |
| g1-m18 | No sign of life for 19 h. Check power, login and network; then follow why-not-ready. |
| g1-m20 | Stage repo-mcp failed: "failed to apply patchfile" (stale patch copy, replica restarted remotely). Verify the patch files match the tree and rerun. |
| g1-m21 | Stage native: "refused native-build.storage.existing-native-image-inactive" for `~/.l/3f08/x/p`. Find why the image is inactive (not mounted), let its ordinary opener remount it, and fix the cause. |
| g1-m22 | New worker in stage dependencies; no action unless it stalls. |

## Needs you

- g1-m09: power on, first setup and enrolment (never set up).
- g1-m19: retired and not in the mesh roster; it shares the host name `Uelis-Mac-mini.fritz.box` with g1-m20. Lifting retirement is your decision.
- Fritz!Box DHCP reservations for fixed IPs.
