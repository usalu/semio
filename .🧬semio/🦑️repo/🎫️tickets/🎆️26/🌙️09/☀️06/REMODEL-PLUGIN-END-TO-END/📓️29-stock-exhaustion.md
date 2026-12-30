# 🪫️ The plugin ran out of its stock during long runs (29 December)

## Cause
Each actor holds 2^31 of every retained currency (`canvas/renderer-work/stock.json`, `operation`). A successor grant was drawn only when no job was outstanding, in the browser (`OriginalStockSuccession.advance`, `this.#jobs.size>0`) and in the guest (`actor_quiescent`, `has_owned_jobs`). A tool run is one job for its whole duration, so it lived on one stock; with 60 large photos the released bytes ran out. The guest's counters are `usize` on wasm32, so the grant cannot simply be raised past 2^32.

## Fix (per step and per turn limits unchanged)
- A running job no longer blocks succession; held output, held input and an outstanding turn still do. The Source identity does not change, so the job keeps its own binding.
- The successor is asked for below half of the stock instead of a quarter (R and P; L already uses 7/8).
- The kernel pool is finite (2^52 per currency). Only when it is empty does the job fault with the typed `plugin.original-stock-exhausted`.

## Law
`🎭️actor/🎟️retained-turn/🔁️succession/🧪️tests/🧵️running-job{.json,.test.ts}`: 80 crossings spend 10 GiB of each of the four currencies while a job is outstanding. Red before (exhausted), green after; red again with the old condition restored.
Updated to the new contract: two threshold rows for one half, the quiescence row "registered job slot", and the law that expected a job to fault after one stock.

## Checked
- Bun in R, P, L: succession 15/15, running-job 1/1, job funds 18/18.
- `cargo check --target wasm32-wasip2 -p semio-plugin-reactor-context` in R: finished without errors.
- Not run: a browser run with 60 photos; a native law of the guest entry admitting a succession while a job runs (`⚛️reactor/🎟️context/🧪️tests/🧵️job-succession/🦀️.rs` exists but is not wired and calls an API that does not exist). L is not compiled.
