# Pack JSON parser performance

Scope: `semio-framework-pack-json-core` stepwise grammar cursor (`JsonGrammarCursor`, `parse`, `parse_observing`).
Trigger: `quick::history_edits_end_to_end` of `semio-s-artifact-norm-en1993-editor` takes 54 minutes in a debug test build.
Profile: `/private/tmp/claude-501/s/170280765557/scratchpad/norm/sample.txt`.

## Findings

1. No quadratic behaviour exists in the parser. Parse time was measured at 2 000 and 16 000 element documents (8x growth) for eight shapes (wide array, wide object, descending-key object, long string, long number, padded whitespace, row list, pretty-printed). All grow 5x to 11x, i.e. linear, both before and after the fix. Frames, the paged list (`PagedList<JsonFrame>` lookups are O(height) with height 0 for ordinary depth), the member index (crit-bit replay is O(key bytes)) and the candidate pages are all linear.
2. No per-step frame copying: `JsonFrame` is only moved on container open/close.
3. The cause is the constant factor of the metering design. Every input byte is one grammar step, and every step pays a full metering round: `normal_remaining` (`RetainedCloneProgress::fits`, five checked subtractions), `normal_step_demands` (several `frames.last()` page walks, `RetainedCloneGrant`/`RetirementDemand` construction, `Ord::max`/`min`), `normal_permit`, `control.checkpoint`, `control.admit_turn_capacity`, `effect.nested(remaining)` plus `scoped_maximum`, `RetainedAllocationEffect::remaining_work_units`, the receipt addition and a second `normal_remaining`. A string is walked twice (measure pass and write pass), so a string byte costs two rounds. In a debug build that is about 1.6 microseconds per input byte (8 microseconds per byte for object-dense JSON). That is the whole hot-spot list of the profile (`step_source`, `advance`, `normal_step_demands`, `normal_remaining`, `normal_permit`, paged list `leaf`/`page_items`, `Ord::max`/`min`, `restricted_by`, `fits`, `remaining_work_units`).
4. The profile only covers the first 46 s of the 54 min run (`sample` was attached 46 s after process launch) and a 3.2 s window of it. It shows the fixture loading phase (`acceptance_cases` -> `acceptance_json` -> `parse`), not the remaining time. `acceptance_cases` parses about 13.5 MB of `before` documents plus the mutation and outcome wires of 726 fixture directories per call, and the end-to-end law calls it at least three times (census, example cases, leaf search). With the old parser that is roughly 20 s to 45 s per call under load. The other ~50 min are not explained by the parser; a second sample later in the run is needed for them.

## Fix

`JsonGrammarCursor::bulk_run` in `🧰️framework/🔨️modules/🎒️pack/🔤️json/🧮️parser-and-grammar-cursor/🦀️.rs`.
`step_source` now takes a maximal run of plain steps in one metering round when the next steps are all of the same shape:

- ordinary ASCII string bytes in the measure pass (advance position, add to the measured length),
- ordinary ASCII string bytes in the write pass (append to the admitted output),
- number digit steps (clone-step the `NumberScan`, commit only when it stays a plain continuation),
- insignificant whitespace.

Metering semantics are unchanged:

- the run is bounded by the unit budget left in the call, `maximum_items`, the copy-byte grant (write pass) and the exact-depth quote, checked once up front with the same grant values the per-step permit uses,
- work (`normal_step_work`) and progress (`copied_items`, `copied_bytes`) advance by exactly the run length, the same as that many single steps,
- `control.advance(run)` counts the same completed units and still checkpoints (cancellation) on every 256-unit boundary; the outer `parse_observing` still polls its `cancelled` callback every turn,
- runs stop before any step that ends a lexeme, errors, needs an allocation or reservation, touches `KEY_SEARCH`, a pending value, a retired or obsolete value, a materializing frame, or a non-ASCII or escaped character; those take the unchanged single-step path, so errors, receipts and offsets stay identical.

## Tests

New crate test `parse-complexity-law` (`🧪️tests/📈️parse-complexity/🦀️.rs`, registered in `📦️packages/🦀️rust/Cargo.toml`):

- `parse_time_grows_linearly_with_document_size`: 8x input must take less than 16x time (best of 3) for seven shapes,
- `a_bulk_run_costs_the_same_work_and_receipts_as_the_same_steps_taken_alone`: total work, copied items and copied bytes and the produced value are identical for 1, 7, 64 and 4096 units per turn,
- `bulk_runs_parse_to_the_same_value_as_the_oracle`: each shape equals `serde_json`.

Existing guards that pass: `one_shot_parser_finishes_or_refuses_its_remaining_budget` (exact work and capacity budgets), `unsorted_members_have_bounded_work_and_preserve_original_order`, `owned_ascii_string_turns_match_the_scalar_grammar_and_serde_json`, `frontier-depth-law`, `parse-differential`, `bounded-json-length`, `pending-quote-law`, `quote-equals-receipt-law`, `borrowed-json-sink`, and 72 plus 29 companion tests.

