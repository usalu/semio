# Fault 3 (round 8): g1-m20 repo-mcp "The repo install failed (exit status: 143)"

## Who killed it
- Evidence on the coordinator store (`origins/g1-m20`): `ready-log-repo-mcp-stalled.txt` (2026-12-19T18:03Z) says the stage (process 33500, started 17:45Z) was stopped by supervisor 12000 after the stall window; its run ended with exit 143. `ready.json` `lastFailure` (16:28 CET) records code `interrupted`, exit 1, fault "The repo install failed (exit status: 143)".
- So the SIGTERM is the supervisor's own stop of the stage tree (stall stop, or a restart of the readiness daemon): the install child receives SIGTERM (143) and the stage wrapper itself exits 1 and prints the install refusal. Not a code fault of the install. The worker's `kills.log` and `.cache/f/ready/repo-mcp.log` are "protected" over the mesh, so the exact sender of the 16:28 end could not be read; the memory warden is not named by `memory.json` (level calm, no hold).
- The worker is not failing now: `ready.json` says "Adopted stage repo-mcp, which was already running".

## Gap found
`interrupted` (the exit-75 class: transient, short back-off, no blocker; `ignoredCodes` of the blocker report) existed, but a wrapper exit 1 whose inner install ended 143 matched no external-stop pattern, so only runs where the wrapper itself ended 143 were classified; and the sender attribution (`readyStopSenderV1`: supervisor, deadline, warden, runner, outside) ran only for those, so the summary never named the cause.

## Fix
- Schema `🚦️ready/🧬️schema/🔣️.json`: `externalStopPatterns` gains the English and German install refusal line with exit status 129, 130 or 143.
- `🚦️ready/🟦️.ts`: in the exit-file path `ended` is also set when the stage log shows such an inner stop (`a stop signal inside the stage (exit status N)`), so `readyStopSenderV1` now names the cause (supervisor stop with its reason, deadline, warden cancel, runner kill row, or outside) in the failure tail, en and de.
- No new blocker code needed: `interrupted` is already ignored by the blocker report; no open blocker for m20 repo-mcp 143 exists, so nothing to resolve.

## Tests
- `🧪️tests/🛑️external-stop/🟦️.ts`: 3 pass (4 new cases checked against the Python oracle which reads the schema patterns; wiring/ignored-code check).
- `🧪️tests/🛑️stop-sender/🟦️.ts`: 10 pass.
