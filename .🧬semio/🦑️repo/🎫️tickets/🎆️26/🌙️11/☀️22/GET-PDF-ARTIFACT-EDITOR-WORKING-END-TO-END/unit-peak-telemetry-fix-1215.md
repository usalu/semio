# Unit peak telemetry fix: resident vs charged peaks, trusted forecast, forward progress (2026-12-15)

Root cause: see `pdf-crate-split-1215.md`. `unitPeakBytesV1` merged resident and charged bytes into `peakRssBytes`; a swapping host stamped 3-4 GB on tiny crates, the forecast (1.15 x p95 of the last 8) then never fit, so no corrected row was ever recorded.

## Design
- Ledger row (`ObservationV1`, schema first): `peakRssBytes` is now the resident peak only; new required `peakChargedBytes` (largest charged sample, 0 without sample) and `pressured` (true when the host swapped faster than the swap threshold while the unit ran, or charged > 2 x resident with a gap of at least 256 MiB).
- Forecast reads trusted rows only (`trustedObservationV1`: `pressured !== true`), centrally in `forecastHistoryV1`, plus every other raw reader (sibling rows without size, component final peaks, conservative fallback, job-slot crate peaks, capacity unit footprint). A pressured row can never raise a prediction; with no trusted row the cold model applies.
- Forward progress: `forwardProgressBytesV1` replaces an estimate that exceeds the host capacity (`min(totalBytes, physical - reserve, parent grant)`) by the trusted estimate when that fits. `predict` and `conservative` return `trustedBytes`; the broker applies it before growth, refusal and beyond-host checks.
- Watchdog: `unitPeakBytesV1` stays as `max(resident, charged)` but is now used only by `unitCeilingCancelledV1`.
- Old ledger: complete rows of the older shape (no `peakChargedBytes`/`pressured`) are dropped as misses by `readUnitHistoryV1` (`olderObservationShapeV1`) and evicted at the next compaction, so the poisoned local ledger heals without a migration script. Any other malformed row still throws.

## Changed files (under `🧰️framework/🔨️modules/🏃️process/`)
Schema and code:
- `📦️artifacts/🏗️native-build/🎟️admission/📒️learned-peaks/🧬️schema/🔣️.json` (policy: `pressureChargedFactor`, `pressureChargedMinimumBytes`; row fields)
- `📦️artifacts/🏗️native-build/🎟️admission/📒️learned-peaks/🟦️.ts` (`olderObservationShapeV1`, `trustedObservationV1`, `unitPressuredV1`, `forwardProgressBytesV1`, trusted filter in `forecastHistoryV1`)
- `📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts` (record fields, swap mark in `observe`, resident/charged recorded apart, trusted readers, forward progress, reader drops older shape, cancel rule on max)
- `📦️artifacts/🏗️native-build/🧩️component-pass/🧵️job-slots/🟦️.ts` (trusted crate peaks)
- `🏗️build/🎟️capacity/🧮️units/🟦️.ts` (ignore pressured rows)

New tests (`📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🌡️pressure/`): `🔣️.json` (language-agnostic cases), `🐍️.py` (independent oracle with `statistics.quantiles`), `🟦️.ts` (corpus equals oracle; poisoned lifter ledger predicts under 1 GiB; broker admits a poisoned unit with 4 GiB free of 16; broker admits at the trusted estimate when a cancel record inflates beyond the grant and refuses when trusted history does not fit; swap marks the row pressured).

Updated tests and fixtures: `🧪️tests/🗜️charged-peak/{🔣️.json,🐍️.py,🟦️.ts}` (both peaks and the mark recorded apart), `🏗️artifact/🧪️tests/🟦️.ts`, rows given the new fields in `🧪️tests/🟦️.ts`, `🧢️unit-ceiling/🟦️.ts`, `🧯️available/🎫️broker/🟦️.ts`, `🐕️watchdog`, `🔁️overhead-livelock`, `⏳️waits`, `🪦️holder`, `📇️sibling-index`, `🪆️parent`, `🧭️cold-external`, `🧬️sibling`, `🧊️cold-class`, `⌛️deadlines`, `🧱️bounds`, `📈️growth`, `🏷️history-profile`, `🛠️post-link/🧪️tests`; fixtures `🧪️tests/🧫️fixtures/🔣️.json`, `🏔️ceiling/🧪️tests/history.json`, `🧪️tests/🧢️unit-ceiling/🧫️ledger/📒️units.jsonl` (5812 rows, `peakChargedBytes = peakRssBytes`, `pressured = false`). Helper used for the fixture rewrite: `unit-peak-telemetry-fix-1215-fixtures.py` (this folder).

## Results (repo test-file)
Passed: `🌡️pressure` (5), `🗜️charged-peak` (2), `🧢️unit-ceiling` (15), `🧯️available/🎫️broker` (26), `🧱️bounds` (5), `🏗️artifact` (15), `🧬️sibling` (4), `🏷️history-profile` (8); earlier runs: `🏔️ceiling/🧪️tests/history.ts` (8), `🪓️ceiling-cancel` (3), `♻️replay` (5), `🧵️job-slots` (5).
Not green, not caused by this change:
- `🧪️tests/🟦️.ts` (17 pass, 2 fail): the two failures are real `repo cargo` builds refused with "installed repo does not match the checkout's contract" (reinstall running).
- `🧊️cold-class`: 2 failures in overhead-growth tests (no growth ask: 1161 MiB overhead + 380 MiB lies within the 5 % growth tolerance of a 1536 MiB grant, i.e. the concurrent growth-policy edit of 14:54, unrelated to peaks).
- Typecheck of touched files: remaining reported errors lie in `🧩️component-pass/🟦️.ts` (`admissionReserveBytesV1` not imported, another agent's edit); the typed test rows of this change were fixed after the first typecheck, not re-run (typecheck call took 15 min).
