# Fleet observation refused `fleet run cargo check` (blockers g1-m01-18, g1-m01-20)

Run `20261223T200210175Z-39149-dr5n1u`: "Fleet observation exceeded 8000 ms waiting for readiness reader, replica divergence report".

## Cause
The fleet store `/Volumes/semio-store` is an NFS mount that is very slow at the moment (load 15 to 21 on this Mac).

| Measured (read-only, this machine) | Time |
| --- | --- |
| one file operation on the store | mean 1 to 2 s, maximum 8.4 s |
| divergence report (22 origins) | 2.7 to 4.3 s |
| native reader `repo --read-fleet workers` | 4 runs: exit 124 at its own 5 s budget with 2 to 8 of 22 rows |
| in-process census with `ready-timings.json` of every origin | 7 to 15 s |
| in-process census without the timings | 6.7 to 12.8 s |

- The native reader (Rust, `🚢️fleet-status/🧬️schema/🔣️.json` `readers.timeoutMilliseconds` = 5000) could not finish. The replica retried it up to 3 times, so the second attempt already ran past 8000 ms.
- The divergence report had no bound of its own, so it could fail the whole observation. Two cases for this bound already existed in `observation-deadline.test.ts` and failed.

## Fix (TypeScript only, no build needed)
All paths below are under `📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/`.
- `🧭️replica/🗃️census/` (new: schema, code, JSON cases, Ajv check of the written record): the last complete census is kept in `.cache/f/ready-census.json`. A record up to 10 min old is used at once; one older than 30 s is also read again in the background with the in-process reader.
- `🧭️replica/🟦️.ts`: without a record the live census may take 45 s instead of 8 s; a native reader that used 4 s or more without a complete answer is followed by the in-process read; the census reads run timings only for the own origin.
- Divergence report: own limit `wait.divergenceMilliseconds` = 6000 (`🧬️schema/🔣️.json`); over it, it names nobody.
- `🧭️replica/🧪️tests/observation-deadline.test.ts`: the main-phase stub returned `timeout` even after the work had finished, so one case could never pass; it now returns `done` then.

## Result
Command (with the launcher's bun, in `🧭️replica`):
`bun test ./🗃️census/🧪️tests/🟦️.ts ./🧪️tests/*.test.ts ./🧪️tests/🟦️.ts ../🧪️tests/🟦️.ts ../../../../🚉️land/🧪️tests/🛑️fleet-circuit/🟦️.ts`
96 pass, 3 skip, 0 fail.

Real store, `peers("darwin-arm64", …, "cargo")` with the native reader:
- cold, no record, load 20: failed at 45 s; the second attempt succeeded after 28.4 s and wrote the record.
- with the record: 10.1 s, then 2.9 s, 5 peers each; the record was refreshed.

`repo fleet run cargo check` itself was not run (no compile on this Mac, no commands to other machines). The blockers stay open until it has been run once.

## Remaining
- The store is the underlying problem: find out why the NFS server or link is this slow. Nothing was changed on any machine.
- A cold first census can still exceed 45 s under this load.
- Store gate (`🧰️framework/🔨️modules/📁️filesystem/🔌️store-gate`): a root listing slower than 5 s is reported as "waiting for a consent prompt" and the fleet is skipped. Seen twice here while direct reads worked. This can still refuse a fleet run even with a record. Not changed, because the guard protects against a real hang.
- Native reader: its 5 s budget is too small for this store (Rust or policy change, needs a build).

## Follow-up: consent prompt lead and g1-m01-25

### Is a consent prompt blocking reads? No (checked 21:41, read-only)
| Read of `/Volumes/semio-store`, 3 times each, 30 s timeout | Time | Result |
| --- | --- | --- |
| stat | 0.2 to 0.4 s | ok |
| ls root | 2.9 to 3.8 s | ok |
| ls v1/origins | 1.4 to 1.9 s | ok |
| first 200 bytes of a head.json | 0.3 to 0.4 s | ok |

Another session measured 8.0 s for one root listing at 21:43. Nothing failed with EPERM or EACCES.

`log show --last 2h --predicate 'subsystem == "com.apple.TCC"'`: all 20 `kTCCServiceSystemPolicyNetworkVolumes` results are `authValue=2, authReason=2` (allowed by user consent). Requesting or responsible identities: `com.anthropic.claude-code`, `tech.semio.repo`, `bun`. None pending or denied. No prompt was shown for this service in that window, so **an app name and prompt text of a blocking prompt cannot be determined; there is none in the log**. Nothing was answered, reset or changed.

The consent message came from the 5 s probe deadline alone. The log of run `20261223T203907166Z-64554-zeyc3r` holds the output of my own measuring script, not of a repo command.

### Fix
- Store gate (`🧰️framework/🔨️modules/📁️filesystem/🔌️store-gate`): the verdict `waiting-for-consent` is now `slow`, with English and German texts that say the store answers but lists too slowly. Refusals stay `denied` (EPERM/EACCES), a silent `stat` stays `stalled`. Nothing reads TCC records, so no consent prompt is claimed any more. TypeScript, Rust source, Python oracles and fixtures changed; the Rust part needs a build.
- Host readiness: a `slow` store no longer counts as a refused Network Volumes grant; the grant stays unknown.
- Replica view: with a usable census record a `slow` store no longer skips the fleet. Without a record it is still skipped, and says slow. `denied`, `missing` and `stalled` skip as before.
- Divergence report: also ends after three quarters of what the observation has left, because the store check alone can use 5 of the 8 s.
- The worktree consent state (`access.json`, `waiting-for-consent`) is a different check and was not changed.

### Result
- Replica, census, land circuit tests (command above): 97 pass, 3 skip, 0 fail.
- Store gate, shared verdict, probe, fleet-fetch gate, host readiness, remote door, owner pool tests: 53 pass, 3 fail. The same 3 failed before the change: two probe-thread bound cases and "a store lost after preflight" (5 s timeout).
- Real store with a record: 6.7 s, 6.0 s, 6.0 s, 6 peers each.

### Remaining after the follow-up
- The divergence report now often hits its 6 s limit on this store, so diverged workers are not excluded at those times.
- Rust was not compiled. Until the installed `repo` binary is rebuilt it still says `waiting-for-consent`; the TypeScript side does not adopt that shared verdict and probes itself.
- A slow store without a census record still skips the fleet.
