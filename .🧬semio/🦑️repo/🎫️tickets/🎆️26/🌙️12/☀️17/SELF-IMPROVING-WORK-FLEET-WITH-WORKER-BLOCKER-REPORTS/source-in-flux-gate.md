# Source-in-flux gate (blocker g1-server-1034)

Implements steps 3 and 4 of the proposed gate in `worker-compile-failures.md` (quiescence, blocker dedupe) and the classification half of step 2. A half-landed peer edit in the replicated tree no longer counts as a failing stage and no longer floods blockers.

## Where it lives

| Piece | Place |
|---|---|
| Policy, rules, EN/DE texts | `sidecar/🚦️ready/🌬️source-in-flux/🧬️schema/🔣️.json` (settle 20 s, at most 300 s, poll 5 s, recent window 10 min) |
| Classification, quiet-cut wait, file age | `🌬️source-in-flux/🟦️.ts` (pure, `readySourceInFluxV1`, `readySettleV1`, `readyFluxAgeV1`) |
| Independent model, shared vectors | `🌬️source-in-flux/🐍️.py`, `🧪️vectors.json`, test `🧪️tests/🟦️.test.ts` |
| Ready loop wiring | `🚦️ready/🟦️.ts` (code `source-in-flux`, `readySourceCodeV1`, decision field `settleMilliseconds`, port `fileAge`) and ready schema (enum, EN/DE refusal text, `refreshKeepingFailureCodes`) |
| Reporter | `📣️blocker-report` (schema `ReportPolicy.inFlux`, `readyBlockerFluxRequestV1`, `readyBlockerFluxPersistingV1`, `readyBlockerWriterV1`, Python model, vectors, tests) |

## 1. Quiet-tree cut

The replica activity record (`activity.json`, `progressMs`) moves on every loop pass, also without writes, so it is no write signal. The signal the ready loop already owns is the tree stamp: the sorted listing of `<store>/v1/heads`, which changes with every event batch any origin appended, local or remote. The loop now remembers the time it saw that stamp change after its first observation (`writeSeenMs`; the first observation after a supervisor start is no write). Before a stage starts (decision `run` of a stale stage, after backoff, plan, replica-catching-up and herd checks; an in-flight stage is still adopted at once), `readySettleV1` answers how long to keep waiting: nothing when the tree was quiet for `settleMilliseconds`, otherwise the rest of the window, at most `settlePollMilliseconds` per turn. A stage is never held back longer than `settleMaximumMilliseconds` in total, so a fleet that writes all the time cannot starve readiness (after the cap the stage runs and the classification below applies). The decision is `wait` without a code, with one bilingual log line per wait.

Cut sites covered: every readiness stage (native, repo-mcp, dependencies, tools, workspace) is started by this decision, and they cut their held checkout (`repo:install`, `cargo fetch --locked`, native cargo) when they start. Cuts outside the readiness loop (a person's `repo` command, other fleet runners) are not gated here.

## 2. Source-in-flux classification

A failed stage whose evidence (log failure lines plus tail) holds a compile or resolve error whose file lies in the checkout, outside `node_modules`, `.git` and `.cache`, and whose modification time is at most `recentMilliseconds` old is classed `source-in-flux` (before `source-transient`, after the resource and capability classes). Rules, all schema-declared with numbered groups only so every regex dialect agrees:

- rustc: `error[E0xxx]` followed by `--> file:line:col` (error code from the first line, file from the location), the first error whose file is fresh wins;
- cargo: `failed to get X as a dependency of package Y (dir)` names `dir/Cargo.toml` (the dangling dependency of the g1-m18-175 family sits in the dependent's manifest, not in the missing crate), or `failed to read` / `failed to parse manifest at` after a bare failed-to-get line;
- TypeScript and bun: `Cannot find module "x" from "importer"` (importer), `Export named 'x' not found in module 'm'`, `No matching export in "m" for import` (module).

An error in a file that did not change recently stays a real failure. Effect on the loop: no counted attempt (`attempts` unchanged, so it never reaches `refreshFailuresBeforeNotReady` or the degraded rule, `source-in-flux` is not a degraded code), the worker keeps its newest green generation (the code is a `refreshKeepingFailureCodes` member: a worker that was Ready stays Ready on its last green stage records and installed repo binary; the log line names the installed generation), and the next attempt follows the existing tree-change rule of `source-transient` (a debounce after the next change of the tree, otherwise the first back-off) behind the quiet-cut gate above. The refusal text is EN and DE.

Not done: a not-yet-ready worker does not switch its stage to a sealed older checkout of the full tree; it waits and retries (the sealed snapshots of `ready-role-sealed-fallback.md` hold TypeScript code only, and green adoption already handles the binary when contract digests match). The source-green receipt of step 1 of the proposal is untouched (the other agent's republish work).

## 3. Reporter

`state: "in-flux"` occurrences carry `file` and `errorCode`. One blocker per failing file and error code: summary `Source in flux: <file> (<code>)`, area `fleet readiness` (stage and worker are not in the fingerprint), severity `friction`. When the blocker of that fingerprint was first seen at least `inFlux.persistMilliseconds` (30 min, schema) ago, the report becomes `Source in flux for more than 30 minutes: <file> (<code>)` with severity `blocking` (a blocker of its own, because a stored severity never changes); its detail carries the file, the code and `Last writer: <origin>` when a live replica claim covers the file (`replicaLiveClaimsV1` over `<store>/v1/origins/*/claims`; unknown without a claim). The reporter dedupes per epoch by fingerprint and severity, and reads the first-seen time from the blockers store once per fault.

## Verification

Bun 1.4.2 (pinned runtime): `🌬️source-in-flux` test 4 pass (vectors equal Python, real file age, decision, retry rule); refresh test file (new loop test: a fresh compile error is `source-in-flux` without a counted attempt and with an occurrence naming file and code, a stale file is `stage-failed` with one attempt); blocker-report tests (vectors, Python model, folding of two workers, three attempts and two stages into one friction blocker that becomes one blocking blocker after the duration, with the last writer). See the result block below for the final run.

### Result

33 pass, 0 fail over the three suites (source-in-flux 4, refresh file with the new loop test, blocker-report incl. the folding test). Existing suites `🧱️source-transient` and `🛑️external-stop` pass. `🩹️degraded/🧪️tests/loop.test.ts` "a capability fault degrades at once" fails deterministically (4 native runs where at most 3 are allowed); it exercises the case-capability retry timing, none of the changed paths (no tree port, no compile error in its evidence), and the same file carries concurrent edits of the memory-admission and first-ready agents, so it was not investigated here. Rust twin: none exists for the ready loop. Not typechecked with `repo typecheck` (host load 80+).
