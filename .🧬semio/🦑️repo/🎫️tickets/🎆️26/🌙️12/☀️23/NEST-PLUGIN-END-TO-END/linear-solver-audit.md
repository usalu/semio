# Linear objective solver audit

## Confirmed gap: linear solving blocks rendering and Nest Start does nothing

In `✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📏️linear/🦀️.rs`, `preview` (lines 64–76) invokes `solve(snapshot, &mut || false)` synchronously on a cache miss. `solve` loops through every element to completion (lines 49–60); cancellation is disabled, and only the complete result is returned. The artifact panel invokes preview while assembling its tree (`✏️editor/📌️panels/🗿️artifact/🦀️.rs:132`), as does the inspector (`✏️editor/📌️panels/🔍️inspection/🦀️.rs:143,266`). Editing the linear plan changes the cache key and therefore forces a fresh complete solve during UI work. The group editor permits 20,000 elements (`✏️editor/🧭️dispatch/🦀️.rs`, group quantity test at 957), so large input can block visible progress and cannot be cancelled.

Separately, `✏️editor/🧭️dispatch/🦀️.rs:845` explicitly handles `NestStart` in linear mode with `Outcome::default()`, so the Nest action starts no linear job. The existing linear preview does compute a result, but there is no corresponding running job, progress or cancellation for that action.

Suggested correction: integrate the existing incremental `Nester` into a retargetable, cancellable linear tool-run job; publish bounded partial preview and progress, consume the run in the panels and report, and make Nest Start initiate that job. Add an end-to-end command/stream test covering edits during a run, cancellation, and large inputs. This is static inspection; no heavy jobs were run.
