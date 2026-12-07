# 🩹️ Cross the Failure Service After an Input-Phase Guest Refusal

Apply from the repo root (not applied; a component build is compiling from the live tree). All four patches were dry-run with `patch -p0 --dry-run`. Nothing was compiled or tested.

    for f in "$T"/🩹️input-failure-service/*.patch; do patch -p0 < "$f"; done

## Changes (crate `semio_plugin_host_poll`, `🔁️poll/🎛️session/`)

- `🦀️.rs.patch`: new session field `input_refusal`. `acknowledge` now treats `Phase::Input` like `CloseOutput`: the gate uses `crosses_failure_service(phase)`, and the existing start branch (return-place settle, `start_failure`, `FailureStep::Bind`) is reused with `Input` added. No second start path.
- `⚠️failure.rs.patch`: explicit post-failure state `InputRefusal { Open, Crossing, Crossed }`. Start sets `Crossing`; `Resume` sets `Crossed`. Adds `crosses_failure_service` and the test.
- `input-refusal.json` and `input-refusal.schema.json` (new): language-agnostic law, parsed with serde_json.

## The missing phase

After `Resume`, `Crossed` plus a sealed fault and an empty failure terminal returns `Complete` with the typed fault, delivered by the existing `actor_fault_bytes` path (the same one `CloseOutput` uses). The poll stays in `Phase::Input`, so `close_step` retires the guest Source through the existing interrupted-Input cleanup (`authorize_original_input_cleanup` in `Confirm` already anticipates `AdmitActorInput`). No new `Phase` variant, so no other match arm changes.

## Test

`input_refusal_crosses_the_failure_service_then_settles` checks the phase gate (Input, CloseOutput and ReleaseHeader cross; Poll, Decode and Fault do not) and the `Open -> Crossing -> Crossed -> settled` sequence. It also checks that a resume without a start never settles. Run: `repo test-rust` for the poll session crate.

## Limits

- The law covers the state machine only. An end-to-end Input-phase refusal needs a guest that refuses its input, which is the GIS rerun.
- The refusal kind and phase come from the guest-sealed failure the service delivers. I did not verify that this fault payload includes the phase.
- A close that arrives before the service starts still errors with "Poll still owns its original actor failure reference".
