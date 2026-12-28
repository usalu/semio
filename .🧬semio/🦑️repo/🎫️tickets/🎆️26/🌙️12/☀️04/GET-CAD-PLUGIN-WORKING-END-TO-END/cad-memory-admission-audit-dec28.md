# Managed memory admission audit — 2026-12-28

## Current process and admission

The 11:10 read-only capacity snapshot had 5,301 MB available of 16,384 MB, a 3,276 MB safety floor, and -982 MB spare. PID 18421 appeared as unadmitted-run, one job, 1,024 MB reserved, 84 MB observed, with a grant age of about 10,438 seconds. The queued 562–642 MB native requests named this service as a holder. Grant age and process age differ.

A process-only query at 11:16 showed PID 18421, PPID 1, elapsed 3d 18h 51m, RSS 228,896 KB; one descendant held 19,744 KB. Its command is the worker-status Bun service: script.ts serve --client …/SemioWorkerStatus.app/Contents/MacOS/SemioWorkerStatus. This is a live launch-agent sidecar, not an absent PID or a dead grant. RSS and the 84 MB ledger observation are point samples, not service-lifetime high-water evidence. PID 42269 was absent from both ps and the capacity ledger; current metadata cannot identify its former command.

## Existing worker-status bounds and safety policy

The worker-status service descriptor at 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🧬️service.json explicitly sets SEMIO_HOST_CAPACITY=off. Its admission description says launchd/systemd service start must not wait behind the capacity gate used by the readiness stage that installs it. It records prior failures where a silent 3 MB startup blocked readiness and an old 3,340 MB process prevented the next stage from receiving 2,048 MB.

The same descriptor bounds the server's own RSS at 768 MB, checked every 30 seconds; above that it drains and exits so launchd KeepAlive or the platform supervisor starts a fresh service and client. The status module implements the periodic resident check. It measures the server process RSS; the worker-status app is a separate child, so this is not a measured whole-tree bound.

The host relaunchable-service policy separately matches this exact worker-status command with an anchored pattern. Its backstop is max(1,024 MB, 6.25% of physical RAM), is 2,048 MB at calm level, applies at guard/danger otherwise, has a ten-minute minimum interval, and sends signals through the process identity guard. The policy history cites a prior ~9.5 GB leak before the 768 MB self-budget existed. The current generic 1,024 MB nominal unadmitted booking is consistent with the host's 1,024 MB backstop; it is not evidence that 84 MB is a safe lifetime reserve.

The capacity schema has idle-service accounting: after its low-observation clock matures, an unadmitted-run service can be charged at max(serviceKeepMegabytes, observed RSS plus configured headroom). repo capacity status printed the nominal 1,024 MB reservation and blocker, but did not expose a per-grant effective charged value in this snapshot. No conclusion that the current hold has or has not decayed below nominal is supported by that output.

## Can this use the existing resident-service registration?

The generic resident-server table at 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🛰️resident-servers/🔣️.json registers dev mcp stdio with a 1,024 MB service reservation. Its matcher uses leading command arguments; residentServiceMegabytesV1 and residentServiceReservationV1 only supply a reservation when a matching row exists and the process is admitted through the root-command capacity path. Worker-status is not a row, its serve dispatch calls serveWorkerStatusV1 directly, and its descriptor explicitly bypasses capacity for startup safety.

Adding a smaller table row alone would not narrow this live process. Removing the bypass or wrapping launch-agent startup in an admission wait would contradict the documented readiness failure unless a new background admission/lifecycle design first proves that the service and its installer remain available while capacity is pending. A safe calibrated reserve also needs whole-tree service lifetime peaks, including the client child; the current snapshot and server-only 768 MB self-budget are not that evidence. No policy or registration change is recommended by this read-only audit.

## Supported recovery

repo capacity --help exposes status and run and states that grants for dead processes are reclaimed automatically. It exposes no force-release, reap, or reset operation. PID 18421 is alive. Worker-status has separate read-only status and mutating drain/stop operations; no drain or stop was run. There is no provably stale live hold to release. PID 42269 already has no current process or grant.

## Commands used

- repo capacity status for the host, queue and grant snapshot.
- repo capacity --help for supported operations and dead-process reclamation behavior.
- repo tools exec --light node calling /bin/ps for selected PIDs, then numeric-only descendant accounting for PID 18421.
- repo tools exec --light python for source and declarative policy inspection.

No process was signalled, no service lifecycle command was run, no environment variables were inspected, and no policy, source, or build state was changed.
