# Cold-start backfill (draft, apply after LANDED)

Applies with `python3 apply.py` (`--dry` first; 14 patches checked with `patch --dry-run`, one new test file). Nothing is live. Closure files are frozen, so the Rust part (horizon, queue wiring, Rust test) is written and parsed with rustfmt only, NOT compiled: after applying run `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-capacity-decision` (own run, no flight in the air).

## Rule (schema `🪂️horizon`, policy `wait.backfill`)
- Candidate figure: its learned duration, else `priorDurationMilliseconds` (the most specific learned figure of the same operation from a class above its own, which is also where the fleet's records of the operation kind live: the estimate lineage), else `assumedDurationMilliseconds` (shipped 120 s).
- Running grant without a learned duration: expected to run `max(assumed, age x unlearnedElapsedBasisPoints)` in all (shipped 20000 = twice its age).
- Cold charge of a request: how long its duration, stretched by the horizon margin, outlasts the head's predicted start; 0 means it cannot delay the head (verdict `horizon`). A charged request runs (verdict `cold`) only while `(coldAhead + 1) x charge <= coldDelayMilliseconds` (shipped 60 s per head wait), else `cold-limit`. `coldAhead` is derived from the ledger (grants admitted since the head arrived with no learned duration, plus the requests admitted this round without one): the tracking needs no stored field and no grant format change.
- Unchanged: `head-fits`, `bound` (memory share), learned-duration `overlap`, `unknown-head` (no running grant can free the head).
- Learning: estimates return `priorDurationMilliseconds` for a class without a learned duration as soon as one live sample exists in its lineage; every learnable completed run already records `activeMilliseconds`, so the cold start ends with the first run (`durationMilliseconds` still needs `minimumSamples`).
- Log (en/de): `backfilledCold` names the assumed run time and the bound; the gate writes it for a backfilled request without a learned duration.

## Files
Schema `🧬️schema/🔣️.json` (policy fields, `Request.priorDurationMilliseconds`, `backfilledCold` text), `🪂️horizon/🧬️schema/🔣️.json` (Facts `candidatePriorMilliseconds`, `coldAhead`; Verdict `cold`, `cold-limit`, `coldChargeMilliseconds`), horizon TS and Rust, decision TS, queue Rust, estimates TS, gate TS (log), shipped policy, Python oracle (`🧪️tests/🪁️backfill-horizon/🐍️.py`, independent of the TS), vectors (10 new unit rows, 2 renamed rows, 1 renamed scenario; expectations come from the oracle), TS and Rust parity tests, new test `🧪️tests/🥶️cold-backfill/🟦️.ts` (LIV's case: strict order waits, cold start runs ahead; bound holds for a stream of cold requests; prior from a class above; en/de log).

## Verified in a scratch copy of the live tree (policy file copied, not symlinked)
`backfill-horizon` 7 pass, `cold-backfill` 4 pass, phases gate 13 pass; full host-capacity suite result in `result-mem.md`. The fixture patch is large because the file was re-serialised with indentation.

## Hermetic rebuild-replacement test
`🧪️tests/🪜️phases/🚪️gate/🟦️.ts` ("a full rebuild replacement lends before custody ..."): the test waited 25 s for the rebuild waiter in a full run at load 100 and passed alone. The rebuild request needs `processStartV1(process.pid)`, a `ps` spawn whose failure (undefined) makes the request throw `planRequired` unseen; the patch warms the own-pid start (cached for good once defined) before the test starts. This is a hypothesis for the failure; the test passed 13/13 with it, not shown red-to-green because the failure only occurred in a loaded combined run.
- Runtime subset (🗜️runtime) regenerated from the changed schema is patch 14; apply.py regenerates nothing, so applying all 15 patches keeps the subset test green. The scratch full-suite run (hc-scratch1.txt) is unreliable: load average above 100 gave 30-65 s timeouts in ~15 unrelated tests; the two real reds (runtime subset) are fixed by patch 14.
