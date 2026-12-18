# 📣️ Worker Readiness Auto-Reports

## Why
A worker's readiness faults stayed in its own files under `/Users/Shared/semio-store/v1/origins/<origin>/`:
- `ready.json`
- `ready-log-<stage>-failed.txt`

They never reached the blocker log, so the fleet's most frequent blockers needed a human or agent to notice them.

## Design
Module: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/📣️blocker-report/`.

- **Hook:** the readiness supervisor (`🚦️ready/🟦️.ts`) calls the reporter through an optional `blocker` port.
  - A failed stage is reported as `blocking`.
  - Readiness left degraded is reported as `degrading`.
  - Outcomes `interrupted` and `cancelled` are never reported.
- **Domain API:** the reporter writes through the blockers domain (`Blockers.report`) to the worker's own `.🧬semio/🦑️repo/🚧️blockers/<origin>.jsonl`, with these fields:
  - agent `fleet-readiness`
  - category `tooling`
  - area `fleet readiness <stage>`
  - scope `fleet`
  - evidence: the stage log and `ready.json`
- **Cause line (`readyBlockerCauseV1`):** the reporter picks one line from the stage log, in this order:
  1. the last line matching a declared cause pattern (`First failure:`, `Internal error:`/`Interner Fehler:`);
  2. otherwise the last line that is no declared noise (run endings, `… failed with exit code`, JSON or bracketed records, disk facts, paths, signal lines, `stage … started` lines);
  3. otherwise the last non-empty line.
- **Summary (`readyBlockerSummaryV1`):** declared rules strip these parts, so the same fault on many workers gets one fingerprint:
  - time stamps
  - run ids
  - `(reference …)`
  - pids and process numbers
  - trailing "(the later refusal …)" clauses
  - the German half of bilingual lines
  - paths (replaced by `<path>`)
  - long hex digests
  - error prefixes
- **Idempotence:** each (fingerprint, severity) is submitted once per supervisor epoch. Cross-worker repeats become confirmations through fingerprint dedupe.
- **Safety:** submission is deferred off the supervisor turn. Any failure is swallowed and said in English and German, so it never blocks or fails the supervisor.
- **Schema:** all patterns, rules, severities, texts and paths are in `🧬️schema/🔣️.json` (`ReportPolicy`).

## Tests
`📣️blocker-report/🧪️tests/🟦️.test.ts` passes 6/6 under `bun test`, with `SEMIO_PYTHON=.venv/bin/python`. It covers:
- **Summaries:** the normalized summaries and their fingerprints equal the shared vectors (`🧪️vectors.json`) and an independent Python model (`🐍️.py`, which uses `re` and `hashlib`).
- **Cause lines:** cause-line selection on real worker log excerpts equals the Python model.
- **Request shape:** severities, scope, the bilingual suggestion and the evidence paths.
- **Dedupe:** three origins with the same noisy fault give one blocker with 3 origins and 2 confirmations. A different fault gives a second blocker, and a retry adds nothing.
- **Failure handling:** a failing submit is swallowed and logged, never thrown.

## Live result
- **Coverage:** 10 workers report on their own: g1-m02, m03, m07, m08, m11, m12, m15, m16, m18 and m20.
- **First version:** it used the last log line as the summary, which produced 134 noisy blockers. The coordinator folded them into 11 real ones with `fold-readiness-duplicates.py`, using duplicate triage. Duplicate history now rolls up into the target (`duplicate-history-rollup.md`).
- **Cause-line selection:** it was added afterwards, so new reports dedupe across workers directly.
