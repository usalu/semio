# Chunked seq 29 (kind 32) stall: probe defect

## Root cause (probe)
seq 29 is the DocumentArchiveLoad of the imported pair (2 pages), sent via `loadArchive` after the 7 chunks. In `exchange` (guest-editor-probe.ts), page 0 is accepted (`page-accepted`, offered=1). The next turn offers no page because `operationAcks` is non-empty (an operation acknowledgement from the finished import operation is delivered instead), and that pageless poll returns `command-pending`. The probe treated any `command-pending` as "all pages consumed" (`waiting = true`), and `waiting` is only cleared by `backpressure`, so page 2 was never offered (`offeredPage false` for thousands of polls, offered stays 1/2). The close fault `prior-outcome` is downstream of the probe's early abort. The guest ingress was never given page 2, so it is not shown to refuse it. The inline variant has no pending operation ack, hence it passes.

## Fix
`guest-editor-probe.ts`: `command-pending` sets `waiting` only when a page was offered in that poll (`&& page`); pageless polls leave the offer state unchanged. Earlier chunks are unaffected (their `command-pending` followed an offered final page).

## Tests
No native test (no guest change). Verification is a probe rerun of renderer-file-picker; not run here (no component build allowed).
