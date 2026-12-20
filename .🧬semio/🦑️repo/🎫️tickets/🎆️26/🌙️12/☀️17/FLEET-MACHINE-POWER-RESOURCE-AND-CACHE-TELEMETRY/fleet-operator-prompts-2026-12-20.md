# Operator Prompts for Non-Ready Workers (2026-12-20 04:10 CET)

Ready and registered with the scheduler (8): g1-m02, m03, m07, m10, m11, m13, m14, m17. g1-m15 is refreshing a stage (unconfirmed, no action). g1-m21 (native) and g1-m22 (dependencies) are working; act only if they stall.

New common fault on g1-m08, m12 and m16: "[green] the live tree could not be promoted (status busy) and no green generation of darwin-arm64 could be adopted (incompatible)" (`💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts:151`). A promotion that is busy fails the stage instead of waiting for it.

## Common prefix (paste first, then the machine line)

```text
You run on semio fleet worker <origin> in /Users/ueli/Documents/semio. Follow CLAUDE.md; never run git commands that modify the tree; use repo tools only. First run `repo fleet hostname apply` (I type the sudo password) so the host name is semio-<origin>. Then run `repo fleet why-not-ready <origin>`, fix the named blocker at its root, and repeat until it says "reports setup ready and is registered with the scheduler". If something needs root, hardware or a decision, stop and tell me exactly what. Task:
```

## Machine lines

| Machine | Task line |
|---|---|
| g1-m01 | The readiness loop has not run for 71 h; a remote restart-ready ended the old process but did not start a new loop. Find out why the loop does not start (`.cache/f/` ready logs, the sidecar launcher) and fix it so it starts by itself. |
| g1-m04 (Linux) | No sign of life for 2.5 h. Check power and network first. Then let the replica catch up and run the native stage so a Linux native binary is built and published. |
| g1-m05 (Windows) | The readiness loop has not run for 46 h; a remote restart did not start it. Find why it does not start, fix it, and make sure the loop and the mesh service start on their own after reboot and logon. |
| g1-m06 | The readiness loop fails repeatedly (loop-failed, status 1, 34 tries); the last stage native ran out of memory grant (0 MB grant beside the driver). Find the error that ends the loop and fix it. |
| g1-m08, g1-m12, g1-m16 | Stage fails with "[green] the live tree could not be promoted (status busy) and no green generation of darwin-arm64 could be adopted (incompatible)". Find who holds the promotion (busy), why it never finishes, and why no green generation fits; fix it so a busy promotion is waited for instead of failing the stage. g1-m16 also: the worker-status service started without opening its socket; rerun `repo ./📜️script.ts install` in `👷️worker-status` once the loop passes. |
| g1-m18 | Stage native ends with exit 143 (killed) and its status service has been silent for 28 h. Find what kills the stage (memory guard, timeout) and fix the cause. |
| g1-m20 | The readiness loop fails repeatedly (loop-failed); earlier its patch copies were stale. Verify the patch files under `⚡️caching/🩹️patches` match the tree, then find the error that ends the loop. |

## Needs you

- g1-m09: power on, first setup and enrolment (never set up).
- g1-m19: retired and not in the mesh roster; it shares the host name `Uelis-Mac-mini.fritz.box` with g1-m20. Lifting retirement is your decision.
- Fritz!Box DHCP reservations for fixed IPs.
