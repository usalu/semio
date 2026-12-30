# ⛽️ `WorkLimit: original effect performed more work than its ceiling` on PDF open

Status: fix written, **not compiled, not run** (the shared cargo lock never came free).

## Cause (from reading the code, not reproduced)

- `🧰️framework/🔨️modules/🎒️pack/🌱️value/🛫️encode/🫳️borrowed/⏳️cursor/🦀️.rs`, `close`: recorded one unit, then called `release_list` on the same effect, which records a second one.
- `🧰️framework/🔨️modules/🌱️value/📋️list/🦀️.rs`, `reserve_effect`, `reserve_page_using_for_limit`, `release_empty_page`: refused only when `maximum_work_units()==0`, not when the effect was already spent.
- With exactly one unit of turn fuel left, the natural-file import's Pack export (PDF has a `native_pack_source`) records two, and the ledger refuses the commit.

## Change

- Paged list: a page event is `Denied` (pending) unless `effect.funds(_, 1)`.
- Record cursor: one unit per action. A page release or reservation records its own; other actions are recorded by the cursor. Without this, a one-unit turn would never progress.
- Tests: cursor sweep over `⏳️cursor/🧪️tests/🧫️fixtures/⛽️work-units/🔣️.json`; open sweep `media_route_opens_a_pdf_under_every_small_turn_fuel` over `…/🧱️base/🧪️tests/🧫️fixtures/⛽️work-limit-sweep/🔣️.json`.

## To run

```
repo cargo --store=shared --configuration=prototype --parallelism=3 -- test --lib -p semio-framework-pack-record-encode-cursor --manifest-path <workspace Cargo.toml> -- borrowed_projected_pack
repo cargo --store=shared --configuration=prototype --parallelism=3 -- test --lib -p semio-s-artifact-stdio-pdf-pdf17-natural-route-tests --manifest-path '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml' -- media_route_opens_a_pdf_under_every_small_turn_fuel --nocapture
```

The open sweep may expose other small-fuel stalls or be very slow at single-digit fuel.

## Never-finishing open

No lost wake found by reading: a mounted operation stays runnable (`has_runnable_tool_operation`) whatever a worker step returns, unless it is parked on a store read. Not ruled out: a step whose quoted demand never fits a turn.
