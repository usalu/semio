# Loopback smoke phase observations

The ticket smoke now adds `phaseTimings` without changing the existing evidence fields. Its checkpoints use the smoke process monotonic clock relative to the existing trace origin, rounded to milliseconds and labeled “loopback browser observation”. They are observations, not latency guarantees or thresholds.

The interaction starts before pointer movement or the first ArrowRight. Last input is recorded after pointer release or the last completed ArrowRight press. Target observation follows the real slider assertion; edited paint follows the existing authored four-edge witness. Reload starts before navigation, navigation completion follows its load response, graph restoration follows the actual graph assertion, and repaint follows the existing real edge witness. The restored slider has its own checkpoint. Durations are emitted only when both endpoint checkpoints exist.

Successful retention evidence contains all available timings. A new retention-failure JSON is published before optional diagnostic collection, with the current action, error and partial timing snapshot; diagnostic failure output also includes it. The original timing evidence contains the pre-reload observations.

The language-neutral JSON timeline and injected-clock test cover full and partial snapshots, first-observation preservation and independent endpoint intervals using the third-party `d3-array` extent as a reference. Red before adding the helper: `20261228T181516006Z-12619-s11p1h`. Green focused timing and retention diagnostics: five tests, 25 assertions, `20261228T181730521Z-19967-3gdit5`. Node syntax check of the smoke script passed: `20261228T181717731Z-19196-oydfo4`.

A wider optional run `20261228T181723534Z-19551-a0ftgy` found an existing unrelated options-fixture mismatch: its expected objects omit the current parser's `editorFocus` and `retentionDiagnostics` fields. The timing and diagnostics tests in that run passed. No browser or native compilation was run, so no measured browser timings are claimed.

Follow-up: the options fixture now includes the parser's two established default fields, a directory-only defaults case, and the valid combined editor-focus/retention/retention-diagnostics case. The test also checks that diagnostics without retention is refused. The complete focused timing, diagnostics and options run passed six tests: `20261228T181823640Z-22581-kinilv`. No browser was launched.
