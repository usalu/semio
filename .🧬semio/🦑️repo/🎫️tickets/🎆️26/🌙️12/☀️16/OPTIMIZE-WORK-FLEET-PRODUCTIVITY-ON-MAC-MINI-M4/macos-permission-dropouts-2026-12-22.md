# macOS permission drop-outs of the workers: root cause and design (22 Dec 2026)

Workers dropped out for hours because processes blocked in a file call below `~/Documents` (or on the store volume) until somebody answered the macOS dialog, and our own boot program then killed and restarted what was waiting. Evidence is read-only: the hub's own logs and the closed gate verbs `status`, `log`, `listing`, `read`. No worker was restarted, no permission was changed.

Times: `Z` is UTC, others are local (UTC+1).

## Short answer

- **Proven:** on the hub, starts blocked under `/bin/sh` and stopped blocking when `SemioFleetHost.app` became the responsible process. Since then the `repo` binary was replaced once and the service restarted three times without a hang.
- **Proven:** on m16, m17 and m21 our own watchdog killed the boot program after 5 minutes of waiting (`stall.json` 300 540, 300 491 and 300 513 ms). An order that was 25 minutes old then stopped m16 right after it had recovered.
- **Likely, not proven:** the replacement of the `repo` binary is the change that makes macOS ask again.
- **Unknown:** what makes a process that is *already running* ask.

## Who needs access

| Program | Signature on the hub | Changes in normal operation |
| --- | --- | --- |
| `/bin/sh` running `boot.sh` | Apple platform binary | no |
| `~/.local/bin/repo` and its generations | `tech.semio.repo`, leaf `e38e2bd3…` | yes, with every install |
| launcher `~/.local/share/semio/launcher/bin/repo` | the same | yes, when replaced |
| cached `bun` | Developer ID `7FRXF46ZSN` | yes, with a runtime update (new path per digest) |
| native replica daemon | certificate of the machine that built it (`04ebe90c…`) | yes, with every promotion |
| `SemioFleetHost.app` | `tech.semio.fleet.host`, leaf `e38e2bd3…` | rarely |

macOS judges the *responsible process*, not the program that opens the file. On the hub (17:08) the native daemon, its sidecars, repo-watch and tool runs all have `SemioFleetHost` as responsible process, through `/bin/sh`. The native works there although another machine signed it. So a promotion of the native does not matter below the host.

There are **two** permissions: Documents (the worktree) and Network Volumes (the store on `/Volumes/semio-store`). m17 had the first and still waited for the second.

## Proven

1. **Before and after on the hub.** The agents were switched to the host on 21 Dec 19:40. Before: 127 lines "service shell cannot list the cache images folder" and start hangs like those of the workers, the last one 21 Dec 12:17:45Z. Since the first start under the host (18:41:24Z): none, despite a `repo` install on 22 Dec 08:12 and restarts at 05:33:58Z, 14:38Z and 15:24Z.
2. **The shell alone is refused at once.** `tccd` logs "Platform binary prompting is 'Deny'" for it, so the question goes to whatever program starts next.
3. **m16.** Order `1797946722` of `heal-g1-m03` was given 13:38:42Z and executed 14:04:00.486Z, 25 minutes later and about a minute after the recovery. Then the start looped: image opener 180 s, `repo` and cached `bun`, `boot.mjs` and `boot.prev.mjs`, 90 s each.
4. **m17.** Started 14:55:53Z, ended 15:13:44Z with "native daemon was not ready after 900 s". The script daemon reported `/Volumes/semio-store … waiting-for-consent` at 15:13:55Z and 15:17:29Z. Handover to the native 15:27:21Z, exit 137 at 15:31:33Z, start hangs again from 15:31:58Z.
5. **Two programs could ask.** The image opener used launcher, cached `bun`, `bun`; the boot program used launcher, `repo`, cached `bun`, `bun`.
6. **Sidecars, a correction of the brief.** The Rust daemon compared the hash of the entry file with a record that contains the hash of the whole import closure. None of the seven records on the hub equals the entry-only hash; three equal the closure hash, the four build children run older code. So the native daemon did not adopt old code: it could never adopt a sidecar and ended every living one at each restart.

## Likely, with the evidence for it

- **A replaced `repo` binary makes the next start ask.** Hub: generation `41db3ec7` installed 21 Dec 05:32:21Z, the next start at 05:33:50Z hung until 12:17:37Z. The launcher was replaced 17 Dec 15:23 and the next start, at 22:40:03Z, hung. Against a simple rule: the coordinator counted six clean installs. A stored permission contains a signature requirement, so one given to a binary with *another* signature (ad hoc, other certificate) would be lost at the first replacement and kept at later ones. The signature of the previous `repo` is not known.
- **The replica agents of the workers still run under `/bin/sh`.** Their logs contain the "cannot list" lines that ended on the hub with the host. launchd keeps the loaded definition; a rewritten plist takes effect at the next login or reload. Only the gate verb `service` would show it, and it was not among the verbs I was allowed to use.