A stale test initializer was repaired on the way: `📥️decode/🧳️receiving/🎟️close/🧪️tests/🦀️.rs` lacked the `policy` field of `OriginalJsonReceiving`, which kept the `semio-framework-pack-json` unit tests from compiling.

## Timings (debug test profile, shared machine, load 5 to 15)

Synthetic documents, best of 3, 16 000 elements:

| shape | before | after |
| --- | --- | --- |
| wide array | 0.084 s | 0.068 s |
| wide object | 0.827 s | 0.784 s |
| descending-key object | 0.948 s | 0.552 s |
| long string (16 KB) | 0.0167 s | 0.0002 s |
| long number (16 KB) | 0.0078 s | 0.0005 s |
| padded whitespace (32 KB) | 0.0217 s | 0.0002 s |
| row list | 0.164 s | 0.129 s |
| pretty-printed rows | 0.163 s | 0.077 s |

Real data, same build:

| input | before | after |
| --- | --- | --- |
| en1993 `🔮️oracles/🔣️.json` (1 070 021 B) | 1.58 s | 0.45 s |
| all 5 090 en1993 JSON files (35 437 803 B) | not measured (about 1.6 us per byte, about 56 s) | 29.6 s |

Object-dense documents with short keys and numbers are still dominated by one metering round per structural byte, so their gain is small. Further reduction needs a cheaper per-step grant check (for example caching the top frame lookup and the checked demand per step), which is a larger redesign of the quote protocol.

## Retirement failures verified unrelated

`semio-framework-pack-json-tests --test retirement` fails 2 of 31 tests: `original_json_normal_frontiers_preserve_actual_independent_receipts` and `retained_json_writer_exposes_metadata_before_panicking_observer`. With `bulk_run` gated off by a temporary const (since removed) the same two tests fail with the same assertions (`the fixture copy grant is the exact first-step quote`: fixture 424 vs a fresh parser's quote 0, which comes from `normal_step_demands`, untouched by the fix). They predate the change; the fixture grant and the quote of a fresh cursor disagree, and the writer observer test is a writer-side panic. Owners of those laws should decide the expectation.

## En1993 history test profile (`quick::history_edits_end_to_end`)

Samples (`sample <pid> 20`) of the running lib test, pre-fix binary, at 8, 17 and 30 min elapsed (`s1.txt`, `s2.txt`, `s3.txt` in the scratchpad `pj/`). In all three the largest non-idle symbol is `_platform_memmove` (3.2k to 3.5k samples of the test thread), and about 36% of the test thread is inside `maintenance_ladder` (docs envelope and close maintenance). The parser itself (`step_source`) is no longer dominant. `mounted-run-and-pump` does not appear in the hot stacks, and no `[stallprobe]` pump stalls were observed in this run, so the pump-turn count per published operation could not be taken from this profile.

Cause: the maintenance ladder moves the about 25 KiB `ActiveDocumentArchiveLoad` by value on every bounded step (take from the `ArtifactFixedRegistry`, step, put back), so each retained step pays a 25 KiB memmove.

Fix: `ArtifactFixedRegistry::detach` lends the registry owner in place; `drive_document_archive_original` detaches it and the new `drive_document_archive_slot` borrows the load via `loads.get_mut(operation)` with no moves. Law: `a_detached_registry_lends_its_large_owner_in_place_and_reattaches_it_unmoved` (ownership crate, passes) asserts the address of the lent owner is stable across steps and after reattach. Metering and cancellation are unchanged because the step functions are the same.

## History test re-time after the `detach` fix

`quick::history_edits_end_to_end` (en1993 lib test, debug test profile, shared machine under load): before 54 min, after 2094 s (34.9 min), 1 passed. A `sample` at 16 min of the new binary shows `_platform_memmove` at 794 samples against 3450 in the 30 min sample of the old binary (about 4x lower); the remainder is spread thin over `Ord::min` in `semio_framework_trace` and range loops in `semio_framework_actor_pack`, none dominant. Both runs were under varying machine load, so the 19 min gain is indicative, not exact. No other by-value moves of large owners exist on the per-step ladder or registry paths: `detach` moves only a boxed-backing struct, and the remove/insert pair in `expire_stalled_document_archive_loads` runs only for stalled loads. The pump showed no stalls (no `[stallprobe]` lines in the run), so no pump-turn bound law was written.

## Open

- `semio-plugin-instance-ladders` with the `detach` change compiles and passes (5 passed, 0 failed, rc=0). The formatting diffs in its log are lint output of other files, not failures.
- About 35 min remain for the history test; the next profile step would be the `semio_framework_actor_pack` range loops and trace `min`, both outside this change.
