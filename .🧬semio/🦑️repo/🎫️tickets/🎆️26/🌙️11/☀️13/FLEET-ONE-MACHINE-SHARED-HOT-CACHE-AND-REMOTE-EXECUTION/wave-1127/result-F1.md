ready to land: /Users/ueli/semio-wave-sp/1203/F1/stage (F1a, 143 crates, 428 files; queued after U1,U3). F1b = /Users/ueli/semio-wave-sp/1203/F1/stage-b (25 hub crates, 68 files; queued after F1a). Compile proof not run (repo cargo scheduler lost the job runner); the train gates compile first.

# F1 (1203): cut the semio-framework-value facade fan-out

## What the facade is
`semio-framework-value` (🌱️value/📦️packages/🦀️rust) is not a pure re-export layer. It re-exports 22 leaf crates (intrinsic, control-contract, retirement, native-encoding, native-owned, paged, factory, persistent, shared-utf8, ...) and also OWNS code: `retained_utf8`, `birth_ledger`, `publication_root`, `types` (ValueKind/ValueType), `numeric_scratch`, `scratch_hash`, `bounded_clone`, `testing`. The `retained_clone` module and `RetainedClone*` items are thin re-exports of the leaf `semio-framework-value-retained-clone` and resolve to it.

## Method (scripts in /Users/ueli/semio-wave-sp/1203/F1/)
1. `facmap.py`: every facade pub re-export mapped to its defining leaf (`facmap.json`, 177 names); `resolve.py` adds the retained_clone special cases.
2. `scan.py`: for all 1549 direct normal dependents, follows the real module tree (lib path, `#[path]`, `[[test]]`) and parses every `use semio_framework_value::...` tree plus inline paths; maps each item to its leaf (`scan.json`).
3. `build.py`/`rewrite.py`: rewrites paths to leaf crates (no aliases, no compat re-exports; a leaf use keeps the original binding name only through `as` when the leaf name differs), replaces the facade dependency line by the leaf dependency lines, drops the facade dev-dependency; `mkstage.py` writes the stages. `verify.py`, `toml.ts`, `sim.py`: checks and before/after counts.

## Why only 169 of 1549 consumers qualify (the finding)
Per consumer, pins that keep the facade (counted per crate, a crate can have several):
- derive macros (`derive(ToValue|FromValue|RetireOwned|...)`, `#[value(...)]`, `native_json_codec`): the derive output names `::semio_framework_value` by default (`#[value(crate = ...)]` default in `✨️derive/⚙️expansion/🦀️.rs:353`). 1046 crates. This is the dominant pin.
- `macro_rules!` in the consumer next to facade paths (skipped as $crate pins): 222 crates.
- facade-owned items (`ValueType`, `RetainedUtf8*`, `RetainedPublication*`, `testing`, `numeric_scratch`, ...), `serde`/`serde_json` re-exports, `value::*` globs, bare `semio_framework_value` uses: ~120 crates (87 own/external, 26 bare, 10 glob).
- more than two leaves: 148 pin-free crates (not touched, per the task limit).
Eligible: 198 crates with at most two leaves and no pin in the staged scan (a later fixed scan finds 210; the 12 extra were not staged: an over-wide `extern crate` regex had pinned them); 169 pass the manifest/file checks (single plain dep line, no features/optional, no file shared with another crate or with the facade); 29 refused (14 `use` attribute shapes the rewriter does not handle, 8 shared files, 6 special dep lines, 1 rewrite refusal). One more (semio-os-infinite-world-host, CRLF file) was dropped at staging.

Leaf distribution of the 169: intrinsic only 94, control-contract only 22, control-contract+intrinsic 21, paged 5, retirement 4, others mixed.

## Measured effect (A33 method, runtime edges normal+build, `sim.py` on the real graph)
| | direct dependents of facade | transitive dependents of facade |
|---|---|---|
| before | 1549 | 3230 |
| after F1a (143 crates) | 1406 | 3225 |
| after F1a+F1b (168 crates) | 1381 | 3223 |

The transitive count barely moves (-7) because every hub is reached through another facade user: even if ALL pin-free direct dependents left the facade the count would be 3198, and if all derive-only users left too, 3145. The cut that matters is per leaf: a leaf change (clone-source, native-receiver-protocol, native-owned, paged ...) now reaches the 168 moved crates only when they really use that leaf, not through the facade (upper bound in A33: 4945 cost units).

## What would make the large cut (not done, needs a decision)
A derive root: derives name `::semio_framework_value` by default, which pins ~1050 crates. Moving the paths the derive output needs behind a stable thin crate (`#[value(crate = "...")]` already exists and 15 sites point at `::semio_framework_value_retained_clone`) would unpin them. Then the facade-owned modules (utf8, birth_ledger, publication_root, types) belong in leaves too. That is a derive-expansion change (every derive output, schema-first, per-derive tests), too large for this stage.

## Proof
- Static, run: every rewritten `(leaf, item)` pair (45) is defined or explicitly re-exported by name in the leaf's source tree (`verify.py`: 0 unverified); all 168 staged manifests parse (Bun TOML), contain no facade dependency and every `path =` target exists (`toml.ts`: 0 bad); no leaf can depend on a changed crate (they are the facade's own dependencies, a cycle would already exist through the facade); stage bases equal live hashes at 16:50; no CR in staged files.
- Compile proof NOT run. `repo cargo --store=shared ... check -p <crates> --lib [--tests]` on a land overlay (boot-F1, built from the stage) was tried four times (144 crates; 20 crates; 3 crates): admitted after 15-40 min of `door.capacity` (load 50-150, swap), then every run died with "Internal error: scheduler lost the job runner" before the first unit (reference 4332cbf2: the G1/R7 fault, runner memory 3243 MB vs 1659 MB grant). Raw cargo / ingress override is not allowed. The overlay and logs are deleted. The train's gates are the first compile; if one crate fails, drop that crate from the stage rather than the whole stage (each crate's files are independent, `good.json` lists them per crate).
- Not covered by the stage: `Cargo.lock` (gitignored-by-name risk of contention; cargo rewrites the dependency lists of the 168 packages on the first resolve, as for any manifest edit). The Rust land gate treats these Cargo.toml edits as interface changes: blast radius of F1a is 2421-crate transitive closure union only through the 25 hubs in F1b; F1a alone touches 143 crates with at most 300 transitive dependents each.

## Files
Stage F1a: 143 Cargo.toml + 285 Rust sources in the consumers' own trees. Stage F1b: 25 Cargo.toml + 43 Rust sources (dsl, dsl-syntax, dsl-token, pack-io, pack-async, pack-schema-index, pack-record-schema, manifest-input-compiler, 2d-text, os-history-codec, ...). Ticket generated folder removed.
