# Worker admission starvation (2026-12-08)

Status: root cause of the Worker-stage starvation found and fixed. The law `worksheet_lifecycle_commands_from_the_palette_settle_under_the_interactive_grant` is NOT green and stays `#[ignore]` with a corrected reason: after the fix the operation settles, but command ingress then livelocks (second defect, below).

## Root cause

Not items. The worker admission builds its canonical fault payload page (`OriginalWorkerPageReservation::admit_step` -> `reserve_page` / `allocate_reserved_page` / `begin_staged_page_funded`). Every payload page step is refused with zero progress and no silent gate when `JobPayloadStep::payload_page_granted()` is true: the `StepContext` allows ONE payload page action per turn. Command ingress runs first each turn (the pending page is re-offered) and takes that grant, so the continuation's admission got a zero-progress step every turn, with 36 to 49 items on offer. Probes: admission stuck at `pages=Some(0) staged=Some(None)`, `begin_staged_page_funded` returning Progress(default) for 255 turns, gate=none.

## Fix (framework, general)

`StepContext::reserve_retained_items` / `release_retained_reserve` / `RetainedItemsReserve` became `reserve_turn_floor` / `release_turn_reserve` / `TurnReserve`: the reserve now holds two currencies for the later phase, the retained items and the turn's one payload page grant (`payload_page_granted` is renewed on release when the reserve was taken, i.e. while a typed operation is runnable). `TurnReserve::holds_page`.

- `🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs` (struct, both methods), `.../🪟️facade/🦀️.rs` (re-export), `.../poll-kernel-turn/🦀️.rs` (call sites; the continuation trace line also prints the grant and silent gate).
- `.../🔌️plugin-app-impl/🦀️.rs`: `typed_operation_diagnostic` appends the silent gate text and detail.
- Law (language-neutral fixture): `⏱️context/🧪️tests/🛟️turn-reserve/{🦀️.rs,🔣️.json}`, registered as test `original-turn-reserve` in `⏱️context/📦️packages/🦀️rust/Cargo.toml`. Cases: earlier phase spends everything and takes the page, spends little, leaves the page alone, reserve beyond the turn (earlier phase keeps one item), no reserve (idle instance keeps everything and the page). No third-party reference implementation (no bun installed).

## Evidence of the effect

Before: op in Worker forever (`rej=true refused_pending=true`), `typed_operation` MoreWork for all 256 turns. After: the operation leaves the Worker stage and settles after 22 `typed_operation` turns (`live=0`).

## Remaining defect (not fixed)

Under the 64-item grant command ingress of `create-array-formula` never completes after the operation settled: 8170 further turns (limit raised to 8192 to check) of `MoreWork [command_ingress]`, ingress spends about 63 items per turn, `retirement_slice` reports spent-nothing with 0 items left (`close_original_admission` demand copy 177 depth 1 with `maximum_items: 0`). Probable cause: the re-offered command page's receiving/retirement chain needs more than one grant per turn or repeats paid no-op steps. Needs its own investigation (poll-kernel-turn ingress, `📥️custody/🛂️manifest/🦀️.rs` `close_step`). The law keeps `#[ignore]` with this reason; `COMMAND_TURN_LIMIT` is back at 256.

## Harness robustness (not solved)

A panic of that law leaves the UI arena with borrowed descendants; with `--include-ignored` the two sibling laws (`..._pressed_on_the_navigator_...`, `a_pressed_navigator_control_...`) then fail ("stale UI value owner"). I tried leaking the runtime and scope on panic; it did not help, so I reverted it. With the law ignored the siblings are unaffected.

## Results (exact)

- `xlsx-cargo.sh test -p semio-s-artifact-stdio-xlsx-base --test editor_laws`: `test result: ok. 43 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 26.81s`
- Base lib: `test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.01s`
- Strict lib: `test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.63s`
- Transitional lib: `test result: ok. 43 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 25.02s`
- `root-cargo.sh test -p semio-plugin-instance-typed-ops --lib`: `test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`
- `root-cargo.sh test -p semio-plugin-reactor-turn --lib`: `test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s`
- `root-cargo.sh test -p semio-plugin-reactor-turn-tests`: `test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`
- `framework-cargo.sh test -p semio-framework-job-context --features testkit --test original-turn-reserve`: `test result: ok. 1 passed; 0 failed`
- same crate `--test original-park-state`: `test result: ok. 1 passed; 0 failed`

## Housekeeping

At 08:06 the replica wiped and then restored `✏️s/🔌️plugins/🗄️stdio` (about 35 min); I paused edits and re-verified all my edits afterwards. All temporary probes were removed (the `[stallprobe]`/`[intentprobe]` lines of others are untouched). Logs folder deleted.
