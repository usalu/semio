# semio-s-plugin-stdio "needs 17298 MiB" is a wrong estimate

## Verdict
The estimate is wrong. The crate is tiny: its root `✏️s/🔌️plugins/🗄️stdio/🦀️.rs` has 74 lines, no `mod` declarations and four small dependencies. It needs about 0.6 GiB cold. No carve is needed.

## Where 17298 MiB comes from
Not from a learned peak: no row for `semio-s-plugin-stdio@semio_s_plugin_stdio|…` exists in any `units*.jsonl`, there is no `.peak` file, the warden `cancelled/` folder is empty and removing the cargo peak hint changes nothing (the hint is only an output of the refusal; it is rewritten with the same value).

It is the cold size model of the Rust broker (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🦀️.rs`, `source_lines`):
- It counted every `.rs` file below the directory of the crate root, capped at 4000 files, with no module closure and no exclusion of nested packages.
- The root lives in the taxonomy folder `✏️s/🔌️plugins/🗄️stdio/`, which holds 8625 Rust files (about 900k lines) of other packages (`🗿️artifacts/*`, `📇️registry`, `🔮️oracles`).
- The first 4000 files add up to about 432 kloc, and `coldBaseBytes + coldBytesPerKloc * kloc = 614 MiB + 40 MiB * 432.4 = 17298 MiB`.
- That is above the 9012 MiB the host can hold, so growth ends in `beyond-host`. The refusal then wrote the same number into the cargo peak hint, which sizes the next grant (`18372 MB` requested).

The TypeScript broker (`🎟️admission/🟦️.ts`, `sourceKlocV1`) already did this right (module closure, else walk without nested packages; 0.074 kloc for this crate, probe in `🗑️generated/stdio-plugin/probe.ts` predicts 617 MiB). The Rust port diverged from its own oracle. The ledger `lines` recorded by the Rust broker were also wrong, which poisons `forecastHistory` size matching.

Every crate rooted in a shared taxonomy folder with sibling packages was over-estimated (the stdio component crates, plugins, other `✏️s/*` roots).

## Fix
- New `📏️lines/🦀️.rs` in the broker: module closure through `mod name;` (flat file, `name/mod.rs`, inline modules, `#[path]`, comments and strings ignored), falling back to a walk that skips `target node_modules dist .git` and every nested directory that holds a `Cargo.toml`, without the 4000 file cap. Same rule as the TypeScript implementation and the Python oracle (`🎟️admission/🧪️tests/🧊️cold-class/🐍️.py`).
- `source_lines` of the broker delegates to it. The beyond-host safety (`predicted > total`, growth verdicts) is untouched.
- Tests: the cold-class corpus (`🧊️cold-class/🔣️.json`) states the expected `lines` per tree; the TypeScript test asserts them against the Python oracle and `sourceKlocV1`, the Rust test builds the same trees and asserts the same numbers. Two further Rust tests cover the taxonomy-sibling case (a 5000-line sibling package is not counted) and the syntax edges (inline modules, `#[path]`, comments, strings).

## Verification
- `repo cargo -- test -p semio-framework-repo-cargo-broker --lib`: 26 passed (log `🗑️generated/stdio-plugin/broker-test.log`).
- Reproduced the failure three times with `repo cargo --store=shared --configuration=prototype -- check --manifest-path ✏️s/🔌️plugins/🗄️stdio/Cargo.toml -p semio-s-plugin-stdio` (host, check): `needs about 17298 MB` every time (`check-host-1.log`, `check-host-3.log`).
- The installed `repo` generation embeds the Rust broker, so the fix takes effect after `repo-mcp:install` promotes a new generation (see the install result in the report).
