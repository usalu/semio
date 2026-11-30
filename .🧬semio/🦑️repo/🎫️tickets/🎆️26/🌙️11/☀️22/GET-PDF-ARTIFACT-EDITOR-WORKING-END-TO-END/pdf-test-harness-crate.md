# PDF 1.7 editor test harness crate

## Change

- New library crate `semio-s-artifact-stdio-pdf-pdf17-editor-test-harness` at `🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔬️unit/🧰️harness/` (source `🦀️.rs` 92 KB, one file; crate root `📦️packages/🦀️rust/🦀️.rs`). Same depth as the law crates, so manifest-relative `fixture_bytes!` paths stay unchanged.
- It depends on `pdf-snapshot-value-tests` (testkit) and aliases `editor` / `standards` at its root, so the harness body keeps its `crate::` paths. Every item (fns, consts, types, struct fields, impl methods) is `pub`; no re-export layer.
- `pdf17-media-in-tests`, `-save-route-tests`, `-natural-route-tests`, `-registered-edit-tests`: `include!("../🧰️harness.rs")` replaced by `use semio_s_artifact_stdio_pdf_pdf17_editor_test_harness::*;` plus a dev-dependency. `🔬️unit/🧰️harness.rs` deleted.
- Registered in the PDF workspace `Cargo.toml` members, `📜️script.ts` packages, `📋️build-owners.json` and the `rust` array of `acceptance.ts`.
- `page-editor-tests`, `page-editor-authoring-tests`, `native-save-original-tests` never included the harness (grep): untouched.
- Thesis law: turn limit is now `real_world_turn_limit(decoded)`; `SHARD_LARGE_MEDIA_IN_TURN_LIMIT` removed; `shard_media_in_open` prints the census to stderr when the open is unsettled, before the close (which otherwise panics first and hides it).

## Results (one repo cargo at a time)

| crate | result |
| --- | --- |
| pdf17-save-route-tests | 8/8 pass |
| pdf17-natural-route-tests | 12/12 pass |
| pdf17-registered-edit-tests | 32/32 pass (the institution-diagram law now passes with the other agent's `real_world_turn_limit`) |
| pdf17-media-in-tests | all pass except the thesis law (see below) |
| page-editor-tests | 82/82 pass |
| page-editor-authoring-tests | 22/22 pass |
| native-save-original-tests `--lib` | 23/23 pass |

No action-to-command migration failure occurred in the last three crates.

## Thesis law (`media_in_of_the_bachelor_thesis_opens_edits_and_saves_incrementally`)

First panic (`--nocapture --test-threads=1`): the open stops unsettled and the close then fails ("the instance retires ... 16383 MoreWork", then "cold pair ingress requires bounded terminal close"). The census printed before the close:

`MediaIn unsettled after 2939 of 95423 turns, 29.99 s elapsed ... app: host lifetime deadline exhausted: the native initiating event allows 30 s`

It is neither "did not settle within N host turns" (2939 of 95423 turns used, decoded volume about 37 MB) nor the 33,554,432-byte output ceiling. It is the fixture host lifetime wall-clock stock, `HostLifetimeStock::ELAPSED = 30 s` in `artifact-app-laws/🎟️fixture-dispatch-steps-and-document-loading/🦀️.rs`, exhausted by the debug build. Not changed here (another agent owns it).

## Memory peaks per unit (host-reported)

| unit | before harness crate | after |
| --- | --- | --- |
| pdf17-media-in-tests (final link) | about 4205 to 4245 MB (cancelled) | 4937 MB (above 4096 MB link budget, but linked and ran) |
| pdf17-natural-route-tests | not measured | 4379 MB |
| pdf17-save-route-tests | not measured | 3528 MB |
| pdf17-registered-edit-tests | not measured | 3429 MB |
| harness crate (lib) | n/a | 1897 MB |

Before values for the other crates were never recorded (the old open-route crate was cancelled); the harness crate did not lower the peaks, it only compiles the 90 KB once (1897 MB lib unit).

## Source mounts (coordinator hypothesis)

Not confirmed. The law crates do not `#[path]`-mount `standards`/`editor` trees: their only `#[path]` mounts the crate's own law file, and `editor` / `standards` are `pub use` of the shared library crate `pdf-snapshot-value-tests`, compiled once. The peaks are the test units' final link, which statically links that whole carve (all subset editors, viewer modes, mutation test crates) into every test binary. Narrowing that needs the harness and laws to import only the real editor/import/export crates (`schema-4/5`, `testkit`, `inferences`, import/export) instead of `pdf-snapshot-value-tests`; not done (large path audit, one cargo cycle each).
