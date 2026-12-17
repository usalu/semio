# Learned-peaks completion (2026-12-15)

The peer ticket `GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/unit-peak-telemetry-fix-1215.md` documents the lost design; the learned-peaks half never reached disk. Restored under `.../🎟️admission/`:

- `📒️learned-peaks/🧬️schema/🔣️.json`: policy `pressureChargedFactor` 2, `pressureChargedMinimumBytes` 256 MiB, `currentShapeFields`; row fields `peakChargedBytes`, `pressured` (required).
- `📒️learned-peaks/🟦️.ts`: `currentObservationShapeV1`, `trustedObservationV1`, `unitPressuredV1`, `forwardProgressBytesV1`; `forecastHistoryV1` drops untrusted rows; `UnitObservationV1` gains both fields.
- Rust twin `🏔️ceiling/history.rs`: skips older-shape and pressured rows; fixtures `🏔️ceiling/🧪️tests/history.json` +2 cases.
- Existing `🧪️tests/🌡️pressure/` (corpus + Python oracle) covers the rules.

Not verified: `repo test-file` exits 75 because the repo tool itself fails to load (`...📦️budget/📥️opening/♻️reset/📈️headroom/🟦️.ts` missing, a peer's rename to `🧹️headroom`).
