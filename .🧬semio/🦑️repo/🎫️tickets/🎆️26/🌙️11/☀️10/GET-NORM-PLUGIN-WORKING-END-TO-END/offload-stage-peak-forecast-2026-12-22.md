# Offload: each component stage asks for its own memory forecast

Patch: `offload-stage-peak-forecast.patch` (not applied). TypeScript only, no native binary: stage 1 material for the tooling slot. It touches no file of `tooling-slot-batch.patch`. Every live edit under `🦑️repo` triggers a publication.

## Fault

`wasm-opt`, transpile and probe stages were offered to the fleet with fixed peaks (2,048, 4,096, 2,048 MB), whatever their input.

## Change

- `stageMemoryMegabytesV1` (stage memory module): the forecast local admission uses, in whole megabytes.
- The three stage offers pass it as `peakMegabytes`. Placement already compares `semio-peak-mb` with a worker's spare memory above its floor, so the scheduler needs no change.
- Vector `stage-peak.json` in the placement tests (Ajv for the shape, SQLite as second opinion).

## The eurocode link

It is a Cargo unit, not a stage, and placement already refuses it on a 16 GB Mac: a worker reports `freeMegabytes` as what is spare above its floor (about 5.6-6.1 GB for 8-8.5 GB free), below 7,739 MiB. The vector states this; the placement rows for the link pass without the patch. The open point is the forecast: this machine's peak hint for `semio-hub-norm-eurocode-component` is 4,359 MB, not 7,739. With no larger record the link would be offered at the lower figure.

## Limits

- Forecasts for transpile and probe are cold estimates (no recorded stage peaks). Transpile: 4,480 MB for 248 MiB against 5,193 MB estimated in the eurocode release run.
- "Waits": with no fitting worker the stage falls back to this machine and waits in local admission.
- No test drives the three call sites themselves. Typecheck not run (patch not applied).

## The 4,359 MB peak hint (follow-up, corrects the section above)

- Record: `~/Library/Caches/semio/host-capacity/cargo-peak-hints/semio-hub-norm-eurocode-component.json`, written 12 December 20:05. It holds only a version and megabytes: profile, unit and input size are not recorded.
- Writer: the local compile broker, when it grew a grant or refused a unit (`writeCargoPeakHintV1`, Rust `write_peak_hint`); the largest value wins. It sizes local Cargo grants only.
- It does not size a fleet link. That uses the unit cache's peaks per profile and crate (`.cache/b/r/m/u/c/`). There is none for a norm hub component, so a cold link is placed at the family quantile of at least three `_component` peaks of the same profile, else at the declared `wasm.peakMegabytes` 6,144 MB, plus no number from the hint.
- Self-correction: a successful compile records its measured peak; a unit a worker kills with exit 137 is remembered at twice the placed figure. A local refusal raises the hint.
- No policy change and no new hunk: 7,739 MiB (2 December, `norm-progress-and-development-speed-2026-12-02.md`) may be outdated and is not entered anywhere. A 16 GB worker with at least 8.6 GB available could take the cold 6,144 MB link; if it is killed, the next attempt asks for 12,288 MB.
