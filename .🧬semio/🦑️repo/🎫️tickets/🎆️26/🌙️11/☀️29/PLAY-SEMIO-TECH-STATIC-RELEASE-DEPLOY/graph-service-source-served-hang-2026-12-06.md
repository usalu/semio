# Graph service hang in source.served (2026-12-06)

## Cause
The client never follows the service it started. The service is healthy: pid 2304 answers `host-status` in 19 ms on `h-cae17dac35f1.sock` (implementation 8dce8154b0e2, root = lane, state = `.cache`). It is idle because no client ever connects to it.

- The client (pid 58640, run 56393) is pinned to implementation A = 006eda950dfb, promoted at 08:18 from the live tree. The snapshot of A has `root=/Users/ueli/Documents/semio`.
- The service door (2222) promotes the lane (`source-bf30dda1`) again and comes up as B = 8dce8154b0e2 (`root=/Users/ueli/.l/3f08/s/source-bf30dda1`), so its socket tag is cae17dac35f1. The client waits on the tag of A (1ed924bcaabc). Checked: sha256("semio-repo-host-v2\0"+impl+"\0"+lane+"\0"+state) gives 1ed924bcaabc for A and cae17dac35f1 for B.
- The client is meant to find B through `identify` (`startupHostImplementationV1` -> `verifiedHostSuccessorV1` -> `hostReloadIdentityV1`). `hostReloadIdentityV1` looked up the promoter pointer under `relative(root, <this module>/sealed/entry)`. Inside client A the module lives under the live root, while `root` is the lane, so the key came out as `../../../Documents/semio/...`. No pointer exists under that key, so the result was `blocked: no sealed snapshot is published` and the client stayed on A forever. No "code on this machine changed" notice was ever printed (0 matches in the client log).
- Reproduced without a build: `🗑️generated/follow-probe.mjs` with root = lane (module in the lane) returns B; with root = live root (the mirror of the mismatch) returns `blocked`. `status-probe.mjs` shows the service answers.
- The same thing hit the earlier instance (pid 61264, 16:21Z), which was cancelled after 28 min. The 07:45 attempt worked because no edit had moved the tree between the pin and the service start (A == B).
- `startCeilingMilliseconds` is 1 h while the spawned process lives, and heartbeat lines kept the log-silence timer from ever firing, so nothing bounded the wait.

## Fix
- `🧭️invocation/🔄️reload/🟦️.ts`: new `hostSealedEntryKeyV1()` gives the sealed entry key relative to the checkout that owns the module (`repositoryCommandKernelKeyV1`, the same key the trampoline publishes under), independent of the asking root. `hostReloadIdentityV1` uses it instead of the root-relative path.
- `🏡️resident/🚪️client/🛰️plan/🟨️.mjs`: new `createStartProgressV1(path,from)` (reads only appended bytes; heartbeats `still working`, `still running` and unchanged script stages and an unchanged phase mark are no progress; any other line or a new phase is). `connectHostV1` ends the wait with `HostUnavailableErrorV1("timeout")`, `startup.mode = "phase-stall"`, `startup.phase`, after `startStallMilliseconds` (new `HostPolicy` value, 600000) without progress while the process lives. The message names the phase, the pid and the candidate logs, in en and de.
- `🏡️resident/🧬️schema/🔣️.json`, `🚪️client/🛰️plan/🧬️schema/🔣️.json` (`stall` texts, `phase-stall` timeout case), `🟨️.d.mts`.

## Tests (targeted bun files, run from `🏡️resident/🧪️tests`)
- `🧭️start-identity/🟦️.ts`: 7 pass (new: phase-stall names the phase in en/de while a reporting service is left alone; progress watch; the schema case `phase-stall` joins the language-agnostic TimeoutCases loop).
- `🔄️reload/🟦️.ts`: new test passes (key equals an independent python `relpath`, pointer found under it from any root). 2 tests of that file fail for a reason outside this change: `validatorV1("ServiceStatus")` reports `unexpected sliceWorkers` (service status gained `sliceWorkers`, schema not).
- `🌱️boot-phase`, `🛡️consent-service`, `🤝️handover`: all pass.

## Action for the running release
The running client carries the faulty code (frozen in its pin), so the service cannot be fixed under it. Kill the client chain 56393 (parent; 56908, 58617, 58640 are its children) and the service 2222 (2281, 2304 follow; the service otherwise lingers 1800 s idle), then start the release again. The new run pins the fixed tool code.
