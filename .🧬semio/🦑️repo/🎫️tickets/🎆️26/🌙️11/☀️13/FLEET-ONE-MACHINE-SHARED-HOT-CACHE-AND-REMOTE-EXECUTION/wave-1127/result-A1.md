ready to land: /Users/ueli/semio-wave-sp/1203/A1/stage (stacked on N2 and G1; queue line `A1 <stage> U1c,U3,N2,G1,H445A0c,L5`)

# A1 (1203): capacity admission backfill, yield verb, named wait lines

## Changes
- New `host-capacity/🔭️backfill` (schema first, en/de texts): forecast backfill. A smaller request runs ahead of the head when it fits now and its forecast finish is at or before the head's earliest feasible admission (running grants released in forecast-end order; a grant without forecast or past it is assumed to hold 120 s more). Refused when forecast is missing or over 900 s, when the head already fits, or when any grant admitted after the head arrived overran its forecast (starvation guard). Reasons: finishes-first, head-unreachable, outlasts-head, no-forecast, too-long, starving-head, head-fits-now, does-not-fit.
- Forecast source: `forecastHostRunV1` (decayed quantile of `activeMilliseconds`, at least 3 runs of the class itself, no parent borrowing); `Request.forecastMilliseconds`, `Grant.forecastEndsAtMs` added to the schema. Wired in the host-capacity library and the process run tool.
- `repo capacity status` prints the head's earliest admission and, per waiter, its forecast and verdict (both estimates). Diagnostics travel in an optional `notes` out-parameter, so evaluation shapes and the SQLite/native oracles are unchanged.
- `repo capacity yield <id>`: waiting owner gives up its place (queue record re-stamped to the tail) without cancelling the process; marker file in `yields/`, taken over by the gate wait loop. Catalog and help fixtures updated (en/de).
- Wait and upgrade lines name operation, phase, previous and requested memory/CPU/jobs, and why a live holder needs a new queue position (quiet, rebuild, growth).
- Existing blockers test now uses `includes` since the lines carry the detail suffix.

## Evidence
- Backfill suite: 12 pass; TS decision equals the independent Python model (earliest 600 cases, decide 800, forecast 300 stores) and a whole-queue simulation; 12/03 incident fixture (6144 MB head, 1606 MB Map, 2726 MB spare) admits Map, head starts the same second as under strict FIFO; strict baseline runs ahead 0, backfill at least 4.
- host-capacity tests: all pass except failures that also occur without A1: followup, leaked-images, foreign-row, cargo-grant (fail on live), orphan, lend/gate, ledger-update (fail with the G1/N2 base files, A1 files swapped for live ones). blockers 6 pass, estimates 0 fail.

## Not done
- No replay of the full capacity journal (21 queue-order-while-fitting lines in `lines.txt` were reviewed only against the fixture). Library command suites (status, arguments, upgrade, partial) could not be run in the partial mirror; the arguments oracle and help fixture were updated and the help round trip verified.
- Rust twins not updated; `repo mcp` has no yield tool.
- Conflicts expected with H445A0c/L5 on the upgrade write line.
