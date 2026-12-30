# 🧪 Many-edit and large-model gates, 29 December 2026

Both scripts now retain their diagnostic JSON and screenshots, add `gateFailures`, and exit nonzero when a scenario stops or its required observations fail. They continue to run all requested large-model sizes and print each report. A launch failure remains an uncaught nonzero exit. No performance threshold was added.

The many-edit gate checks all 20 recorded inputs, 20 distinct added wall identities and expected total in the live model, per-input plan pixel observations made after the matching input, a nonempty 3D geometry revision change after the edits, and the same wall identities and geometry in the reloaded export and displayed count. A revision or changed pixel is an observation, not proof that each correct wall was rendered in 3D. glTF wall-node counts remain diagnostics: their semantics were not assumed.

The large-model gate checks that the input wall count appeared, a nonempty 3D revision changed, the additional wall appeared, each typed value was shown, and the exported model contains exactly one added wall with final base offset 0.35. The script now reloads and independently checks the displayed count and exported wall/offset after reload. Wall `base_offset` is numeric in the BIM schema; the final comparison allows 1e-9 numeric tolerance. Existing run timeouts are unchanged.

## Verification

Fixtures precede implementation: the first test run `20261229T114601897Z-58995-lwb9b6` failed because the validator did not yet exist. Language-independent data is in `site/regression-gate-vectors.json`. The following passed:

- `SEMIO_LANGUAGE=en repo tools exec --light node -- <ticket>/site/regression-gate-test.mjs`, run `20261229T114750863Z-68810-kg4hug`: `PASS: synthetic many-edit and large-model gate outcomes, including stopped and independent failure cases`. This mutates stopped, count, input, plan, 3D, model, typed value and reload observations independently.
- `SEMIO_LANGUAGE=en repo tools exec --light bun -- <ticket>/site/regression-gate-oracle.mjs`, run `20261229T114808375Z-70203-tk3h3k`: `PASS: Ajv agrees on successful and wrong-count/value result vectors`. The independent schema oracle covers those selected count/value vectors, not every semantic check.

Node syntax checks also passed for both browser scripts and the validator (runs `20261229T114838301Z-72965-c3ck7j`, `20261229T114838309Z-72967-lzdkmv`, and `20261229T114838423Z-72966-t9sssf`). No Chromium or new browser result was produced. Future results and downloaded artifacts belong under this ticket's `🗑️generated/acc1229`; remove generated output when the ticket is closed.
