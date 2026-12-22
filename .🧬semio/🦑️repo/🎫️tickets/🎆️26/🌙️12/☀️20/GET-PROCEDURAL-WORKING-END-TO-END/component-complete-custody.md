# Component Complete Custody

The ordinary complete stage checks the previously published receipt and selected browser flag; it has no compiler-store write when neither a completion callback nor a factory is present. Its wrapper now executes that exact case under the issued resource operation without compiler writer custody. Callback and factory completions, all other stages, and actual completion validation retain their existing handling.

The language-neutral custody cases were expanded; the SQLite-backed test of the actual stage mapping failed before the change in `20261221T021453412Z-1335-k6e4be`. The final focused suite passed three tests and 47 assertions in `20261221T021528684Z-2334-n1o6gk`, including receipt and browser-publication rejection cases extracted from the actual completion body. No build was run.

Changed: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts`, `🧪️tests/stage-custody.json`, and `🧪️tests/stage-custody.test.ts` under that driver-stages directory.
