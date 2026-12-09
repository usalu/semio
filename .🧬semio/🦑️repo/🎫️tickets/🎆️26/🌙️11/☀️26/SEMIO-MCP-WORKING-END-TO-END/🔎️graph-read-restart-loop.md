# 🔎️ Graph Read Restart Loop of `os-hub:dev`

Code root `BUILD` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`.

## Findings

The restarts are not the inventory check and not a live `Cargo.lock` edit. The read already runs on the sealed snapshot (`[graph-snapshot] ... read from the source snapshot sha256:72b16fdbcd07`), so live edits do not restart it. What restarts it is the **service process dying**. Every client line `The graph service was replaced by the settled implementation X ... (follow N of 64)` is `serviceEndCauseV1` (`BUILD/🏡️resident/🚪️client/🪦️service-end/🟨️.mjs`) naming a lost connection whose tree has a newer settled implementation. The follow resets the read to 0 s, "attempt 1", "0 restored owner checkpoints".

Timeline from the service logs in `$TMPDIR/semio-repo/501/host-*.log`:

1. A peer edits one of the `serviceRevisionFiles` (or the implementation sources). The service logs `reload-pending {next}`, starts the successor, then `reload-draining` and `shutdown reload` (09:13:28 UTC for generation 1, 09:31:35 for generation 2, 09:51:37 for 3).
2. A drain must keep a plan that still has a consumer (`drainCutDueV1`: only 30 min without original work cuts it). It did not: within about a minute the service process died with `process N died from SIGKILL (status none) and nobody here stopped it`. No warden cancel record, no exit-log row. Slice progress at the kill: owners 609 of 1639 (generation 1).
3. The successor (younger generation) waits for the older busy generation before it reads (`olderBusyServiceV1`) and **ends that predecessor with SIGKILL when its descriptor `progressAt` is older than `predecessorStaleMilliseconds` (60 s)** (`reapStalePredecessorV1`, silent: no log line).
4. `drainAndExit` runs `clearInterval(residentTimer)`. The `sweep` it ran is the only writer of the descriptor stamp (`busy`, `progressAt`; its own call `writeDescriptor(closing)` even expects to run while closing). From the first moment of the drain the stamp freezes, so 60 s later the draining service, still working, looks stuck and is killed by its own successor.
5. The client sees the lost connection, follows the successor, and the read starts again; per generation only part of the work persists (gen 3 reached 938 of 1639, gen 4 restarted at the inventory scan).

The hub read never converges because the implementation changes every 10 to 20 minutes under 50 peers, the read takes longer, and every change kills the generation holding it. gis and note finished in the quiet windows.

## Fix

`BUILD/🏡️resident/🏛️service/🌐️host/🟨️.mjs`:
- `descriptorStampDueV1` (new, pure, exported): the stamp rule that was inline in `sweep`.
- `stampDescriptor`: the one stamping function, used by `sweep`.
- `drainAndExit` starts a heartbeat (`setInterval(stampDescriptor, residentCheckMilliseconds)`) until the plans are answered or handed over, so a draining service stamps its progress like a running one and is no longer reaped while it works. A truly stuck draining service still goes stale and is reaped.

Not changed: the client follow logic, the 60 s bound, the inventory and owner loops (the earlier fixes in `🔎️graph-read-live-churn.md` stay).

## Tests

`BUILD/🏡️resident/🧪️tests/🔀️supersession-drain/🟦️.ts` and `🔣️.json` (the fixture, language-agnostic):
- `stamps` table of 6 cases replayed against `descriptorStampDueV1` and an independent SQLite expression.
- `a draining service keeps stamping the progress of its descriptor ...`: a real service with a held plan is stopped as `reload`; progress made after the drain began must reach the descriptor file (`stopping: true`, `progressAt` advances by exactly the fake-clock step). Before the fix the descriptor stayed frozen.

Run: `repo test-file -- <the file>`: 8 pass, 1 fail. The failing test (`after a hand-over the client itself follows the successor`) fails on an unrendered message key (`failed build.invocation.the-host-service-answered-without-a-graph {}` instead of the English text), a message catalogue issue of another peer change, not touched by this fix.

## Outcome

See the end of this file (updated after the hub start).

### Hub start (11:02 CET onward)

`repo run os-hub:dev > hub-start-2.txt` is running in the background. After 17+ minutes in `graph.host.plan` it had zero `follow N of 64` lines (the old run followed after about 20 min) and the owner checks advanced (1681 completed, 264192 verified memo rows). It had not yet reached compile when this was written; check `hub-start-2.txt` for the compile phase.

### The failing hand-over test (not caused by the stamp fix)

`after a hand-over the client itself follows the successor...` asserted English prose in `error.message`. `RepoErrorV1` (`🧰️framework/🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts`) now makes `message` a machine line (`failed build.invocation.the-host-service-answered-without-a-graph {}`) and renders text only at the CLI boundary. The catalogue key already exists in English and German (`📖️texts/🔣️.json`), so nothing was missing; the test was stale against that logic and does not touch the descriptor stamp. Fix: the test now asserts `error.key` (`build.invocation.the-host-service-answered-without-a-graph`); the same stale assertion in `🤝️handover/🟦️.ts` got the same change.

## Second fault: `Inference reference traversal capacity exceeded` (run 20261209T100233740Z-12274-yxb95m)

The read survived a hand-over (follow 1 of 64), so the heartbeat fix holds. It then failed in `portableInputs` (`BUILD/🕸️graph/📁️workspace/🟦️.ts:154`) -> `captureInferenceInventoryReferencesV1` (`BUILD/👁️observation/📥️reuse/🟨️.mjs`). The stack is depth 4, so it is not a cycle (a cycle throws "Inert acyclic inference DATA required") and not the depth bound (64): it is the **value count**, a fixed `maximumValues` of 1048576 for the whole document. The document is the compact graph of the slice, one record per owner; 1556 admitted owners average more than 674 values each, so a bound sized for a small slice refuses a large one. `maximumTextBytes` (64 MiB) had the same shape and would have been next.

### Fix
- Schema `BUILD/👁️observation/📥️reuse/🧬️schema/🔣️.json`: new `maximumValuesPerOwner` (16384) and `maximumTextBytesPerOwner` (1048576); the old values stay as the floor.
- `inferenceReferenceOwnersV1` (members of the `projects` record, or of the record itself) and `inferenceReferenceCapacitiesV1` (`max(floor, owners * perOwner)`) in `🟨️.mjs` (+ `.d.mts`); the capture uses them. The error now names the capacity and the owner count, so a refusal says which bound and why.
- Per-object member bound, depth bound and the closed-reference rules are unchanged.

### Tests
`BUILD/👁️observation/🧪️tests/📏️reference-capacity/🟦️.ts` + `🔣️.json` (table of owners x chunks x values; verdict checked against an independent count with the `JSON.stringify` replacer and the schema numbers): 2 pass. Includes 1639 owners x 800 values (1.3M values, refused before) holds, and 2 owners over the floor are still refused.

Not mine: `📥️reuse/🟦️.ts` "neutral portable expansion ..." fails with `collectPortableGraphInputsV1 is not defined`: that test evaluates the source text of `portableInputs`, which a peer changed to call the top-level helper `collectPortableGraphInputsV1`. 11 of 12 pass there.

### Hub start 3
Started in the background, output `hub-start-3.txt`.

### Outcome of hub start 3 (run 20261209T112614345Z-18095-8aesq5)

The capacity fault is gone: the read passed the document capture and reached the owner inference within 2.5 minutes (memos from the earlier runs). It then stopped on a third, unrelated fault: `Build owner os-hub cannot be inferred ... invalid build.graph.exact-authored-wasm-compile-producer-required`. `wasmCompileOutputIndexV1` (`BUILD/🕸️graph/📥️inference/🔎️owner-discovery/🕸️wasm-outputs/🟦️.ts`) validates the wasm producer of every owner of the registry while inferring any owner, so one bad manifest fails the owner it is inferred for (here os-hub). The bad manifest is `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📦️packages/🦀️rust/📋️project.json` (changed 12:19 by a peer): its `compileOutputs[0]` carries a new key `managedDeclaration: "semio_session.d.ts"`, and the `Output` schema (`🧬️schema/🔣️.json`, `additionalProperties:false`) knows only `specifier`, `path`, `declarations`. No code anywhere reads `managedDeclaration`; it is an in-flight peer change. Either the schema gains the key together with its consumer, or the key goes. I did not edit it (another agent's live work). The 7 other wasm producers validate against the schema (checked with an independent regex re-implementation).
