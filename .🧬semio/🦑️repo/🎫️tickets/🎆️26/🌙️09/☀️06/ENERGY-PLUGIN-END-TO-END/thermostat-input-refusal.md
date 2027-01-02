# Thermostat throttle refusal

The mounted inspector commits thermostat throttle edits through `SET_THERMOSTAT_SETPOINTS_ACTION_ID`. Before this change the command bridge replaced a missing, empty, or unparsable edited throttle with 2.0 K; an invalid edit could thus change the retained design. A source-derived independent arithmetic reproduction for an empty edit with prior 4.5 K produced 2.0 K (repo run 20270101T085429941Z-84688-w1r276). This is not a browser or native execution.

The command bridge now refuses an explicitly submitted heating or cooling throttle that does not parse as a finite number. It emits `energy.thermostat.invalid-throttle` with English and German messages. Energy's natural-file application definition registers the same notice for the existing dispatch error surface. Existing numeric model validation remains authoritative; omitted fields in unfielded commands retain their existing defaults.

## Evidence

- The language-neutral JSON fixture and schema cover empty, nonfinite, zero and finite positive values. AJV validates the fixture, and Decimal.js independently classifies the values. The test checks the live source's refusal and notice registration. The red predecessor check was run 20270101T085600766Z-86348-ik5t5o; the focused green run was 20270101T085806522Z-88747-gx9y95 (3 tests, 12 assertions).
- A native test reads each actual heating/cooling control binding and checks empty, NaN and infinity for English/German and SI/IP. It has not been compiled or run; the current native capacity is reserved elsewhere. No browser acceptance was run, so rendering and persistence of the refusal still require the real route.
- The principal production files are `editor/🎮️commands/🦀️.rs` and `editor/📄️natural-file/🦀️.rs`, below the Energy model editor owner. Tests and fixtures are under `editor/📌️panels/🔍️inspection/🧪️tests/🔬️unit/`.

A separate current inspection conversion rounds displayed IP values to nine decimals before unit conversion back to SI. Decimal.js reproduced a no-change drift for 0.000123456789123 m³/s through the factor 3600: 0.00012345678916666667 m³/s (run 20270101T085347641Z-83858-hl3bug). This separate issue is not fixed here; exact retention requires original-value custody across the edit route.

## IP unchanged edit

The inspector formerly rounded `raw * input.factor` to nine decimal places before binding its IP control. A valid unchanged model value of 0.000123456789123 m³/s consequently came back as approximately 0.00012345678916666667 m³/s. A raw value of 1e-14 becomes zero after this rounding. Removing rounding alone cannot preserve every binary float: 9e-9 × 3600 / 3600 becomes 9.000000000000001e-9 (repo run 20270101T090428705Z-96583-18ky81).

A mounted candidate now binds the unrounded scaled value and the exact original model value for numeric catalogue controls. The command carries the submitted text, unit and both baseline values. After ordinary catalogue validation, the reducer resolves the actual current entity and field, checks the expected unit and bit-identical original baseline, verifies conversion, and emits no mutation only for the unchanged finite display. A changed value follows the existing mutation path; a stale baseline is refused with a registered English/German notice. Multi-selection keeps a true unchanged commit from propagating and removes the primary-only baseline when retargeting a genuine edit to peers.

Neutral schema-backed vectors and an independent Decimal.js oracle passed (run 20270101T091738910Z-13610-ck4s4q: 4 tests, 15 assertions). The six production Rust owners passed independent tree-sitter syntax parsing (run 20270101T091606697Z-11095-kwddv1). Native regressions for the real inspector binding, current-entity comparison and peer retargeting were added but **have not been compiled or run**. No real browser execution or release acceptance has been performed. A formatter admission waited for native capacity and was canceled without starting a compiler (run 20270101T091405921Z-8776-vra70h, exit 130).

Production files are `editor/🎮️commands/🦀️.rs`, `editor/🧮️reduce-and-helpers/🦀️.rs`, `editor/🧮️reduce-and-helpers/🧮️multi-edit/🦀️.rs`, `editor/📌️panels/🔍️inspection/🗂️entities/🦀️.rs`, `editor/📌️panels/🔍️inspection/📐️units/🦀️.rs`, and `editor/📄️natural-file/🦀️.rs`. The actual editor test owner additionally has the binding witness.
