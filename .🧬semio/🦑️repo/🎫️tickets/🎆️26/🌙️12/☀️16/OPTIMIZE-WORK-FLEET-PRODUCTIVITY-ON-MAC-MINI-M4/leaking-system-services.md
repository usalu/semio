# Leaking relaunchable system services: the memory guard frees them

## Problem
g1-m08 (Mac mini M4, 16 GB) was refused by the launcher check `memory-low`: the per-user XPC service `VTDecoderXPCService` held about 27 700 MB (`memory.json`: level `guard`, hold, trigger `pressure`, swap 8.7 GB). launchd starts it again on demand, so ending it loses nothing; the warden only named it under `others`.

## Design (schema-first)
New module `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧹️relaunchable-services/`:

- `🧬️schema/🔣️.json` declares the policy: `platforms` (`darwin` only, every other platform has no port and an empty list), `levels` (`guard`, `danger`), `minimumIntervalMilliseconds` 600000, `graceMilliseconds` 10000, `maximumPerTick` 2, `recentMaximum` 8, `class` `relaunchable-service` and `services`: `VTDecoderXPCService` with the exact `/System/.../VTDecoderXPCService.xpc/Contents/MacOS/VTDecoderXPCService` path (never a name match), threshold = max(4096 MB, 25 percent of the physical memory) (4096 MB on a 16 GB host). The EN/DE notice texts are declared there too.
- `🟦️.ts`: pure `decideRelaunchableServicesV1` (platform, level, same uid, exact executable, known creation time, pid >= 2, threshold, minimum interval, largest first, at most two); `exceedingRelaunchableServicesV1` is the cheap pre-filter so the process table of the guard is read only when a listed process is above its threshold or a SIGTERM awaits its grace; `createRelaunchableServiceWatchV1` keeps state across ticks: SIGTERM, then SIGKILL after the grace for exactly the same process (pid and creation time); observe mode reports once per process and sends nothing; EN+DE lines via `ports.write`; the last 8 outcomes (`SIGTERM`, `SIGKILL`, `observed`, `refused`) go to `memory.json` as `relaunched`.
- Guard integration: no signal is sent directly. The port sends through `sendGuardedSignalV1` with root = target = (pid, creation time from the guard table) and the reason prefix `relaunchable-service ...`, so the guard still refuses another user, the sender and its ancestors, reserved pids, a reused pid, journals each signal in the kill journal and reports every refusal in EN/DE. The guard itself is unchanged (its policy const is mirrored in Rust and covered by its law tests); the class is declared in the new schema and described in its text, and the guard sender scan stays green because the module contains no sender.
- Loop wiring: `HostWardenPortsV1.services` (default `relaunchableServicePortV1(platform)`), `createRelaunchableServiceWatchV1` is ticked once per warden tick with the decided level, the host total and the process table; the state (`HostWardenStateV1.relaunched`, state schema property `relaunched`) and the warden `Sources` list (digest) were extended.
- Not on the list on purpose: `VTEncoderXPCService`, the `...Zonto` variants and other decoders (not observed leaking, ending them is not proven harmless); adding an entry is a schema-only change.

## Files
- created: `🧹️relaunchable-services/🧬️schema/🔣️.json`, `🧹️relaunchable-services/🟦️.ts`, `🧹️relaunchable-services/🧪️tests/{🟦️.test.ts,🐍️.py,🔣️.json}`, `🛡️warden/🧪️tests/🧹️relaunchable-services/🟦️.test.ts`
- edited: `🛡️warden/🔁️loop/🟦️.ts`, `🛡️warden/🟦️.ts` (state type), `🛡️warden/🧬️schema/🔣️.json` (state `relaunched`, `Sources`)

## Tests
- Law test with 18 JSON vectors (g1-m08 case, levels, 16/64 GB thresholds, other uid, name look-alikes, `Zonto`, arguments, creation time 0, pid 1, linux, interval, max two) checked against the independent Python oracle (`python3 -I 🐍️.py`) and the stored `expect` written by it, plus watch tests with the real guard (SIGTERM, SIGKILL after grace, vanished or reused pid, other user, unlisted, calm, small, sender and ancestor refused, interval, observe once, no table read when idle) and a loop test (state validates, EN/DE lines).
- Result: `bun test` of the module test 10 pass, loop test 2 pass, system-daemons test still pass. Regression of the guard tests and the large warden test: see the final message.
