# Release registry admission

- Captured source: /Users/ueli/.l/3f08/c/0a4dfc5ed2c1, digest 0a4dfc5ed2c12803fa85e56056e9257e2b73e1961fc550667a2120e5de6a77b1. Captured 🌎️hub/Cargo.lock pins uuid 1.30.0.
- At inspection, /Users/ueli/.l/3f08/x/p-16c1dec9/m/cargo/home had neither uuid-1.30.0 crate nor extracted source; its cached uuid index did not contain 1.30.0. The active release held shared registry custody and was progressing through Cargo artifact planning.
- Release checkout settlement explicitly uses staged cargo update --offline. Its refusal is distinct from later native compilation. The repository native Cargo input path automatically executes cargo fetch --locked for each selected manifest under the original network grant before planning; it adds --offline only when the grant is offline. With an online grant and Hub selected, that normal owned path can download the captured locked dependencies, under registry custody, without editing the captured lock. Success has not been observed.
- repo dependencies sync is the advertised dependency installation command, but admitted Cargo owners run a prepared pair that can execute cargo update --workspace before fetch --locked. It therefore cannot be assumed to preserve authored locks; no second sync or direct registry mutation was started.
- Reported repository blocker g1-m02-356. No lock or source files were changed.

The one-command release was admitted and its normal source preparation fetched 23 missing locked Hub crates online. The official index has a non-yanked uuid 1.30.0 and the release compiler’s shared registry now contains the exact archive. This resolves the missing-cache blocker without a lock edit. Repo receipts `20261226T190217977Z-79244-kcq2sh` and `20261226T190600910Z-24005-cmpuku`.