## Unknown

- What makes a running process ask. Candidate: its responsible process ends and it is judged by its own identity from then on.
- Whether several blocked processes of one identity share one dialog.
- Whether the m17 native hung in opening the store after the handover.
- The stored permissions themselves; the permission database was not read. The permission logs of 21 Dec are no longer kept.

## Experiment for the open questions (planned, not run)

On a spare Mac or a fresh macOS virtual machine with somebody at the screen, never on a worker:

1. Two small programs A and B with the same identifier and the same self-signed certificate, and C with another certificate. A LaunchAgent starts A, which lists `~/Documents`. Allow it. Replace A by B: is there a question? Replace B by C, then C by A.
2. The same with ad-hoc signed A first, then B and C.
3. A host app starts a child that lists the folder every second. End the host, keep the child: does the child block, and who is named in the dialog?
4. Start two blocked children of one identity: one dialog or two? Does one Allow release both?
5. Repeat 1 and 3 with a folder on a network volume.

Record the `tccd` log of each step. Results 1 and 2 decide the "likely" part, 3 the running processes.

## Design: one identity holds the permission

1. **Every agent that touches the worktree or the store starts through `SemioFleetHost.app`** and everything else is its child. Updates of `repo`, `bun`, launcher and native then no longer change who asks. The hub shows that this works.
2. **The host stays stable:** same path, same identifier, same certificate per machine. It is replaced only when its own source changes, because a new host may ask again.
3. **Two permissions are requested for the host:** Documents and Network Volumes. The host-probe set of fleet-blockers does this with its probe agent, reports it per machine and switches an agent to the host only when both answers are good.
4. **One reload of the agent definition per worker is needed.** A warm restart does not pick up the rewritten plist. This is the step in which a dialog can appear, so it belongs in a time when somebody can answer it.
5. **Not covered on the hub today:** worker-status and the mesh run outside the host. If they read the worktree or the store, they need the same treatment.
6. **Optional step for an administrator:** a Privacy Preferences Policy Control profile that allows `SystemPolicyDocumentsFolder` and `SystemPolicyNetworkVolumes` for `tech.semio.fleet.host` with its signature requirement. macOS accepts such a profile only through device management (MDM). The requirement contains the certificate, so either each Mac needs its own entry or all hosts need one shared Developer ID. This is a decision for the user; nothing of it was prepared.

## What the boot program does now (package 3)

- A stalled boot program, a daemon that is not ready, silent or blocked: before it is ended, a separate process lists the protected folders. Only if that listing gets no answer does the boot program wait, for at most one hour, with the state `consent-pending` naming program and folder in English and German. Otherwise it acts as before.
- The shell keeps the blocked program alive, so Allow continues the same process.
- The image opener uses the same runtime as the start and reports the wait after 30 seconds.
- Orders older than ten minutes are refused as `expired`.
- A directed restart restarts the daemon inside the running boot stage, without a new shell.

This does not prevent the question. Only the host does.

## Limits of the evidence

- The real macOS dialog was not triggered in any test. Hanging stand-ins (a named pipe, a process that does not answer) represent it.
- The probe assumes that a new process of the same responsible process blocks in the same way as the waiting one.
- If the network volume itself hangs, without any permission question, the probe looks the same and the boot program also waits up to one hour. The message therefore names the volume, both possible causes and the last successful access.

## Rollout and test findings (22 Dec, evening)

- **A new boot version reaches only released machines.** `🥾️entry/🚦️release/🔣️.json` lists the machines per version; every other machine keeps its boot program and does not restart. Played through with the real version 57 programs of live and of install A as the installed ones.
- **The two failing "real module" tests** sealed a small test worktree, and the sidecar imports now reach files outside it. Fixed in package 3.
- **Side effect on the hub, caused by my test run.** After the seal worked, the test daemon started the real mesh sidecar, which wrote to the hub's gate folder at 20:13:15.
  - Measured: no worker call reached the hub's gate from 20:13:06 to 20:13:48 (normally 38 to 56 a minute). The hub's own sidecar wrote the key files again at 20:13:29.
  - Measured: the status service published a machine `w1` that does not exist into the store at 20:13:28. It had no head and no attestation, so the fleet verdict did not count it. Removed at 20:22, copy in `~/.local/share/semio/consent-boot/hub-trace-2026-12-22/`.
  - Two test sidecars ran until 20:21 and were ended.
  - Assumed: the gap comes from replaced keys. The replaced content was not seen.
  - The gate's companion files were rewritten at 20:13:15 and match install A, like the gate program installed there since 10:08. Their content before that is unknown.
  - The entry tests are now isolated from the machine; two runs left gate folder, LaunchAgents and store unchanged.

Test results, order, risks and rollback: `~/.local/share/semio/consent-boot/package/README.md`.
