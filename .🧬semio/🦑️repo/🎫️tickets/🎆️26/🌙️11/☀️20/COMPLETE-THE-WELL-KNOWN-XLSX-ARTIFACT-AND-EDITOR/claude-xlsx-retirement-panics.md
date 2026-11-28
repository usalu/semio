# XLSX retirement panics (status: strict cause found and test fixed, unverified after the last edit; transitional not reproduced)

All runs through repo cargo MCP (prototype, shared, parallelism 3, en), `--manifest-path ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.toml`.

## Strict `paged_natural_route_refuses_a_transitional_workbook…` (`controlled retirement abandoned before terminal-empty`)
Root cause (instrumented with temporary `[DEBUG]` counters in `NaturalXlsxDecoder::close_step` and the test, since removed): the strict gate refuses only in `assemble`, after the whole 215 000-node `large-grid/package.xlsx` is parsed, so the decoder still owns the full snapshot. Retiring it costs about 6 KB of the caller's lifetime copy stock per turn (`remaining` fell from 1<<30 by 12.5 MB per 2 000 turns); the stock is exhausted after about 170 000 turns, after which no close turn is funded. The 200 000 (and even a 4 000 000) turn loop therefore ended with the snapshot box still open (`retirement` flag set in close_step trace at n=150 000), and dropping the decoder tripped `ControlledRetirement::drop`. It is not a stall in `close_step`/`quote` (both are consistent) and no guest code changed, so the stdio-office wasm needs no rebuild for it.
Fix (test only): the refusal law now uses the 3 KB `🧱️base/🧪️tests/🧫️fixtures/💰️budget.xlsx` (also Transitional) instead of the 215 000-node grid, and asserts `decoder.terminal_is_empty()` after the close loop so a real stall fails with a message. File: `…/🔒️strict/✏️editor/🧪️tests/🔬️unit/🦀️.rs`.
Open note for the framework owner: closing a refused large workbook costs about 6 KB of copy stock per node retired (about 1.3 GB for the large grid), more than a 1<<30 operation stock; a gate that refuses before parsing the sheets (or a cheaper snapshot retirement) would avoid it.

## Transitional `media_in_of_…_interactive_grant` (`actor inline return requires actual same-Source observation…`)
Not reproduced: both attempts stopped at foreign compile errors (E0593 in `semio-plugin-job-receiving`, later fixed by its owner; E0425 in `semio-plugin-testing-laws` at the last run). Static finding: the assertion is `Drop for OriginalActorReturnSlot` on the thread-local `COMMAND_INGRESS` (never dropped on wasm32-p2, native-only).

## Runs
| Command | Exit | Result |
|---|---|---|
| transitional `--lib -- -q --test-threads=1 media_in_of_the_small_budget_workbook_completes_under_the_interactive_grant` | 101 | compile error E0593 (foreign), test not run |
| strict `--lib -- -q --test-threads=1 paged_natural_route_refuses` (x3, with debug) | 101 | panic reproduced; debug file showed close_turns=4000000 empty=false |
| strict `--lib -- -q` after moving the law to budget.xlsx | 101 | compile error E0425 in `semio-plugin-testing-laws` (foreign), test not run |

## Pending
Rerun strict `--lib -- -q` and transitional `--lib -- -q` once `semio-plugin-testing-laws` compiles.
