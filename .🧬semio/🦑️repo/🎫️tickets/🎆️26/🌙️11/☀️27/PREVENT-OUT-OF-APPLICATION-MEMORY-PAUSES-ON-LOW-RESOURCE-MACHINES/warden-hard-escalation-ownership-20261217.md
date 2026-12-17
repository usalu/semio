# Warden Hard Escalation and Collector Ownership, 2026-12-17

## Static finding

`disk-watermark/🎛️controller/🟦️.ts` constructs the `running` member in `memory()` without `scope`. The current `DiskWatermarkMemoryV1` in `disk-watermark/🟦️.ts` requires `scope`, and `decideDiskWatermarkV1` avoids escalating an already running hard host reclaim only when `running.scope === "host" && running.level === "hard"`. At runtime this omission defeats that guard. On byte pressure, the hard job may be escalated after `escalateStallMilliseconds` (or earlier if its planned reclaim cannot reach the hard mark); for inode-driven pressure it can be escalated immediately. An `escalated` last outcome has no cooldown in `diskWatermarkCoolUntilV1`. This source defect is consistent with repeated hard-to-hard escalation at the configured stall interval, but the currently running daemon's source cut and the precise cause of each logged cycle are not established by this static reading.

The narrow source correction is to put `scope:"host"` in the controller's projected running memory, preserving the existing decision and escalation of soft to hard. Verify the controller, not merely the pure decision function, with a held fake run: a hard job remains held across the stall deadline and on inode pressure; a soft job still escalates under existing conditions. Check the current files immediately before any edit because the worktree is live. This is a separate defect from collector capacity accounting and process termination.

## Ownership and cancellation

`disk-watermark/🔌️real/🟦️.ts` launches the public dispatcher with `spawn(..., signal:request.signal)`, records the immediate child PID in the lease and reports output as progress. The adapter rejects on child `error` and resolves on `close`; it does not explicitly wait for `close` after an abort error or establish ownership over a later descendant. The controller releases the host lease when `ports.run` settles. It is therefore not safe to infer that a rejected launcher has no surviving descendant, or to signal a process solely because its arguments or start time match. A real descendant may outlive its direct parent if a launcher fails to propagate cancellation; this static path does not prove that the observed process is such a descendant or identify how it was orphaned.

The remote-execution sidecar's `🌐️remote-execution/🛰️sidecar/🗄️cache/🟦️.ts` independently calls `execFile(repo, ["cache", "gc", "--reclaim=…"], {signal:context.signal, ...})` from `createUnitRetirementScheduleV1`; the scheduler allows one retirement pass in flight and awaits that reclaim. Thus similar commands and overlapping start times can arise independently of the Warden. A reparented PID and a shared process group do not prove the Warden's ancestry; process groups can include unrelated work. Do not terminate by group or process name. Establish a creation-time identity and directed lineage, or explicit cooperative command ownership across launcher replacements, before associating an orphan with the Warden. If such a protocol is added, cancellation must reach the exact owned command, and the host lease must survive until its termination is confirmed; do not broaden signals to a shared sidecar group.

No production edits, process signals, restarts or tests were performed for this investigation.

## Source cut (SHA-256)

- `disk-watermark/🟦️.ts`: `63dee3953c573428eaf43018302799c3803ed1d9d118320b96cb88c5a70c70cc`
- `disk-watermark/🎛️controller/🟦️.ts`: `af3c61e85445c3720969dc7b6c3f78b8d7b6d555f1efd81b38db5a0d563c94fe`
- `disk-watermark/🔌️real/🟦️.ts`: `18b6557598a2e804b30c9fbad026c256c3a70f33cec1d350f30e509121782bf6`
- `🌐️remote-execution/🛰️sidecar/🗄️cache/🟦️.ts`: `3a38420ec105d6672b7c44dcd017c829f3bf4e3c41f91d7160e3462a0366e8e0`
- `⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🗓️schedule/🟦️.ts`: `000b92d85705fd8ffc06ddc864c017bed79f53014c1d59b82c9c4f7ffd14f0b7`

## Correction and validation

After the static investigation, coordination authorized the narrow correction. The controller now supplies `scope:"host"` in its existing running-memory projection; no process lifecycle or cooldown code changed. Language-neutral cases in `🧪️tests/host-running-scope.json` cover stalled hard byte pressure, hard inode pressure and soft-to-hard escalation. The held-run controller test uses an independent SQLite result and checks that no additional run starts during the tick. The focused pinned cached Bun run first failed on hard byte pressure (1 instead of 0 escalations), then passed after the correction: 1 test, 12 assertions. It did not launch a collector or restart a daemon. The running Warden's adoption of this source is not established by the test. A separate PID audit identified the previously discussed 96174 command as an independent `cache gc --idle`; its origin and custody must not be inferred from the coincident time.

Post-change SHA-256: controller `307c023420cd71cf89acd7e005891524a39a0b8b2d3336f5cfd19a91602a2a3c`; test `dbbab224711886a515608860da4bb5e68dc3d30ed87f9e121cf890d0cc56799e`; fixture `33243794f799e7ce4204ba37dd2fcaaaa3c54cc2e4c59fd96393f33d9c4d4ea4`. The source cut above records the prior state.
