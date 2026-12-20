# Fleet run deadline

Implementation: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/`

## Root cause
`runFleetRunCliV1` (`⌨️command/🟦️.ts`) passed `--seconds` only as the worker's execution budget (`seconds + checkout-test margin 120 s` for the execute phase, 60 s upload, 60 s download). Every other client await was bounded only by the abort signal (Ctrl-C), never by time: replica cut, worker observation / named setup / placement, `openSession`, workspace lock, closure, `following.stop()` and `built.release()` in the execute `finally`, fetch of artifacts, adoption, test receipt verification and the local fallback child. Any of them (or an execute that stops answering and never reaches its own queue/silence limits) hangs for ever at 0% CPU, holding the claim, the registry row and the children. Not reproduced against the live peer; the exact stuck await of pid 43905 is not recoverable after the kill, so the whole lifecycle is now bounded instead of patching single awaits.

## Change
- Schema-first: `🧬️schema/🔣️.json` policy `deadline {graceSeconds:180, phases[]}`, fault `deadline`, EN/DE `fault.deadline` and `phase.*` texts.
- `⏳️deadline/🟦️.ts`: `boundRemoteRunV1` bounds a run by `--seconds` + grace; at expiry it aborts (existing cancel path: scheduler cancels the action, worker stops its recorded pids, local claim and local fallback tree released), waits `cancel.graceMilliseconds` for it to settle, then answers regardless, naming the frozen phase and elapsed seconds. Late output of the abandoned run is suppressed; late rejections are swallowed.
- `🔌️client/🟦️.ts`: `onPhase` reports cut, placement, session, preparation, upload, execution, download, verification, artifacts, adoption.
- `⌨️command/🟦️.ts`: whole lifecycle (including fallback and receipt phases) runs inside the bound; exit code 2 with the typed bilingual fault (wire form too).

## Tests
`⏳️deadline/🧪️tests/deadline.test.ts` + `deadline.json` + independent Python oracle `deadline-oracle.py` (builds the expected EN/DE text from the schema) + `hang-child.ts`: fake peer never answering at cut, session, execution; answering then stalling (ignoring and honouring cancel); local fallback child that hangs (pid verified dead). Each ends within deadline+settle with the right phase in EN and DE. 14 pass. Neighbouring suites: remote-operation tests 43 pass, command tests + local-output + tests/🟦️.ts 49 pass (2 skip).
