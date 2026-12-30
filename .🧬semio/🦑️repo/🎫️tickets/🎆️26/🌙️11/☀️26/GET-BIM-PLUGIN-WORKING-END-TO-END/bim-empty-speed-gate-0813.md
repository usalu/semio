# Empty-model speed coverage

The empty profile could previously pass with no measured wall preview, drag, wall or drag commit, property edit, or undo, and the benchmark classified missing committed plan changes as skips. Those interactions follow geometry created by the benchmark and must be measured.

The benchmark and proof verifier share one allowance: empty-model hover may miss an object and storey switching may be unavailable. The empty profile also accepts the explicit unavailable-schedule skip. Other skips are rejected, every required action must have its full authored observation count, and missing benchmark results or committed plan changes become failures. Existing p95 targets and canonical proof fields are unchanged.

The language-neutral vectors cover permitted and refused missing observations; the independent SQLite oracle passed in run `20261230T081243371Z-7988-y7l2xw`. The proof, editor and Pages speed tests passed in run `20261230T081318508Z-15853-doc78l` (21 tests), including zero and partial coverage for every required empty-model action. These are focused tests with fixtures; no actual full browser speed profile was run, so they do not establish that the current product meets the timing targets.
