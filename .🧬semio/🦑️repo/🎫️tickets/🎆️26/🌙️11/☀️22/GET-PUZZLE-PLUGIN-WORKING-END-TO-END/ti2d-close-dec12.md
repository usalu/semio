# Puzzle 2D close-demand livelock (Dec 12)

Cause: the close drivers in text `candidate` and connect-handles `edge` retire child clone cursors through `cursor_retire` (paid begin_close, then close), but their `next_close_*_demand` quoted `cursor.next_close_*_demand()`, which is 0 for a cursor whose close was not started. The test granted exactly the quoted (0) demand, so the step made no progress forever (closing true, stage/snap not empty, demands 0).

Fix: demands now use the shared `Puzzle2dCloseAxis` (as the flag candidate does): `axis.retained` (-> `cursor_retire_demand`: begin_close_demand or close_demands) for snapshot_clone, next and edge stage cursors; `axis.select` over the existing retirement demands; `axis.inline` for the plan; `axis.binding` for the bindings.

Touched: 🔤️text/🎮️prepare/📸️candidate/🦀️.rs, 🔌️handle/🪢️connect-handles/🎮️prepare/🪢️edge/🦀️.rs (under the 2d schema mutations dir).

Test results: see final report / ti12-1.log.

## Second finding (candidate test)
After the demand fix the text candidate test reached its mutation-swap check: a fresh cursor binds the source in turn 1 and the mutation only in turn 2, so a swap after one turn is undetectable. Flag candidate and edge tests already do an unchecked advance with the original payload first (Dec 12 pattern); the text candidate test now does the same (assertion kept: the swapped mutation must error).
Also removed the diagnostic `residue()` fns and the demand-dumping panic messages.

Touched also: 🔤️text/🎮️prepare/📸️candidate/🧪️tests/🦀️.rs, 🔌️handle/🪢️connect-handles/🎮️prepare/🪢️edge/🧪️tests/🦀️.rs.

## Results
ti12-1: 36 pass, 1 fail (swap check). ti12-2: `test result: ok. 37 passed; 0 failed` (--lib, -p semio-s-artifact-puzzle-2d-text-inverse). The wrapper then logged a watchdog exit 143 after cargo finished; test result line is ok.
