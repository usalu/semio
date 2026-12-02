ready to land: /Users/ueli/semio-wave-sp/1201/H415/stage (gate check pending: train checks). LAND EARLY (before H390/H382s2 if the queue allows; independent of them, use --rebase, my hunks in replica/🟦️.ts are three small insertions): it is the only thing that lets any worker adopt new replica code again.

# H415: m06/m07 "tree diverged" (12/01 ~02:40)

## Diagnosis (read only, live store and `repo ./📜️script.ts fleet --json`)
The shared files of m06 and m07 do NOT differ. Their attestation cursors, `manifest`, `head.commit` (a849835c), `indexTree` are identical to the fleet's; incoming 0, checkpoint age 0 s. The verdict `diverged` comes from two attested non-file fields:

| origin | differs | value here | fleet value | cause |
|---|---|---|---|---|
| g1-m06 | `guards.infoExclude`, `guards.trackedIgnored` | 10 rules, 3 | 0, 2 | the per-machine `.git/info/exclude` holds 10 rules; `normaliseGitConfigV1` clears it only ONCE at daemon start (replica/🟦️.ts "configured" flag), so rules written later stay for ever; `trackedIgnored` 3 is the consequence (one tracked path matches a rule) |
| g1-m07 | `code` | b868c143 (running) | 9c4a5bdc (14 machines), disk now 3b3ffd7f | the daemon cannot adopt new code: `pending` = `ok:false, "self-check exited with 0: Self-check passed: 50 modules ..."` |

Root cause of m07 (and of every worker): the self-check child prints a report with the new field `skipped` (added in 🔁️replica/⌨️command, 11/30 17:35), but the closed `SelfCheck` schema of 🛡️resilience does not know it, so `runSelfCheckV1` throws on every report ("Closed self-check report required: /skipped is not allowed", reproduced), the report is dropped and the exit-0 run counts as failed. The reason text then blames the check, `blamesCheckV1` publishes the refusal to the whole fleet (refused.json of m06 and m07 list 3b3ffd7f, 0e1b2328, a9e7a16a, f9601db1 ... all "exited with 0"; g1-server shows "waiting: the code was refused by g1-m12"). Since 11/30 17:35 NO machine adopts any new replica code; m15 only runs 3b3ffd7f because it was restarted by hand. m07 is the one that drifted furthest because it also sits on older code.

Convergence by itself: no. Neither remedy exists in the daemon (exclude is cleared only at start; code adoption is blocked by the schema bug), and nothing names the cause for an operator.

## Fix (stage)
1. Self-check report: `skipped` joins the schema (optional), the command prints it only when non-empty (daemons that still run the old schema accept the normal report again), `runSelfCheckV1` validates the known core of the report and ignores unknown extra fields (a newer child never makes an older daemon refuse).
2. info/exclude: cleared whenever the guards measurement sees rules (not only at start), rules kept under `.cache/f/lost`, measurement repeated, typed status.
3. Typed status `origins/<origin>/converge.json` + bilingual event: which fields diverge, remedy, and the paths/rules/digests concerned.

## Stage (12 files, 6 live bases fresh at 02:50, new module dir `🔁️replica/🧩️converge`)
- 🛡️resilience: schema `SelfCheck.skipped` (optional string list), `selfCheckCoreV1` (known members only), `runSelfCheckV1` validates the core.
- 🔁️replica/⌨️command: the report carries `skipped` only when a step was skipped.
- 🌿️git: `clearInfoExcludeV1` extracted from `normaliseGitConfigV1` (same behaviour, now callable any time).
- 🔁️replica/🧩️converge: schema-first (Policy.rules table, bilingual Messages, Record), `convergePlanV1`, `convergeStatusV1`, `createConvergeV1` (tend every 60 s, judge from the fleet report), `writeConvergeV1`/`readConvergeV1` (`origins/<o>/converge.json` + `.cache/f/converge.json`).
- 🔁️replica/🟦️.ts: import, `converge` created before `drifted`, `drifted` hands the fleet report it already reads to `converge.judge` (no second store read), the round loop calls `converge.tend()` next to the once-only `normaliseGitConfigV1`.
- README section "A diverged machine converges by itself and says why".
- Typed status: status converged/waiting/healing/blocked; per remedy fields, paths (cleared rules), bilingual detail; refused code names digest and reason; one `repaired` event (`stage: converge`) when rules are cleared / blocked / converged.

## Proof (what ran where)
Ran on the coordinator, one process at a time, in a clone overlay (cp -c of the module + the import closure; no link into live), nice load 33-40:
- new test file 🧩️converge/🧪️tests/🟦️.ts: 14 pass (fixture vs closed schema, 11 plan cases + 10 report cases with Python oracle `python3 -I 🐍️.py` agreeing, fake-port m06 and m07 scenarios, throwing ports, store round trip, `clearInfoExcludeV1` on a temp tree, the REAL self-check of this code accepted by `runSelfCheckV1` = the incident regression).
- 🛡️resilience.ts 25 pass, 🛟️boot.ts 24 pass, replica main tests 70 pass (24633 expects), 🌿️git/🔧️config.ts 5 pass.
- tsc (repo tsconfig flags, skipLibCheck) over the new test, replica/🟦️.ts and command/🟦️.ts: no error in any staged file (only unresolved lazy modules that the overlay does not hold: typecheck adapters, host-capacity, launchd .mjs).
Never ran: `repo land check`/typecheck gate (train), the daemon on a real worker, the real m06 exclude file (cannot read it: no SSH), Windows.

## What happens on the fleet after landing
1. The replicated code on every worker differs from what its daemon runs; each daemon runs the self-check child of the NEW code; the child prints no `skipped` member, the old daemons accept it, canary refusals for the new digest do not exist, the machines restart into the new code with the per-origin delay (0-60 s, queue empty). m07 and m15 get there too.
2. m06 (running 9c4a5bdc, i.e. old code without the tend) first adopts the new code, whose first round clears `.git/info/exclude` (rules under `.cache/f/lost`), the next attestation shows infoExclude 0 / trackedIgnored 2, `converge.json` says healing then converged.
3. Open: who writes those 10 rules on m06 is unknown (no SSH); if something re-adds them every few minutes the status stays `healing` with the same paths and the cause must be found on the machine; the record names the rules so it is visible in the store.
4. The stale refusals published for 3b3ffd7f, 0e1b2328, a9e7a16a, f9601db1 (origins/*/refused.json) are keyed by digest and die with the next code change; no cleanup needed.
